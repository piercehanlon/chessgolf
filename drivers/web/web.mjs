// Plays a saved web page in a headless browser and speaks the same line
// messages as a UCI engine. It knows no chess: it clicks squares, reads them
// and reports which of them changed.
//
// Usage: node web.mjs key=value... with the web.* settings of an engine file.
// CHESSGOLF_PLAYWRIGHT is the node_modules folder that holds Playwright, and
// PLAYWRIGHT_BROWSERS_PATH the folder that holds its browsers.

import { createRequire } from "node:module";
import { basename, resolve } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";

import { ends, moveBetween, promoted, squares, whole } from "./shape.mjs";

const settings = Object.fromEntries(
  process.argv.slice(2).map((pair) => {
    const at = pair.indexOf("=");
    return [pair.slice(0, at), pair.slice(at + 1)];
  }),
);
const need = (key) => {
  if (!settings[key]) throw new Error(`missing setting ${key}`);
  return settings[key];
};

const out = (line) => process.stdout.write(line + "\n");
const raw = (text) => {
  for (const line of String(text).split("\n")) out("info string raw " + line);
};
// What the bridge says itself, not the page.
const note = (text) => out("info string note " + text);
let ended = false; // one line ends each turn
const stop = (kind, error) => {
  if (ended) return;
  ended = true;
  out(`info string ${kind} ` + String(error.message ?? error).split("\n")[0]);
};
// The page stopped: it crashed, or took no click. Everything else that goes wrong lies in this bridge.
const fault = (error) => stop("fault", error);
const fail = (error) => stop(error.change ? "change" : "limit", error);
for (const event of ["uncaughtException", "unhandledRejection"]) {
  process.on(event, (error) => {
    fail(error);
    process.exit(1);
  });
}

const fill = (text, square) => {
  const row = 7 - square.rank; // 0 is rank 8
  const places = {
    name: square.name,
    "0x88": square.number,
    index: square.rank * 8 + square.file,
    row,
    file: square.file,
    nth: row * 8 + square.file + 1,
    // A board of 10 by 12 squares, from a8 = 21 or from a1 = 21.
    mailbox: 21 + 10 * row + square.file,
    "mailbox-up": 21 + 10 * square.rank + square.file,
  };
  return Object.entries(places).reduce((out, [key, value]) => out.replaceAll(`{${key}}`, String(value)), text);
};
const selector = (square) => fill(need("web.square"), square);
// Where a square is clicked, if not where it is read.
const clickAt = (square) => fill(settings["web.click"] ?? need("web.square"), square);
const words = (key) => (settings[key] ?? "").split(/\s+/).filter(Boolean);
// How long a page that moves its pieces in steps must stand still to be read.
const settle = Number(settings["web.settle"] ?? 0);

let browser, context, page;
let start; // the board of the waiting page, before anyone moved
let board; // the board as last agreed
let sent = []; // the moves that the page has on its board
let target = [];
let message = "";
let told = false; // the message was sent in this turn

async function open(color) {
  const file = need(`web.page.${color}`);
  await page?.close();
  page = await context.newPage();
  page.on("console", (m) => raw(m.text()));
  // A script error, or a rejected promise, is not yet a stop.
  page.on("pageerror", (e) => raw(`page error: ${e.message}`));
  page.on("crash", () => fault("the page crashed"));
  page.on("dialog", async (d) => {
    raw(d.message());
    await d.dismiss();
  });
  message = "";
  // A script of ours for a library that the saved copy lacks.
  const helper = settings["web.helper"];
  if (helper) {
    const path = fileURLToPath(new URL(basename(helper), import.meta.url));
    await page.addInitScript({ path });
  }
  await page.goto(pathToFileURL(resolve(file)).href, { timeout: 15000 });
  // What a user clicks before the game starts.
  for (let step = 1; settings[`web.start.${step}`]; step++) {
    await page.click(settings[`web.start.${step}`], { timeout: 30000 });
  }
  await ready();
}

async function ready() {
  if (settings["web.ready"]) await page.waitForSelector(settings["web.ready"], { timeout: 30000 });
}

// Runs in the page. The content and color of every square: an empty square is
// an empty string, and a square that is not there is null. A page that shows
// pictures is read by an attribute, and its sides by the list of White's values.
function cellsNow({ selectors, attribute, empty, white }) {
  return selectors.map((s) => {
    const cell = document.querySelector(s);
    if (!cell) return null;
    const piece = (attribute ? (cell.getAttribute(attribute) ?? "") : cell.textContent).trim();
    if (!piece || empty.includes(piece)) return "";
    const side = white.length ? (white.includes(piece) ? "white" : "black") : cell.style.color;
    return `${piece}|${side}`;
  });
}

const reading = () => ({
  selectors: squares.map(selector),
  attribute: settings["web.read"],
  empty: words("web.empty"),
  white: words("web.white"),
});

