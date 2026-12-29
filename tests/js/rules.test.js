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
const { ludo } = rules;

// Dice fairness: each seat should roll a six about one time in six, over many games.
for (const seats of [2, 4, 6]) {
  const rolls = Array(seats).fill(0), sixes = Array(seats).fill(0);
  for (let n = 0; n < 500; n++) {
    let state = ludo.start(seats);
    while (state.winner === null) {
      const seat = state.turn, move = ludo.legal(state)[0];
      state = ludo.apply(state, move);
      if (move.roll) { rolls[seat]++; if (state.rolled === 6) sixes[seat]++; }
    }
  }
  const percent = sixes.map((n, i) => (100 * n) / rolls[i]);
  console.log(`offline, ${seats} players, sixes per seat: ${percent.map((p) => p.toFixed(2) + "%").join(" ")}`);
  for (const p of percent) assert(Math.abs(p - 100 / 6) < 1, `seat rolled ${p}% sixes`);
}

// Star and start squares protect a token on both boards.
for (const seats of [4, 6]) {
  const length = seats * 13;
  for (let square = 0; square < length; square++) {
    if (square % 13 !== 0 && square % 13 !== 8) continue;
    const state = ludo.start(seats);
    state.tokens[0][0] = square; // colour 0 counts from square 0
    const from = (square - 13 - 1 + length * 2) % length; // colour 1 counts from square 13
    if (from + 1 > length - 2) continue; // colour 1 turns home before reaching it
    state.tokens[1][0] = from;
    state.turn = 1;
    state.dice = 1;
    assert.strictEqual(ludo.apply(state, { token: 0 }).tokens[0][0], square, `captured on safe square ${square}`);
  }
}

// The computer weighs safety, not only the leading token.
const board = ludo.start(2);
board.tokens = [[20, 2, -1, -1], [10, -1, -1, -1]]; // the opponent is on square 36
board.dice = 3;
board.tokens[0] = [40, 11, -1, -1]; // the token on 40 is four squares ahead of the opponent, so it should run
assert.deepStrictEqual(ludo.computer(board), { token: 0 });
board.tokens = [[34, 2, -1, -1], [10, -1, -1, -1]]; // square 34 is a star; leaving it for 37 is risky
assert.deepStrictEqual(ludo.computer(board), { token: 1 });
console.log("offline rules: all checks passed");
