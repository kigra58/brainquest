/* Offline rules. They mirror the server's (src/multiplayer), which stays authoritative online. */
(() => {
  const step = (i, dr, dc) => {
    const r = Math.floor(i / 8) + dr, c = (i % 8) + dc;
    return r >= 0 && r < 8 && c >= 0 && c < 8 ? r * 8 + c : null;
  };
  const owner = (p) => (p === "." ? null : p === p.toUpperCase() ? 0 : 1);
  const KNIGHT = [[-2, -1], [-2, 1], [-1, -2], [-1, 2], [1, -2], [1, 2], [2, -1], [2, 1]];
  const DIAGONAL = [[-1, -1], [-1, 1], [1, -1], [1, 1]];
  const STRAIGHT = [[-1, 0], [1, 0], [0, -1], [0, 1]];
  const ALL = [...DIAGONAL, ...STRAIGHT];

  function attacked(b, at, by) {
    const is = (i, kind) => i !== null && owner(b[i]) === by && b[i].toLowerCase() === kind;
    const back = by === 0 ? 1 : -1;
    if (is(step(at, back, -1), "p") || is(step(at, back, 1), "p")) return true;
    if (KNIGHT.some(([r, c]) => is(step(at, r, c), "n"))) return true;
    for (const [dirs, slider] of [[DIAGONAL, "b"], [STRAIGHT, "r"]]) {
      for (const [dr, dc] of dirs) {
        let i = at, distance = 0;
        while ((i = step(i, dr, dc)) !== null) {
          distance++;
          if (b[i] !== ".") {
            if (is(i, slider) || is(i, "q") || (distance === 1 && is(i, "k"))) return true;
            break;
          }
        }
      }
    }
    return false;
  }
  const inCheck = (b, side) => { const k = b.indexOf(side ? "k" : "K"); return k >= 0 && attacked(b, k, 1 - side); };

  function pseudo(s) {
    const b = s.board, out = [];
    const add = (from, to, pawn) => {
      if (pawn && (to < 8 || to >= 56)) for (const promo of ["q", "r", "b", "n"]) out.push({ from, to, promo });
      else out.push({ from, to, promo: null });
    };
    const free = (i) => i !== null && owner(b[i]) !== s.turn;
    for (let from = 0; from < 64; from++) {
      if (owner(b[from]) !== s.turn) continue;
      const kind = b[from].toLowerCase();
      if (kind === "p") {
        const [ahead, home] = s.turn === 0 ? [-1, 6] : [1, 1];
        const one = step(from, ahead, 0);
        if (one !== null && b[one] === ".") {
          add(from, one, true);
          const two = step(one, ahead, 0);
          if (Math.floor(from / 8) === home && two !== null && b[two] === ".") add(from, two, true);
        }
        for (const dc of [-1, 1]) {
          const to = step(from, ahead, dc);
          if (to !== null && (owner(b[to]) === 1 - s.turn || s.ep === to)) add(from, to, true);
        }
      } else if (kind === "n" || kind === "k") {
        for (const [r, c] of kind === "n" ? KNIGHT : ALL) { const to = step(from, r, c); if (free(to)) add(from, to, false); }
        if (kind === "k") {
          const [home, short, long, rook] = s.turn === 0 ? [60, "K", "Q", "R"] : [4, "k", "q", "r"];
          const safe = (i) => !attacked(b, i, 1 - s.turn);
          const clear = (list) => list.every((i) => b[i] === ".");
          if (from === home && safe(home)) {
            if (s.castle.includes(short) && b[home + 3] === rook && clear([home + 1, home + 2]) && safe(home + 1)) add(from, home + 2, false);
            if (s.castle.includes(long) && b[home - 4] === rook && clear([home - 1, home - 2, home - 3]) && safe(home - 1)) add(from, home - 2, false);
          }
        }
      } else {
        for (const [dr, dc] of kind === "b" ? DIAGONAL : kind === "r" ? STRAIGHT : ALL) {
          let to = step(from, dr, dc);
          while (free(to)) { add(from, to, false); if (b[to] !== ".") break; to = step(to, dr, dc); }
        }
      }
    }
    return out;
  }

  function play(s, m) {
    const b = [...s.board], piece = b[m.from], pawn = piece.toLowerCase() === "p", capture = b[m.to] !== ".";
    if (pawn && s.ep === m.to) b[s.turn === 0 ? m.to + 8 : m.to - 8] = ".";
    b[m.to] = m.promo ? (s.turn === 0 ? m.promo.toUpperCase() : m.promo) : piece;
    b[m.from] = ".";
    if (piece.toLowerCase() === "k" && Math.abs(m.from - m.to) === 2) {
      const [a, z] = m.to > m.from ? [m.from + 3, m.from + 1] : [m.from - 4, m.from - 1];
      b[z] = b[a]; b[a] = ".";
    }
    let castle = s.castle;
    for (const [sq, lost] of [[60, "KQ"], [4, "kq"], [63, "K"], [56, "Q"], [7, "k"], [0, "q"]]) {
      if (m.from === sq || m.to === sq) castle = [...castle].filter((c) => !lost.includes(c)).join("");
    }
    return { ...s, board: b.join(""), turn: 1 - s.turn, castle, ep: pawn && Math.abs(m.from - m.to) === 16 ? (m.from + m.to) / 2 : null,
      half: pawn || capture ? 0 : s.half + 1, last: [m.from, m.to] };
  }
  const moves = (s) => pseudo(s).filter((m) => !inCheck(play(s, m).board, s.turn));

  function judge(n) {
    n.check = inCheck(n.board, n.turn);
    const key = `${n.board}${n.turn}${n.castle}${n.ep}`;
    n.seen = [...(n.half === 0 ? [] : n.seen), key];
    let draw = null;
    if (!moves(n).length) {
      if (n.check) { n.winner = 1 - n.turn; n.note = "Checkmate"; } else draw = "Stalemate";
    } else if (n.half >= 100) draw = "Draw by the fifty move rule";
    else if (n.seen.filter((k) => k === key).length >= 3) draw = "Draw by repetition";
    else {
      const others = [...n.board].filter((c) => !".kK".includes(c));
      if (!others.length || (others.length === 1 && "bnBN".includes(others[0]))) draw = "Draw: not enough pieces to mate";
    }
    if (draw) { n.winner = -1; n.note = draw; }
    return n;
  }

  const VALUE = { p: 1, n: 3, b: 3, r: 5, q: 9, k: 0 };
  const material = (s, side) => [...s.board].reduce((t, p) => (p === "." ? t : t + (owner(p) === side ? 1 : -1) * VALUE[p.toLowerCase()]), 0);
  const pick = (list, score) => {
    let best = -Infinity, chosen = [];
    for (const item of list) {
      const v = score(item);
      if (v > best) { best = v; chosen = [item]; } else if (v === best) chosen.push(item);
    }
    return chosen[Math.floor(Math.random() * chosen.length)];
  };

  const chess = {
    seats: 2,
    start: () => ({ board: "rnbqkbnrpppppppp................................PPPPPPPPRNBQKBNR", turn: 0, castle: "KQkq", ep: null, half: 0, seen: [], last: null, check: false, winner: null, note: "" }),
    legal: (s) => (s.winner === null ? moves(s) : []),
    apply: (s, m) => judge(play(s, moves(s).find((x) => x.from === m.from && x.to === m.to && (!x.promo || x.promo === (m.promo || "q"))))),
    /* Looks one reply ahead: mate if possible, otherwise the best material balance. */
    computer(s) {
      return pick(this.legal(s), (m) => {
        const after = judge(play(s, m));
        if (after.winner === s.turn) return 1000;
        if (after.winner === -1) return -0.5;
        const replies = moves(after);
        return Math.min(...replies.map((r) => material(play(after, r), s.turn))) + (after.check ? 0.2 : 0);
      });
    },
  };

  const wins = (cells, width, need, at) => {
    const height = cells.length / width, r = Math.floor(at / width), c = at % width;
    return [[0, 1], [1, 0], [1, 1], [1, -1]].some(([dr, dc]) => {
      let n = 1;
      for (const sign of [1, -1]) {
        for (let k = 1; k < need; k++) {
          const y = r + dr * k * sign, x = c + dc * k * sign;
          if (y < 0 || x < 0 || y >= height || x >= width || cells[y * width + x] !== cells[at]) break;
          n++;
        }
      }
      return n >= need;
    });
  };
  const line = (size, width, need, legal, target) => ({
    seats: 2,
    start: () => ({ cells: Array(size).fill(0), turn: 0, winner: null, last: null }),
    legal: (s) => (s.winner === null ? legal(s) : []),
    apply(s, m) {
      const cells = [...s.cells], at = target(s, m);
      cells[at] = s.turn + 1;
      const winner = wins(cells, width, need, at) ? s.turn : cells.includes(0) ? null : -1;
      return { cells, turn: 1 - s.turn, winner, last: at };
    },
    computer(s) {
      /* Win now, otherwise block, otherwise avoid handing over a win and favour the centre. */
      return pick(this.legal(s), (m) => {
        const after = this.apply(s, m);
        if (after.winner === s.turn) return 100;
        const asThem = this.apply({ ...s, turn: 1 - s.turn }, m);
        if (asThem.winner === 1 - s.turn) return 50;
        const gift = this.legal(after).some((r) => this.apply(after, r).winner === after.turn);
        const column = after.last % width;
        return (gift ? -40 : 0) - Math.abs(column - (width - 1) / 2);
      });
    },
  });
  const four = line(42, 7, 4, (s) => [0, 1, 2, 3, 4, 5, 6].filter((c) => !s.cells[c]).map((col) => ({ col })),
    (s, m) => [5, 4, 3, 2, 1, 0].map((r) => r * 7 + m.col).find((i) => !s.cells[i]));
  const tictactoe = line(9, 3, 3, (s) => s.cells.flatMap((v, cell) => (v ? [] : [{ cell }])), (_, m) => m.cell);

  /* Five or six players use the six-armed board; 13 squares to an arm, the start and the star are safe. */
  const track = (s) => (s.tokens.length > 4 ? 78 : 52);
  const goal = (s) => track(s) + 4;
  const spot = (s, colour, p) => (colour * 13 + p) % track(s);
  const safe = (square) => square % 13 === 0 || square % 13 === 8;
  const movable = (s, die) => [0, 1, 2, 3].filter((t) => { const p = s.tokens[s.turn][t]; return p < 0 ? die === 6 : p < goal(s) && p + die <= goal(s); });
  const pass = (s) => { s.turn = (s.turn + 1) % s.tokens.length; s.sixes = 0; s.dice = null; };
  const ludo = {
    seats: 6,
    start: (seats = 2) => ({ tokens: Array.from({ length: seats }, () => [-1, -1, -1, -1]), colors: seats === 2 ? [0, 2] : [0, 1, 2, 3, 4, 5].slice(0, seats), turn: 0, dice: null, rolled: null, sixes: 0, winner: null, note: "Roll a 6 to bring out a token" }),
    legal: (s) => (s.winner !== null ? [] : s.dice === null ? [{ roll: true }] : movable(s, s.dice).map((token) => ({ token }))),
    apply(state, m, die = 1 + Math.floor(Math.random() * 6)) {
      const s = structuredClone(state);
      if (m.roll) {
        s.rolled = die; s.note = `Rolled ${die}`; s.sixes = die === 6 ? s.sixes + 1 : 0;
        if (s.sixes === 3) { s.note = "Three sixes in a row: turn lost"; pass(s); }
        else if (!movable(s, die).length) { s.note = `Rolled ${die}: no move`; pass(s); }
        else s.dice = die;
        return s;
      }
      const seat = s.turn, from = s.tokens[seat][m.token], to = from < 0 ? 0 : from + s.dice;
      s.tokens[seat][m.token] = to;
      let again = s.dice === 6 || to === goal(s);
      s.note = `Moved ${s.dice}`;
      const last = track(s) - 2, at = spot(s, s.colors[seat], to);
      if (to <= last && !safe(at)) {
        s.tokens.forEach((tokens, other) => tokens.forEach((p, i) => {
          if (other !== seat && p >= 0 && p <= last && spot(s, s.colors[other], p) === at) { tokens[i] = -1; again = true; s.note = "Captured a token!"; }
        }));
      }
      if (s.tokens[seat].every((p) => p === goal(s))) { s.winner = seat; s.note = "All tokens home"; s.dice = null; }
      else if (again) s.dice = null;
      else pass(s);
      return s;
    },
    computer(s) {
      const me = s.turn, last = track(s) - 2;
      /* Opposing tokens that could land on this progress of mine with one roll. */
      const threats = (tokens, progress) => {
        if (progress < 0 || progress > last) return 0;
        const at = spot(s, s.colors[me], progress);
        if (safe(at)) return 0;
        return tokens.reduce((n, list, other) => n + (other === me ? 0 : list.filter((p) => {
          if (p < 0 || p > last) return false;
          const gap = (at - spot(s, s.colors[other], p) + track(s)) % track(s);
          return gap >= 1 && gap <= 6 && p + gap <= last;
        }).length), 0);
      };
      /* What would be lost if the token were captured: the further along, the more. */
      const stake = (progress) => 20 + progress;
      return pick(this.legal(s), (m) => {
        if (m.roll) return 0;
        const from = s.tokens[me][m.token], to = from < 0 ? 0 : from + s.dice;
        const next = this.apply(s, m);
        const taken = s.tokens.reduce((sum, list, other) => sum + (other === me ? 0 : list.reduce((n, p, i) => n + (p >= 0 && next.tokens[other][i] < 0 ? 40 + p : 0), 0)), 0);
        let score = taken + (to === goal(s) ? 80 : 0) + (from < 0 ? 45 : 0);
        if (to > last && from <= last) score += 25;
        if (to <= last && safe(spot(s, s.colors[me], to))) score += 15;
        if (threats(s.tokens, from)) score += stake(from) * 0.6;
        if (threats(next.tokens, to)) score -= stake(to) * 0.8;
        return score + (to / goal(s)) * 10;
      });
    },
  };

  const gomoku = line(225, 15, 5, (s) => s.cells.flatMap((v, cell) => (v ? [] : [{ cell }])), (_, m) => m.cell);
  /* Only points next to a stone are worth a look on the big board. */
  gomoku.computer = function (s) {
    const near = (i) => [-16, -15, -14, -1, 1, 14, 15, 16].some((d) => s.cells[i + d] && Math.abs(((i + d) % 15) - (i % 15)) <= 1);
    const run = (i, disc) => Math.max(...[[0, 1], [1, 0], [1, 1], [1, -1]].map(([dr, dc]) => {
      let n = 1;
      for (const sign of [1, -1]) {
        for (let k = 1; k < 5; k++) {
          const r = Math.floor(i / 15) + dr * k * sign, c = (i % 15) + dc * k * sign;
          if (r < 0 || c < 0 || r >= 15 || c >= 15 || s.cells[r * 15 + c] !== disc) break;
          n++;
        }
      }
      return n;
    }));
    const options = this.legal(s).filter((m) => near(m.cell));
    if (!options.length) return { cell: 112 };
    return pick(options, (m) => {
      const mine = run(m.cell, s.turn + 1), theirs = run(m.cell, 2 - s.turn);
      return Math.max(10 ** mine * 1.2, 10 ** theirs) - Math.hypot(Math.floor(m.cell / 15) - 7, (m.cell % 15) - 7) / 10;
    });
  };

  /* Checkers */
  const side = (p) => ({ r: 0, b: 1 })[p.toLowerCase()];
  const reach = (board, i, jumps) => {
    const piece = board[i], mine = side(piece);
    if (mine === undefined) return [];
    const rows = piece === piece.toUpperCase() ? [-1, 1] : mine === 0 ? [-1] : [1];
    const out = [];
    for (const dr of rows) {
      for (const dc of [-1, 1]) {
        const near = step(i, dr, dc);
        if (near === null) continue;
        if (!jumps) { if (board[near] === ".") out.push({ from: i, to: near }); }
        else if (side(board[near]) === 1 - mine) {
          const far = step(near, dr, dc);
          if (far !== null && board[far] === ".") out.push({ from: i, to: far });
        }
      }
    }
    return out;
  };
  const draughts = (s) => {
    if (s.chain !== null) return reach(s.board, s.chain, true);
    const mine = [...s.board].flatMap((p, i) => (side(p) === s.turn ? [i] : []));
    const jumps = mine.flatMap((i) => reach(s.board, i, true));
    return jumps.length ? jumps : mine.flatMap((i) => reach(s.board, i, false));
  };
  const checkers = {
    seats: 2,
    start: () => ({ board: Array.from({ length: 64 }, (_, i) => { const r = Math.floor(i / 8); return (r + (i % 8)) % 2 && r < 3 ? "b" : (r + (i % 8)) % 2 && r > 4 ? "r" : "."; }).join(""), turn: 0, chain: null, quiet: 0, last: null, winner: null, note: "" }),
    legal: (s) => (s.winner === null ? draughts(s) : []),
    apply(state, m) {
      const b = [...state.board], jump = Math.abs(Math.floor(m.from / 8) - Math.floor(m.to / 8)) === 2;
      const man = b[m.from] === b[m.from].toLowerCase();
      b[m.to] = b[m.from];
      b[m.from] = ".";
      if (jump) b[(m.from + m.to) / 2] = ".";
      const crowned = man && Math.floor(m.to / 8) === (state.turn === 0 ? 0 : 7);
      if (crowned) b[m.to] = b[m.to].toUpperCase();
      const s = { ...state, board: b.join(""), quiet: jump || man ? 0 : state.quiet + 1, last: [m.from, m.to], chain: null, note: "" };
      if (jump && !crowned && reach(s.board, m.to, true).length) return { ...s, chain: m.to, note: "Jump again" };
      s.turn = 1 - s.turn;
      if (!draughts(s).length) { s.winner = state.turn; s.note = "No moves left for the opponent"; }
      else if (s.quiet >= 80) { s.winner = -1; s.note = "Draw: no progress"; }
      return s;
    },
    computer(s) {
      const count = (board, who) => [...board].reduce((t, p) => (side(p) === undefined ? t : t + (side(p) === who ? 1 : -1) * (p === p.toUpperCase() ? 1.6 : 1)), 0);
      return pick(this.legal(s), (m) => {
        const after = this.apply(s, m);
        if (after.winner === s.turn) return 100;
        const risk = after.turn !== s.turn && draughts(after).some((r) => Math.abs(Math.floor(r.from / 8) - Math.floor(r.to / 8)) === 2);
        return count(after.board, s.turn) - (risk ? 1.2 : 0);
      });
    },
  };

  /* Reversi */
  const flips = (cells, at, disc) => {
    if (cells[at]) return [];
    const out = [];
    for (const [dr, dc] of ALL) {
      let i = step(at, dr, dc);
      const run = [];
      while (i !== null && cells[i] && cells[i] !== disc) { run.push(i); i = step(i, dr, dc); }
      if (i !== null && cells[i] === disc) out.push(...run);
    }
    return out;
  };
  const places = (cells, disc) => cells.flatMap((_, i) => (flips(cells, i, disc).length ? [{ cell: i }] : []));
  const reversi = {
    seats: 2,
    start: () => { const cells = Array(64).fill(0); cells[27] = cells[36] = 2; cells[28] = cells[35] = 1; return { cells, turn: 0, last: null, winner: null, note: "" }; },
    legal: (s) => (s.winner === null ? places(s.cells, s.turn + 1) : []),
    apply(s, m) {
      const cells = [...s.cells], disc = s.turn + 1;
      for (const i of [...flips(cells, m.cell, disc), m.cell]) cells[i] = disc;
      const next = { cells, turn: s.turn, last: m.cell, winner: null, note: "" };
      if (places(cells, 3 - disc).length) next.turn = 1 - s.turn;
      else if (places(cells, disc).length) next.note = "The opponent has no move and passes";
      else {
        const a = cells.filter((c) => c === 1).length, b = cells.filter((c) => c === 2).length;
        next.winner = a > b ? 0 : b > a ? 1 : -1;
        next.note = `${a} to ${b}`;
      }
      return next;
    },
    computer(s) {
      /* Corners are permanent; squares beside them give them away. */
      return pick(this.legal(s), ({ cell }) => {
        const r = Math.floor(cell / 8), c = cell % 8, edge = (v) => v === 0 || v === 7, beside = (v) => v === 1 || v === 6;
        const worth = edge(r) && edge(c) ? 100 : (beside(r) || edge(r)) && (beside(c) || edge(c)) && (beside(r) || beside(c)) ? -30 : edge(r) || edge(c) ? 8 : 0;
        return worth + flips(s.cells, cell, s.turn + 1).length;
      });
    },
  };

  /* Dots and Boxes: edges 0-29 are horizontal, 30-59 vertical. */
  const sides = (b) => { const r = Math.floor(b / 5), c = b % 5, v = 30 + r * 6 + c; return [r * 5 + c, (r + 1) * 5 + c, v, v + 1]; };
  const dots = {
    seats: 4,
    start: (seats = 2) => ({ edges: Array(60).fill(0), boxes: Array(25).fill(0), seats, turn: 0, last: null, winner: null, note: "Close a box to draw again" }),
    legal: (s) => (s.winner === null ? s.edges.flatMap((v, edge) => (v ? [] : [{ edge }])) : []),
    apply(state, m) {
      const s = structuredClone(state), me = s.turn + 1;
      s.edges[m.edge] = me;
      s.last = m.edge;
      let claimed = false;
      s.boxes.forEach((owner, b) => { if (!owner && sides(b).every((e) => s.edges[e])) { s.boxes[b] = me; claimed = true; } });
      s.note = claimed ? "Box claimed, draw again" : "";
      if (!claimed) s.turn = (s.turn + 1) % s.seats;
      if (!s.boxes.includes(0)) {
        const score = Array.from({ length: s.seats }, (_, p) => s.boxes.filter((b) => b === p + 1).length);
        const best = Math.max(...score), leaders = score.flatMap((v, i) => (v === best ? [i] : []));
        s.winner = leaders.length === 1 ? leaders[0] : -1;
        s.note = `${best} boxes`;
      }
      return s;
    },
    computer(s) {
      /* Take boxes; otherwise avoid giving a third side away. */
      return pick(this.legal(s), ({ edge }) => s.boxes.reduce((score, _, b) => {
        const list = sides(b);
        if (!list.includes(edge)) return score;
        const drawn = list.filter((e) => s.edges[e]).length;
        return score + (drawn === 3 ? 10 : drawn === 2 ? -5 : 0);
      }, 0));
    },
  };

  const rules = { chess, ludo, four, tictactoe, gomoku, checkers, reversi, dots, _chess: { moves, play } };
  if (typeof module !== "undefined") module.exports = rules;
  else window.BQRules = rules;
})();