async function read() {
  return complete(await page.evaluate(cellsNow, reading()));
}

function complete(cells) {
  const missing = cells.indexOf(null);
  if (missing >= 0) throw new Error(`square ${squares[missing].name} is not on the page`);
  return cells;
}

async function readMessage() {
  if (!settings["web.message"]) return;
  const text = await page.evaluate(
    (s) => document.querySelector(s)?.textContent.trim() ?? "",
    settings["web.message"],
  );
  if (text && text !== message) {
    raw(text);
    told = true;
  }
  message = text;
}

// The page's standing message is sent once in every turn, changed or not.
async function standingMessage() {
  await readMessage();
  if (!told && message) raw(message);
  told = true;
}

// The move between two boards, or undefined if the change is not one move.
function moveOrNothing(before, after) {
  try {
    return moveBetween(before, after, settings);
  } catch {
    return undefined;
  }
}

const differences = (before, after) => [...squares.keys()].filter((i) => before[i] !== after[i]);

// Only the start square of a typed move changed, and it is empty: the page
// holds the piece up and has not put it down.
function lifted(before, after, move) {
  const changed = differences(before, after);
  return changed.length === 1 && changed[0] === ends(move)[0] && !after[changed[0]];
}

// Two squares empty and one fills: one move that also removes a second piece.
function twoForOne(before, after) {
  const changed = differences(before, after);
  return changed.length === 3 && changed.filter((i) => !after[i]).length === 2;
}

// Whether the change lies on the two squares of a move and empties the first.
function only(before, after, move) {
  const [from, to] = ends(move);
  return !after[from] && before.every((cell, i) => i === from || i === to || cell === after[i]);
}

// The board after only the squares of one move change.
function moved(before, move) {
  const after = [...before];
  const [from, to] = ends(move);
  after[to] = before[from];
  after[from] = "";
  return after;
}

// Clicks or types a move and returns the board as it is straight after the
// last click or key. That and the reading are one task of the page, so a page
// that answers at once cannot draw its own move in between.
async function enter(move) {
  await ready();
  const [from, to] = ends(move).map((i) => squares[i]);
  const promotion = settings["promo.name"] === "no" ? "" : move.slice(4);
  // A list that holds the new piece is set before the move, and a button that
  // picks it is clicked after it.
  let button = promotion && need(`web.promote.${promotion}`);
  if (button) {
    const choice = await page.$(button);
    if (choice && (await choice.evaluate((e) => e.tagName === "OPTION"))) {
      await choice.evaluate((option) => {
        option.selected = true;
        option.parentElement.dispatchEvent(new Event("change", { bubbles: true }));
      });
      button = "";
    }
  }
  let last, key;
  if (settings["web.keys"]) {
    const typed = settings["web.keys"]
      .replaceAll("{from}", from.name)
      .replaceAll("{to}", to.name)
      .replaceAll("{promo}", promotion);
    for (const sign of typed.slice(0, -1)) await page.keyboard.press(sign);
    key = typed.slice(-1);
    last = await page.evaluateHandle(() => document.activeElement ?? document.body);
  } else {
    await page.click(clickAt(from), { timeout: 2000 });
    if (button) await page.click(clickAt(to), { timeout: 2000 });
    last = await page.waitForSelector(button || clickAt(to), { timeout: 2000 });
  }
  const cells = await last.evaluate(
    (element, { key, args, code }) => {
      if (key === null) element.click();
      else {
        for (const type of ["keydown", "keyup"]) {
          element.dispatchEvent(new KeyboardEvent(type, { key, bubbles: true }));
        }
      }
      return new Function(`return ${code}`)()(args);
    },
    { key: key ?? null, args: reading(), code: String(cellsNow) },
  );
  return complete(cells);
}

const same = (a, b) => a.every((cell, i) => cell === b[i]);
const pause = () => new Promise((r) => setTimeout(r, 50));
let turn = 0; // raised to give up a wait

