// Run with: node tests/js/sfx.test.js
const assert = require("assert");
const fs = require("fs");
const { turnEvent, voices } = require("../../static/js/sfx.js");

// Every game has a sound, and no two games share an instrument or a winning tune.
const solo = fs.readdirSync(`${__dirname}/../../static/js/games`).map((f) => f.replace(".js", ""));
for (const game of [...solo, "chess", "ludo", "four", "tictactoe", "checkers", "reversi", "gomoku", "dots"]) assert(voices[game], `${game} has no sound`);
const all = Object.values(voices);
assert.strictEqual(new Set(all.map((v) => `${v.wave} ${v.pitch} ${v.length} ${v.bend}`)).size, all.length);
assert.strictEqual(new Set(all.map((v) => v.tune.join())).size, all.length);

const board = { board: "rp..", winner: null };
assert.strictEqual(turnEvent(undefined, board, 0), null);
assert.strictEqual(turnEvent(board, { ...board }, 0), null);
assert.strictEqual(turnEvent(board, { board: "r...", winner: null }, 0), "capture");
assert.strictEqual(turnEvent(board, { board: ".rp.", winner: null }, 0), "move");
assert.strictEqual(turnEvent(board, { ...board, winner: 1 }, 0), "lose");
assert.strictEqual(turnEvent(board, { ...board, winner: 0 }, 0), "win");
const ludo = { tokens: [[-1], [-1]], winner: null, note: "" };
assert.strictEqual(turnEvent(ludo, { ...ludo, note: "Rolled 3: no move" }, 0), "roll");
assert.strictEqual(turnEvent(ludo, { ...ludo, note: "Captured a token!" }, 0), "capture");
console.log("sounds: all checks passed");
