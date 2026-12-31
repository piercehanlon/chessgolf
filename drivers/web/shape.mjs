// What two boards of a web page show of one move. It knows no chess: it only
// asks which squares changed. src/board.rs reads printed boards in the same
// way, and tests/shapes.txt holds the cases of both.
//
// A cell is "text|color" of a square, or an empty string for an empty one.

export const squares = [];
for (let rank = 0; rank < 8; rank++) {
  for (let file = 0; file < 8; file++) {
    const name = "abcdefgh"[file] + (rank + 1);
    squares.push({ name, rank, file, number: rank * 16 + file });
  }
}

export const piece = (cell) => cell.split("|")[0];
const color = (cell) => cell.slice(cell.indexOf("|") + 1);
const promotions = ["q", "r", "b", "n"];
// A setting may name the sign of each side, separated by blanks.
const signs = (settings, key) => (settings[key] ?? "").split(/\s+/).filter(Boolean);
const named = (settings, text) => promotions.find((p) => signs(settings, `web.letter.${p}`).includes(text));
const king = (settings, text) => signs(settings, "web.king").includes(text);

// The side that a sign shows: by one of the two sets of chess signs, or by the
// case of a letter.
function side(sign) {
  if (/^[\u2654-\u2659]$/.test(sign)) return ["glyph", "white"];
  if (/^[\u265a-\u265f]$/.test(sign)) return ["glyph", "black"];
  if (/^[a-zA-Z]$/.test(sign)) return ["case", sign === sign.toLowerCase() ? "lower" : "upper"];
  return null;
}

// Whether the board shows that two cells are of the same side. A page with
// more than one color shows sides by color.
function sameSide(board, a, b) {
  const cells = board.filter(Boolean);
  if (new Set(cells.map(color)).size > 1) return color(a) === color(b);
  const [x, y] = [side(piece(a)), side(piece(b))];
  if (!x || !y || x[0] !== y[0] || x[1] !== y[1]) return false;
  const shown = cells.map((cell) => side(piece(cell))).filter((s) => s?.[0] === x[0]);
  return new Set(shown.map((s) => s[1])).size > 1;
}

// The letter of the new piece, when a piece turns into another on the way from
// the row before the last to the last. A king is named too.
function newPiece(settings, mover, from, to, now) {
  const [a, b] = [squares[from], squares[to]];
  const lastStep = (a.rank === 6 && b.rank === 7) || (a.rank === 1 && b.rank === 0);
  if (!lastStep || Math.abs(a.file - b.file) > 1 || !mover) return undefined;
  if (king(settings, piece(mover)) || named(settings, piece(mover))) return undefined;
  return named(settings, now) ?? (king(settings, now) ? "k" : undefined);
}

// The squares of the two ends of a move.
export const ends = (move) =>
  [move.slice(0, 2), move.slice(2, 4)].map((name) => squares.findIndex((s) => s.name === name));

// The new piece that the last square of a typed move shows: a cell of the
// mover's side that turned into another piece there, or undefined.
export function promoted(before, now, move, settings) {
  const [from, to] = ends(move);
  const [mover, cell] = [before[from], now[to]];
  if (!mover || !cell || cell === mover || !sameSide(before, mover, cell)) return undefined;
  return newPiece(settings, mover, from, to, piece(cell)) ? cell : undefined;
}

// What a typed move does besides its two squares, for a page that shows it on
// one board with the answer: a king that moved two files brought the piece from
// the corner, and a piece that took en passant removed the one beside it. Only
// what the page is seen to have done is taken over.
export function whole(base, from, now, move, settings) {
  const [start, end] = ends(move);
  const [a, b] = [squares[start], squares[end]];
  const mover = from[start];
  if (!mover || from[end]) return base;
  const after = [...base];
  if (king(settings, piece(mover))) {
    if (a.rank !== b.rank || Math.abs(a.file - b.file) !== 2) return base;
    const corner = a.rank * 8 + (b.file > a.file ? 7 : 0);
    if (!from[corner] || now[corner] === from[corner]) return base;
    after[(start + end) / 2] = from[corner];
    after[corner] = "";
  } else {
    if (Math.abs(a.file - b.file) !== 1 || Math.abs(a.rank - b.rank) !== 1) return base;
    const beside = a.rank * 8 + b.file;
    if (named(settings, piece(mover)) || !from[beside] || now[beside]) return base;
    if (sameSide(from, mover, from[beside])) return base;
    after[beside] = "";
  }
  return after;
}

// The single UCI move that accounts for the change, or null for no change.
export function moveBetween(before, after, settings) {
  const changed = [...squares.keys()].filter((i) => before[i] !== after[i]);
  const left = changed.filter((i) => !after[i]);
  const arrived = changed.filter((i) => after[i]);
  const unclear = () => {
    const where = changed.map((i) => squares[i].name).join(" ");
    return Object.assign(new Error("the board change fits no single move: " + where), { change: true });
  };
  const simple = (from, to) => {
    let move = squares[from].name + squares[to].name;
    if (before[from] !== after[to]) {
      const letter = newPiece(settings, before[from], from, to, piece(after[to]));
      if (!letter) throw unclear();
      move += letter;
    }
    return move;
  };
  const isKing = (cell) => king(settings, piece(cell));
  if (changed.length === 0) return null;
  if (left.length === 1 && arrived.length === 1) return simple(left[0], arrived[0]);
  // En passant: one step diagonally to an empty square, and a piece of the
  // other side empties beside the start. The mover is neither a king nor a
  // named piece.
  if (left.length === 2 && arrived.length === 1) {
    const to = squares[arrived[0]];
    for (const [from, other] of [left, [...left].reverse()]) {
      const [a, b] = [squares[from], squares[other]];
      const [mover, taken] = [before[from], before[other]];
      if (
        mover &&
        taken &&
        after[arrived[0]] === mover &&
        !before[arrived[0]] &&
        Math.abs(a.file - to.file) === 1 &&
        Math.abs(a.rank - to.rank) === 1 &&
        b.rank === a.rank &&
        b.file === to.file &&
        !isKing(mover) &&
        !named(settings, piece(mover)) &&
        !sameSide(before, mover, taken)
      ) {
        return simple(from, arrived[0]);
      }
    }
  }
  // Castling: a king moves two files, and the piece in the corner on that side
  // lands between.
  if (left.length === 2 && arrived.length === 2) {
    for (const [from, other] of [left, [...left].reverse()]) {
      for (const [to, lands] of [arrived, [...arrived].reverse()]) {
        const [a, b] = [squares[from], squares[to]];
        if (
          before[from] === after[to] &&
          before[other] === after[lands] &&
          isKing(before[from]) &&
          a.rank === b.rank &&
          Math.abs(a.file - b.file) === 2 &&
          squares[lands].number === (a.number + b.number) / 2 &&
          squares[other].rank === a.rank &&
          squares[other].file === (b.file > a.file ? 7 : 0) &&
          !isKing(before[other])
        ) {
          return simple(from, to);
        }
      }
    }
  }
  throw unclear();
}
