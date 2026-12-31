// Runs shapes.txt through the web bridge's reading of two boards.
import { readFileSync } from "node:fs";
import { moveBetween, squares } from "../web/shape.mjs";

const settings = { "web.king": "K" };
for (const p of "qrbn") settings[`web.letter.${p}`] = p.toUpperCase();
const board = (text) => {
  const cells = squares.map(() => "");
  for (const piece of text.split(/\s+/)) {
    const white = piece[2] === piece[2].toUpperCase();
    cells[squares.findIndex((s) => s.name === piece.slice(0, 2))] =
      `${piece[2].toUpperCase()}|${white ? "white" : ""}`;
  }
  return cells;
};
let failed = false;
for (const line of readFileSync(new URL("shapes.txt", import.meta.url), "utf8").split("\n")) {
  if (!line || line.startsWith("#")) continue;
  const [name, before, after, expected] = line.split("|").map((part) => part.trim());
  let found;
  try {
    found = moveBetween(board(before), board(after), settings) ?? "";
  } catch (error) {
    found = error.change ? "change" : String(error);
  }
  if (found !== expected) {
    console.error(`${name}: ${found}, not ${expected}`);
    failed = true;
  }
}
process.exit(failed ? 1 : 0);
