// Run with: node tests/js/rules.test.js
const assert = require("assert");
const rules = require("../../static/js/mp/rules.js");
const { moves, play } = rules._chess;
const perft = (s, d) => (d === 0 ? 1 : moves(s).reduce((n, m) => n + perft(play(s, m), d - 1), 0));

assert.deepStrictEqual([1, 2, 3].map((d) => perft(rules.chess.start(), d)), [20, 400, 8902]);
const tricky = { ...rules.chess.start(), board: "r...k..rp.ppqpb.bn..pnp....PN....p..P.....N..Q.pPPPBBPPPR...K..R" };
assert.deepStrictEqual([1, 2].map((d) => perft(tricky, d)), [48, 2039]);

// Computer against computer must only ever produce legal positions and reach an end or a cap.
for (const [name, seats] of [["four", 2], ["tictactoe", 2], ["ludo", 2], ["ludo", 4], ["ludo", 5], ["ludo", 6], ["chess", 2], ["gomoku", 2], ["checkers", 2], ["reversi", 2], ["dots", 2], ["dots", 4]]) {
  const game = rules[name];
  let state = game.start(seats);
  const limit = name === "chess" ? 60 : 5000;
  assert.strictEqual(game.legal(state).length > 0, true, name);
  for (let i = 0; i < limit && state.winner === null; i++) {
    const move = game.computer(state);
    assert(move, `${name} has no move`);
    state = game.apply(state, move);
  }
  if (name !== "chess") assert.notStrictEqual(state.winner, null, `${name} never finished`);
}
console.log("offline rules: all checks passed");
