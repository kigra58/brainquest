/* Draws a game state. Used by both online and offline play; rules live elsewhere. */
(() => {
  const el = (tag, className, text) => {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  };
  const button = (className, label, onClick) => {
    const node = el("button", className);
    node.type = "button";
    node.setAttribute("aria-label", label);
    if (onClick) node.addEventListener("click", onClick);
    else node.tabIndex = -1;
    return node;
  };
  const square = (i) => "abcdefgh"[i % 8] + (8 - Math.floor(i / 8));

  /* The 52 track squares of a 15x15 board, starting at colour 0's entry. */
  const TRACK = [];
  const line = (r, c, dr, dc, n) => { for (let i = 0; i < n; i++) TRACK.push([r + dr * i, c + dc * i]); };
  line(6, 1, 0, 1, 5); line(5, 6, -1, 0, 6); line(0, 7, 0, 1, 2); line(1, 8, 1, 0, 5);
  line(6, 9, 0, 1, 6); line(7, 14, 1, 0, 2); line(8, 13, 0, -1, 5); line(9, 8, 1, 0, 6);
  line(14, 7, 0, -1, 2); line(13, 6, -1, 0, 5); line(8, 5, 0, -1, 6); line(7, 0, -1, 0, 2);
  const LANES = [[[7, 1], [0, 1]], [[1, 7], [1, 0]], [[7, 13], [0, -1]], [[13, 7], [-1, 0]]];
  const YARDS = [[0, 0], [0, 9], [9, 9], [9, 0]];
  const COLOURS = ["Red", "Green", "Yellow", "Blue"];
  const PIPS = { 1: [4], 2: [0, 8], 3: [0, 4, 8], 4: [0, 2, 6, 8], 5: [0, 2, 4, 6, 8], 6: [0, 2, 3, 5, 6, 8] };
  const STARS = [8, 21, 34, 47];
  const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;

  /* Centre of the square a token is on, as percentages of the board. */
  const centre = (colour, progress, index) => {
    let cell;
    if (progress < 0) cell = [YARDS[colour][0] + 1.5 + (index > 1 ? 2 : 0), YARDS[colour][1] + 1.5 + (index % 2) * 2];
    else if (progress <= 50) cell = TRACK[(colour * 13 + progress) % 52];
    else if (progress < 56) { const [[r, c], [dr, dc]] = LANES[colour]; cell = [r + dr * (progress - 51), c + dc * (progress - 51)]; }
    else cell = [[7, 6], [6, 7], [7, 8], [8, 7]][colour];
    return { top: ((cell[0] + 0.5) / 15) * 100, left: ((cell[1] + 0.5) / 15) * 100 };
  };

  function buildLudo() {
    const grid = el("div", "ludo");
    const at = (r, c, className, h = 1, w = 1) => {
      const node = el("div", className);
      node.style.gridArea = `${r + 1} / ${c + 1} / span ${h} / span ${w}`;
      grid.append(node);
      return node;
    };
    const plates = YARDS.map(([r, c], colour) => {
      const yard = at(r, c, `yard y${colour}`, 6, 6);
      const base = el("div", "base");
      for (let i = 0; i < 4; i++) base.append(el("i", "slot"));
      const plate = el("span", "plate");
      yard.append(base, plate);
      return { yard, plate };
    });
    TRACK.forEach(([r, c], i) => {
      const start = i % 13 === 0;
      at(r, c, `path${start ? ` l${i / 13} start` : ""}${STARS.includes(i) ? " star" : ""}`).textContent = start ? ["➜", "⬇", "⬅", "⬆"][i / 13] : STARS.includes(i) ? "★" : "";
    });
    LANES.forEach(([[r, c], [dr, dc]], colour) => { for (let i = 0; i < 5; i++) at(r + dr * i, c + dc * i, `path lane l${colour}`); });
    at(6, 6, "goal", 3, 3).append(el("span", "", "★"));
    return { grid, plates, tokens: new Map(), seen: new Map(), die: null };
  }

  function ludo(root, { state, legal, seat, onMove, memory, names }) {
    const view = (memory.ludo ||= buildLudo());
    view.plates.forEach(({ yard, plate }, colour) => {
      const owner = state.colors.indexOf(colour);
      yard.classList.toggle("empty-seat", owner < 0);
      yard.classList.toggle("turn", owner === state.turn && state.winner === null);
      const home = owner < 0 ? 0 : state.tokens[owner].filter((p) => p === 56).length;
      plate.textContent = owner < 0 ? "" : `${names?.[owner] ?? COLOURS[colour]} · ${home}/4`;
    });
    const stacks = new Map();
    const live = new Set();
    state.tokens.forEach((tokens, owner) => tokens.forEach((progress, index) => {
      const colour = state.colors[owner];
      const id = `${colour}-${index}`;
      live.add(id);
      let token = view.tokens.get(id);
      if (!token) {
        token = button(`token t${colour}`, `${COLOURS[colour]} token ${index + 1}`, () => token.move?.());
        token.tabIndex = 0;
        token.dataset.id = id;
        view.tokens.set(id, token);
        view.grid.append(token);
      }
      const spot = centre(colour, progress, index);
      const key = `${spot.top},${spot.left}`;
      const stack = stacks.get(key) || 0;
      stacks.set(key, stack + 1);
      const previous = view.seen.get(id);
      /* Hop square by square along the route actually travelled. */
      if (previous !== undefined && previous !== progress && !still()) {
        const route = [];
        if (progress > previous) for (let p = Math.max(previous, 0); p <= progress; p++) route.push(centre(colour, p, index));
        else route.push(centre(colour, previous, index), spot);
        if (previous < 0) route.unshift(centre(colour, previous, index));
        const frames = route.flatMap((c, i) => {
          const frame = { top: `${c.top}%`, left: `${c.left}%`, scale: 1 };
          return i < route.length - 1 ? [frame, { top: `${(c.top + route[i + 1].top) / 2}%`, left: `${(c.left + route[i + 1].left) / 2}%`, scale: 1.45 }] : [frame];
        });
        token.animate(frames, { duration: Math.min(160 * route.length, 1100), easing: "linear" });
      }
      view.seen.set(id, progress);
      token.dataset.stack = `${key}#${stack}`;
      token.style.top = `${spot.top}%`;
      token.style.left = `${spot.left}%`;
      const can = owner === seat && state.turn === seat && legal.some((m) => m.token === index);
      token.classList.toggle("can", can);
      token.disabled = !can;
      token.move = can ? () => onMove({ token: index }) : null;
    }));
    view.tokens.forEach((token) => {
      const [key, stack] = (token.dataset.stack || "#0").split("#");
      const shared = stacks.get(key) > 1 && !key.startsWith("-");
      const inYard = token.style.top && state.tokens.some((list, o) => list.some((pr, i) => pr < 0 && `${state.colors[o]}-${i}` === token.dataset.id));
      token.classList.toggle("shared", shared && !inYard);
      if (shared && !inYard) {
        const [top, left] = key.split(",").map(Number);
        token.style.top = `${top + (Math.floor((Number(stack) % 4) / 2) ? 1.3 : -1.3)}%`;
        token.style.left = `${left + (Number(stack) % 2 ? 1.5 : -1.5)}%`;
      }
    });
    view.tokens.forEach((token, id) => { if (!live.has(id)) { token.remove(); view.tokens.delete(id); view.seen.delete(id); } });

    const bar = el("div", "ludo-bar");
    const colour = state.colors[state.turn];
    const canRoll = legal.some((m) => m.roll);
    const die = button(`die d${colour}${canRoll ? " ready" : ""}`, state.rolled ? `Die shows ${state.rolled}` : "Die", canRoll ? () => onMove({ roll: true }) : null);
    die.disabled = !canRoll;
    for (let i = 0; i < 9; i++) die.append(el("i", PIPS[state.rolled || 6].includes(i) ? "pip" : ""));
    /* Tumble only when the die has just been thrown. */
    const thrown = `${state.note}|${state.turn}|${state.dice}`;
    if (view.die !== null && view.die !== thrown && state.note.startsWith("Rolled") && !still()) {
      die.animate([{ rotate: "0deg", scale: 0.6 }, { rotate: "400deg", scale: 1.25 }, { rotate: "360deg", scale: 1 }], { duration: 520, easing: "ease-out" });
    }
    view.die = thrown;
    const info = el("div", "ludo-info");
    info.append(el("span", `badge l${colour}`, `${names?.[state.turn] ?? COLOURS[colour]} to play`),
      el("span", "small muted", canRoll ? "Press the die to roll" : legal.length ? "Pick a glowing token" : state.note || ""),
      el("span", "small", legal.length || canRoll ? state.note || "" : ""));
    bar.append(die, info);
    if (view.grid.parentNode !== root) root.replaceChildren(view.grid);
    view.bar?.remove();
    view.bar = bar;
    root.append(bar);
  }

  function checkers(root, { state, legal, seat, onMove, memory }) {
    const grid = el("div", "chess checkers");
    const flip = seat === 1;
    if (state.chain !== null && state.chain !== undefined) memory.from = state.chain;
    for (let k = 0; k < 64; k++) {
      const i = flip ? 63 - k : k;
      const piece = state.board[i];
      const target = legal.find((m) => m.from === memory.from && m.to === i);
      const mine = legal.some((m) => m.from === i);
      const cell = button(`sq ${(Math.floor(i / 8) + i) % 2 ? "dark" : "light"}`,
        `${square(i)} ${piece === "." ? "empty" : `${piece.toLowerCase() === "r" ? "red" : "black"}${piece === piece.toUpperCase() ? " king" : ""}`}`,
        mine || target ? () => {
          if (target) { memory.from = null; return onMove({ from: target.from, to: i }); }
          memory.from = i;
          memory.redraw();
        } : null);
      cell.dataset.i = i;
      if (piece !== ".") cell.append(el("span", `man ${piece.toLowerCase() === "r" ? "red" : "black"}`, piece === piece.toUpperCase() ? "♛\uFE0E" : ""));
      cell.classList.toggle("selected", memory.from === i);
      cell.classList.toggle("target", !!target);
      cell.classList.toggle("movable", mine && memory.from === null);
      cell.classList.toggle("last", !!state.last?.includes(i));
      grid.append(cell);
    }
    root.append(grid);
  }

  const score = (cells, names, labels, style = "owner") => {
    const bar = el("div", "row center wrap");
    labels.forEach((label, p) => bar.append(el("span", `badge ${style}${p + 1}`, `${names?.[p] ?? label}: ${cells.filter((c) => c === p + 1).length}`)));
    return bar;
  };

  function reversi(root, { state, legal, onMove, names }) {
    const grid = el("div", "reversi");
    for (let i = 0; i < 64; i++) {
      const can = legal.some((m) => m.cell === i);
      const cell = button(`felt${can ? " can" : ""}`, `${square(i)}${state.cells[i] ? `, ${state.cells[i] === 1 ? "black" : "white"}` : ""}`, can ? () => onMove({ cell: i }) : null);
      if (state.cells[i]) cell.append(el("span", `disc d${state.cells[i]}${state.last === i ? " fresh" : ""}`));
      grid.append(cell);
    }
    root.append(grid, score(state.cells, names, ["Black", "White"], "disc-score"), el("p", "small muted center", state.note || ""));
  }

  function gomoku(root, { state, legal, onMove }) {
    const grid = el("div", "gomoku");
    const open = new Set(legal.map((m) => m.cell));
    for (let i = 0; i < 225; i++) {
      const cell = button("point", `Row ${Math.floor(i / 15) + 1}, column ${(i % 15) + 1}${state.cells[i] ? `, ${state.cells[i] === 1 ? "black" : "white"}` : ""}`, open.has(i) ? () => onMove({ cell: i }) : null);
      if (state.cells[i]) cell.append(el("span", `disc d${state.cells[i]}${state.last === i ? " fresh" : ""}`));
      grid.append(cell);
    }
    root.append(grid, el("p", "small muted center", "Five in a row wins"));
  }

  const OWNERS = ["Cyan", "Coral", "Gold", "Violet"];
  function dots(root, { state, legal, onMove, names }) {
    const grid = el("div", "dots");
    const open = new Set(legal.map((m) => m.edge));
    for (let r = 0; r < 11; r++) {
      for (let c = 0; c < 11; c++) {
        if (r % 2 === 0 && c % 2 === 0) grid.append(el("i", "dot-point"));
        else if (r % 2 === 1 && c % 2 === 1) {
          const owner = state.boxes[((r - 1) / 2) * 5 + (c - 1) / 2];
          grid.append(el("div", `box${owner ? ` owner${owner}` : ""}`, owner ? ((n) => (/^Player \d$/.test(n) ? `P${n.slice(-1)}` : n.slice(0, 1).toUpperCase()))(names?.[owner - 1] ?? OWNERS[owner - 1]) : ""));
        } else {
          const horizontal = r % 2 === 0;
          const edge = horizontal ? (r / 2) * 5 + (c - 1) / 2 : 30 + ((r - 1) / 2) * 6 + c / 2;
          const line = button(`edge ${horizontal ? "h" : "v"}${state.edges[edge] ? ` owner${state.edges[edge]}` : ""}`, `${horizontal ? "Horizontal" : "Vertical"} line ${edge + 1}`,
            open.has(edge) ? () => onMove({ edge }) : null);
          line.classList.toggle("fresh", state.last === edge);
          line.dataset.edge = edge;
          grid.append(line);
        }
      }
    }
    root.append(grid, score(state.boxes, names, OWNERS.slice(0, state.seats)), el("p", "small muted center", state.note || ""));
  }

  function four(root, { state, legal, onMove }) {
    const grid = el("div", "four");
    for (let i = 0; i < 42; i++) {
      const col = i % 7;
      const can = legal.some((m) => m.col === col);
      const cell = button(`hole p${state.cells[i]}`, `Column ${col + 1}, row ${Math.floor(i / 7) + 1}${state.cells[i] ? `, player ${state.cells[i]}` : ""}`,
        can ? () => onMove({ col }) : null);
      cell.classList.toggle("last", state.last === i);
      grid.append(cell);
    }
    root.append(grid);
  }

  function tictactoe(root, { state, legal, onMove }) {
    const grid = el("div", "ttt");
    for (let i = 0; i < 9; i++) {
      const can = legal.some((m) => m.cell === i);
      const cell = button(`mark p${state.cells[i]}`, `Square ${i + 1}${state.cells[i] ? `, ${state.cells[i] === 1 ? "X" : "O"}` : ""}`, can ? () => onMove({ cell: i }) : null);
      cell.textContent = ["", "✕", "◯"][state.cells[i]];
      grid.append(cell);
    }
    root.append(grid);
  }

  const renderers = { chess: (root, model) => BQChessBoard(root, model), ludo, four, tictactoe, checkers, reversi, gomoku, dots };
  /* Returns a draw function that keeps selection state between redraws. */
  window.BQBoards = (root, game) => {
    const memory = { from: null, pending: null };
    let model;
    const draw = (next) => {
      if (next !== model) { memory.from = null; memory.pending = null; }
      model = next;
      /* Ludo and chess keep their boards between draws so that pieces can travel. */
      if (game !== "ludo" && game !== "chess") root.replaceChildren();
      renderers[game](root, { ...model, memory });
      /* Redraws of the same position (selection, presence) compare equal and animate nothing. */
      BQBoardFx(root, game, memory.seen, model.state);
      memory.seen = model.state;
    };
    memory.redraw = () => draw(model);
    memory.promote = (move) => { memory.pending = move; draw(model); };
    return draw;
  };
})();