// Waits until the page shows a move of its own. Silence is left as silence.
// `shown` is the board straight after the clicks. If it already holds the typed
// move, with whatever else the page changes for it, the reply starts from it.
async function reply(mine, typed, from, shown, patience) {
  // By then, a turn without a move has had time to set its message.
  const late = Date.now() + patience;
  let base = typed ? moved(from, typed) : from;
  let echo = Boolean(typed);
  // Cleared when a board shows the typed move and nothing of the answer. Until
  // then, a drawing may show both.
  let together = echo;
  if (typed && (moveOrNothing(from, shown) === typed || only(from, shown, typed))) {
    base = board = shown;
    echo = together = false;
  }
  let last = echo ? from : base;
  let unread = false;
  let since;
  while (mine === turn) {
    await readMessage();
    const now = await read();
    if (!same(now, last)) {
      last = now;
      unread = true;
      since = Date.now();
    }
    if (unread && Date.now() - since >= settle) {
      unread = false;
      if (echo) {
        echo = false;
        if (moveOrNothing(from, now) === typed || only(from, now, typed)) {
          base = board = now;
          together = false;
          continue;
        }
      }
      // Only the typed squares are known of the opponent's move. If it also
      // moved or removed another piece, or made a new one, that change is
      // still on this board.
      const piece = together && promoted(from, now, typed, settings);
      if (piece) {
        base = [...base];
        base[ends(typed)[1]] = piece;
      }
      const judge = (before) => {
        try {
          const move = moveBetween(before, now, settings);
          // Two for one could be the typed move's second piece or the answer.
          return { move, unclear: together && twoForOne(before, now), why: "" };
        } catch (error) {
          if (!together) throw error;
          return { unclear: true, why: error.message };
        }
      };
      let { move, unclear, why } = judge(base);
      if (unclear) {
        // The typed move may have moved or removed a second piece itself.
        const full = whole(base, from, now, typed, settings);
        const other = same(full, base) ? undefined : judge(full);
        if (other && !other.unclear) ({ move, unclear } = other);
      }
      if (unclear) {
        throw new Error(`one board shows both moves, and they cannot be told apart. ${why}`.trim());
      }
      if (move) {
        board = now;
        sent.push(null);
        await standingMessage();
        ended = true;
        out("bestmove " + move);
        return;
      }
    }
    if (Date.now() >= late) await standingMessage();
    await pause();
  }
}

async function newGame() {
  turn++;
  sent = [];
  target = [];
  board = undefined;
  await page?.close();
  page = undefined;
}

async function go(words) {
  const given = words.indexOf("movetime");
  const patience = (given < 0 ? 1000 : Number(words[given + 1])) + 1000;
  ended = false;
  told = false;
  const color = target.length % 2 === 0 ? "white" : "black";
  if (!page) {
    if (target.length > 1) throw new Error("the page cannot take the moves of both sides");
    let waiting = false;
    if (!start) {
      await open("black");
      start = await read();
      waiting = true;
    }
    // The page that was just loaded and not touched serves as it is.
    if (!(waiting && color === "black")) await open(color);
    // As White the page moves by itself, perhaps before it can be read, so
    // the board is compared with that of the page that waits.
    board = color === "black" ? await read() : start;
  }
  const fresh = target.slice(sent.length);
  if (fresh.length > 1) throw new Error("the page cannot take the moves of both sides");
  const [typed] = fresh;
  const from = board;
  let shown;
  if (typed) {
    shown = await enter(typed);
    // A page may draw later than the click, or move the piece in steps.
    const until = Date.now() + 2000;
    const untaken = (now) => same(now, from) || lifted(from, now, typed);
    while (untaken(shown) && Date.now() < until) {
      await pause();
      shown = await read();
    }
    if (untaken(shown)) {
      await readMessage();
      fault(`refused ${typed}`);
      return;
    }
    sent.push(typed);
  }
  // Not awaited: commands are still read while the page thinks.
  const mine = ++turn;
  reply(mine, typed, from, shown, patience).catch((error) => {
    if (mine === turn) fail(error);
  });
}

async function handle(line) {
  const words = line.split(/\s+/);
  switch (words[0]) {
    case "uci":
      out("uciok");
      break;
    case "isready":
      out("readyok");
      break;
    case "ucinewgame":
      await newGame();
      break;
    case "position": {
      const moves = words.slice(3);
      // The page's own moves are null: the marker may write them another way.
      if (sent.length > moves.length || sent.some((m, i) => m && moves[i] !== m)) await newGame();
      ended = false;
      target = moves;
      break;
    }
    case "go":
      await go(words);
      break;
    default:
  }
}

try {
  if (!process.env.CHESSGOLF_PLAYWRIGHT) throw new Error("set CHESSGOLF_PLAYWRIGHT");
  const require = createRequire(resolve(process.env.CHESSGOLF_PLAYWRIGHT, "package.json"));
  const { chromium } = require(resolve(process.env.CHESSGOLF_PLAYWRIGHT, "playwright"));
  // A browser can be slow to start. These lines show how far it got.
  note("web: starting the browser");
  browser = await chromium.launch();
  note("web: the browser started");
  context = await browser.newContext({ offline: true, serviceWorkers: "block" });
  // Only files on this computer are loaded.
  await context.route("**/*", (route) =>
    route.request().url().startsWith("file:") ? route.continue() : route.abort(),
  );
  await context.routeWebSocket("**/*", (socket) => socket.close());
  for await (const line of createInterface({ input: process.stdin })) {
    if (line.trim() === "quit") break;
    await handle(line.trim()).catch(fail);
  }
} catch (error) {
  fail(error);
}
turn++;
await browser?.close();
process.exit(0);
