/* The chess board. It persists between draws so that pieces can travel instead of jumping. */
(() => {
  const SVG = "http://www.w3.org/2000/svg";
  const NAMES = { k: "king", q: "queen", r: "rook", b: "bishop", n: "knight", p: "pawn" };
  const VALUE = { p: 1, n: 3, b: 3, r: 5, q: 9, k: 0 };
  const START = { p: 8, n: 2, b: 2, r: 2, q: 1 };
  const BASE = '<path d="M11 34.500h23l1.500 3v2.500h-26v-2.500z"/>';
  /* Our own piece set, drawn on a 45 by 45 canvas. */
  const SHAPES = {
    p: '<path d="M17.500 20h10c-.5 6 3.500 10.500 6 14.500h-22c2.500-4 6.500-8.500 6-14.500z"/><path d="M15.500 18.500h14v3h-14z"/><circle cx="22.500" cy="13" r="6"/>',
    r: '<path d="M13 8h4.500v4h3V8h4v4h3V8H32v8.500l-3.500 3 1.500 15H15l1.500-15-3.500-3z"/><path class="detail" d="M16.500 19.500h12M15.500 30.500h14"/>',
    n: '<path d="M14.500 34.500c0-9 9-10.500 8.500-16.500l-5.500 3.500c-2.500 1.500-6-1-5-4l7-9 1-4.500 4.500 3.500c8 1.500 10.500 9 10.500 16.500 0 4-.8 7-.8 10.500z"/><circle class="eye" cx="20" cy="14" r="1.400"/><path class="detail" d="M28 13c3 4 3.500 10 2 17"/>',
    b: '<path d="M16 34.500l2-5h9l2 5z"/><path d="M22.500 10c7 5 10 10.500 6.500 16.500l-2 3.500h-9l-2-3.500C12.500 20.500 15.500 15 22.500 10z"/><circle cx="22.500" cy="8" r="2.800"/><path class="detail" d="M22.500 16v8M19 20h7"/>',
    q: '<path d="M9 14l6 12.500L16 11l6.500 14.500L29 11l1 15.500L36 14l-4 20.500H13z"/><circle cx="9" cy="12.500" r="2.600"/><circle cx="16" cy="9.500" r="2.600"/><circle cx="22.500" cy="8" r="2.600"/><circle cx="29" cy="9.500" r="2.600"/><circle cx="36" cy="12.500" r="2.600"/><path class="detail" d="M14 30.500h17"/>',
    k: '<path d="M21 4h3v4h4v3h-4v5h-3v-5h-4V8h4z"/><path d="M22.500 17c4.500-4.500 14-4 14 4 0 5.500-4.500 8-5.500 13.500H14C13 29 8.500 26.500 8.500 21c0-8 9.500-8.500 14-4z"/><path class="detail" d="M22.500 17v13M14.500 30.500h16"/>',
  };
  /* The 3D view has its own set, built like turned wood: round bodies lit from the left,
     with the top of every ring showing because the board is seen from above. */
  const turned = (piece) => {
    const tone = white(piece) ? "light" : "dark";
    const body = `url(#cb3-body-${tone})`, top = `url(#cb3-top-${tone})`, ball = `url(#cb3-ball-${tone})`;
    const path = (d, fill = body) => `<path fill="${fill}" d="${d}"/>`;
    const disc = (cx, cy, rx, ry, height) => path(`M${cx - rx} ${cy}v${height}a${rx} ${ry} 0 0 0 ${rx * 2} 0v${-height}z`)
      + `<ellipse fill="${top}" cx="${cx}" cy="${cy}" rx="${rx}" ry="${ry}"/>`;
    const orb = (cx, cy, r) => `<circle fill="${ball}" cx="${cx}" cy="${cy}" r="${r}"/>`;
    const stem = (low, high, y) => path(`M${22.5 - low} 35C${22.5 - high - 0.5} ${(35 + y) / 2 + 3} ${22.5 - high} ${y + 5} ${22.5 - high} ${y}h${high * 2}c0 5 0.500 ${(35 - y) / 2 - 2} ${low - high} ${35 - y}a${low} 2.500 0 0 1 ${-low * 2} 0z`);
    const foot = disc(22.5, 38, 14, 4.2, 3.2) + disc(22.5, 34.5, 11, 3.2, 3);
    const PARTS = {
      p: () => `<g transform="translate(22.5 34.5) scale(.9 .8) translate(-22.5 -34.5)">${stem(8, 3.6, 19)}${disc(22.5, 17.5, 7, 2.2, 2)}${orb(22.5, 10.5, 6.8)}</g>`,
      r: () => stem(8.5, 6.5, 13) + disc(22.5, 7, 9.5, 3, 6.5)
        + `<ellipse class="well" cx="22.5" cy="7" rx="6.2" ry="1.7"/>`
        + disc(22.5, 2.5, 2.6, 1, 3.5) + disc(15.5, 4.5, 2.6, 1, 3) + disc(29.5, 4.5, 2.6, 1, 3) + disc(22.5, 7, 2.6, 1, 3),
      b: () => stem(8, 3.4, 16) + disc(22.5, 14.5, 7, 2.2, 2)
        + path("M22.5-4C29 1 31.500 8 27 14.500q-4.500 2-9 0C13.500 8 16 1 22.5-4z", ball)
        + `<path class="slit" d="M25.500 1.500l-4 6"/>` + orb(22.5, -5.5, 2.4),
      n: () => `<g transform="translate(22.5 35.5) scale(1.12) translate(-23 -34.5)">${path(SHAPES.n.match(/ d="([^"]+)"/)[1])}`
        + `<circle class="eye" cx="20" cy="14" r="1.200"/><path class="mane" d="M28 13c3 4 3.500 10 2 17"/></g>`,
      q: () => stem(9, 4, 12) + disc(22.5, 10.5, 7.5, 2.3, 2)
        + path("M16.500 10.500L12.500-2l5.500 5 4.500-10 4.500 10 5.500-5-4 12.500q-6 2-12 0z")
        + orb(12.5, -3, 2.3) + orb(22.5, -8, 2.6) + orb(32.5, -3, 2.3),
      k: () => stem(9, 4.4, 12) + disc(22.5, 10, 8, 2.5, 2.2)
        + path("M16 9.500C13.500 3 17 0 22.5 0s9 3 6.500 9.500q-6.500 2-13 0z")
        + path("M20.800-12h3.400v3.600h4v3.200h-4V1h-3.4v-6.2h-4v-3.2h4z"),
    };
    return `<g class="turned">${foot}${PARTS[piece.toLowerCase()]()}</g>`;
  };
  const solid = (piece) => `<g class="flat" fill="url(#cb-${white(piece) ? "light" : "dark"})">${SHAPES[piece.toLowerCase()]}${BASE}</g>${turned(piece)}`;
  const svg = (markup, className) => {
    const node = document.createElementNS(SVG, "svg");
    node.setAttribute("viewBox", "0 0 45 45");
    node.setAttribute("class", className);
    node.setAttribute("aria-hidden", "true");
    node.innerHTML = markup;
    return node;
  };
  const white = (p) => p === p.toUpperCase();
  const art = (piece) => svg(solid(piece), `art ${white(piece) ? "white" : "black"}`);
  const DEFS = '<defs><linearGradient id="cb-light" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#dcc9a4"/></linearGradient><linearGradient id="cb-dark" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#5a6078"/><stop offset=".55" stop-color="#2a2e41"/><stop offset="1" stop-color="#12141f"/></linearGradient><linearGradient id="cb3-body-light" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#a98a5a"/><stop offset=".3" stop-color="#fffaee"/><stop offset=".62" stop-color="#e6cfa4"/><stop offset="1" stop-color="#876a40"/></linearGradient><linearGradient id="cb3-body-dark" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#1b1e2e"/><stop offset=".3" stop-color="#99a2c8"/><stop offset=".6" stop-color="#383d57"/><stop offset="1" stop-color="#04050a"/></linearGradient><linearGradient id="cb3-top-light" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fffefa"/><stop offset="1" stop-color="#d9bf90"/></linearGradient><linearGradient id="cb3-top-dark" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#8b93b4"/><stop offset="1" stop-color="#22263a"/></linearGradient><radialGradient id="cb3-ball-light" cx=".38" cy=".32" r=".72"><stop offset="0" stop-color="#fffdf6"/><stop offset=".55" stop-color="#e6cfa4"/><stop offset="1" stop-color="#8d7046"/></radialGradient><radialGradient id="cb3-ball-dark" cx=".38" cy=".32" r=".72"><stop offset="0" stop-color="#9aa2c4"/><stop offset=".5" stop-color="#31364d"/><stop offset="1" stop-color="#05060c"/></radialGradient></defs>';
  const el = (tag, className, text) => {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  };
  const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
  const name = (i) => "abcdefgh"[i % 8] + (8 - Math.floor(i / 8));

  function build(flip) {
    const wrap = el("div", "cb-wrap");
    const top = el("div", "cb-tray"), bottom = el("div", "cb-tray");
    const frame = el("div", "cb-frame");
    const board = el("div", "cb-board");
    const layer = el("div", "cb-pieces");
    const defs = svg(DEFS, "cb-defs");
    const squares = [];
    for (let k = 0; k < 64; k++) {
      const i = flip ? 63 - k : k;
      const cell = el("button", `sq ${(Math.floor(i / 8) + i) % 2 ? "dark" : "light"}`);
      cell.type = "button";
      if (k % 8 === 0) cell.append(el("span", "coord coord-row", name(i)[1]));
      if (k >= 56) cell.append(el("span", "coord coord-col", name(i)[0]));
      cell.addEventListener("click", () => cell.act?.());
      squares[i] = cell;
      board.append(cell);
    }
    board.append(layer);
    frame.append(board);
    const extra = el("div", "cb-extra");
    wrap.append(defs, top, frame, bottom, extra);
    return { wrap, top, bottom, layer, extra, squares, flip, pieces: new Map(), board: null };
  }

  const place = (view, node, i) => {
    const k = view.flip ? 63 - i : i;
    node.style.left = `${(k % 8) * 12.5}%`;
    node.style.top = `${Math.floor(k / 8) * 12.5}%`;
  };
  const create = (view, piece, i) => {
    const node = el("div", "cb-piece");
    node.dataset.piece = piece;
    node.append(art(piece));
    place(view, node, i);
    view.layer.append(node);
    view.pieces.set(i, node);
    return node;
  };
  const capture = (view, i, delay) => {
    const node = view.pieces.get(i);
    if (!node) return;
    view.pieces.delete(i);
    if (still()) return node.remove();
    node.classList.add("leaving");
    node.animate([{ scale: 1, opacity: 1, rotate: "0deg" }, { scale: 0.2, opacity: 0, rotate: "70deg" }],
      { duration: 260, delay, fill: "forwards", easing: "ease-in" }).finished.then(() => node.remove());
  };
  /* Slides a piece along; knights arc, and everything lifts a little on the way. */
  const travel = (view, from, to) => {
    const node = view.pieces.get(from);
    if (!node) return;
    view.pieces.delete(from);
    const start = { left: node.style.left, top: node.style.top };
    capture(view, to, 180);
    view.pieces.set(to, node);
    place(view, node, to);
    if (still()) return;
    const knight = node.dataset.piece.toLowerCase() === "n";
    const end = { left: node.style.left, top: node.style.top };
    const middle = {
      left: `${(parseFloat(start.left) + parseFloat(end.left)) / 2}%`,
      top: `${(parseFloat(start.top) + parseFloat(end.top)) / 2 - (knight ? 9 : 0)}%`,
    };
    node.classList.add("moving");
    node.animate([{ ...start, scale: 1 }, { ...middle, scale: knight ? 1.35 : 1.18 }, { ...end, scale: 1 }],
      { duration: knight ? 430 : 340, easing: "cubic-bezier(.35,.1,.25,1)" })
      .finished.then(() => node.classList.remove("moving"));
  };

  /* Brings the pieces from the previous position to the new one. */
  function sync(view, state) {
    const before = view.board;
    view.board = state.board;
    if (before === null) {
      for (let i = 0; i < 64; i++) {
        if (state.board[i] === ".") continue;
        const node = create(view, state.board[i], i);
        if (!still()) node.animate([{ opacity: 0, scale: 0.3, translate: "0 -30%" }, { opacity: 1, scale: 1, translate: "0 0" }],
          { duration: 380, delay: (i % 8) * 25 + (i < 32 ? 0 : 120), fill: "backwards", easing: "cubic-bezier(.2,.9,.3,1.3)" });
      }
      return;
    }
    if (before === state.board) return;
    const [from, to] = state.last || [];
    if (from !== undefined && before[from] !== "." && state.board[from] === ".") {
      const mover = before[from];
      /* En passant removes a pawn that is not on the landing square. */
      if (mover.toLowerCase() === "p" && from % 8 !== to % 8 && before[to] === ".") capture(view, Math.floor(from / 8) * 8 + (to % 8), 180);
      travel(view, from, to);
      if (mover.toLowerCase() === "k" && Math.abs(from - to) === 2) travel(view, to > from ? from + 3 : from - 4, to > from ? from + 1 : from - 1);
    }
    /* Anything still out of step (promotion, a new game) is swapped directly. */
    for (let i = 0; i < 64; i++) {
      const node = view.pieces.get(i);
      const want = state.board[i];
      if (node && node.dataset.piece === want) continue;
      if (node) { node.remove(); view.pieces.delete(i); }
      if (want !== ".") {
        const fresh = create(view, want, i);
        if (!still()) fresh.animate([{ scale: 0.2, rotate: "-200deg" }, { scale: 1.4 }, { scale: 1, rotate: "0deg" }], { duration: 620, delay: 250, fill: "backwards" });
      }
    }
  }

  function trays(view, state, names, status) {
    const count = {};
    for (const p of state.board) if (p !== ".") count[p] = (count[p] || 0) + 1;
    const lost = (isWhite) => Object.keys(START).flatMap((k) => {
      const p = isWhite ? k.toUpperCase() : k;
      return Array(Math.max(0, START[k] - (count[p] || 0))).fill(p);
    });
    const material = (isWhite) => [...state.board].reduce((t, p) => (p !== "." && white(p) === isWhite ? t + VALUE[p.toLowerCase()] : t), 0);
    const fill = (tray, seat) => {
      const isWhite = seat === 0;
      const ahead = material(isWhite) - material(!isWhite);
      tray.classList.toggle("active", state.winner === null && state.turn === seat);
      tray.replaceChildren(el("strong", "", names?.[seat] ?? (isWhite ? "White" : "Black")));
      const taken = el("span", "cb-taken");
      lost(!isWhite).forEach((p) => taken.append(art(p)));
      tray.append(taken);
      if (ahead > 0) tray.append(el("span", "small muted", `+${ahead}`));
      /* With a status to show, it takes the place of "To move". */
      if (state.winner === null && state.turn === seat && (state.check || !status)) tray.append(el("span", "badge", state.check ? "Check!" : "To move"));
      if (status && tray === view.top) {
        const turn = el("span", "cb-status", status);
        turn.setAttribute("aria-hidden", "true");
        tray.append(turn);
      }
    };
    fill(view.bottom, view.flip ? 1 : 0);
    fill(view.top, view.flip ? 0 : 1);
  }

  window.BQChessBoard = (root, { state, legal, seat, onMove, memory, names, status }) => {
    const flip = seat === 1;
    if (!memory.chess || memory.chess.flip !== flip) memory.chess = build(flip);
    const view = memory.chess;
    if (view.wrap.parentNode !== root) root.replaceChildren(view.wrap);
    sync(view, state);

    view.squares.forEach((cell, i) => {
      const piece = state.board[i];
      const targets = legal.filter((m) => m.from === memory.from && m.to === i);
      const mine = legal.some((m) => m.from === i);
      cell.act = mine || targets.length ? () => {
        if (targets.length) {
          memory.from = null;
          const move = { from: targets[0].from, to: i };
          return targets[0].promo ? memory.promote(move) : onMove(move);
        }
        memory.from = memory.from === i ? null : i;
        memory.redraw();
      } : null;
      cell.tabIndex = cell.act ? 0 : -1;
      cell.setAttribute("aria-label", `${name(i)} ${piece === "." ? "empty" : `${white(piece) ? "white" : "black"} ${NAMES[piece.toLowerCase()]}`}`);
      cell.classList.toggle("selected", memory.from === i);
      cell.classList.toggle("movable", mine && memory.from === null);
      cell.classList.toggle("target", targets.length > 0 && piece === ".");
      cell.classList.toggle("capture", targets.length > 0 && piece !== ".");
      cell.classList.toggle("last", !!state.last?.includes(i));
      cell.classList.toggle("check", !!state.check && piece === (state.turn ? "k" : "K"));
    });
    const mated = state.winner !== null && state.winner >= 0 && state.check;
    view.pieces.forEach((node, i) => {
      node.classList.toggle("lifted", memory.from === i);
      node.classList.toggle("fallen", mated && node.dataset.piece === (state.turn ? "k" : "K"));
    });
    trays(view, state, names, status);

    view.extra.replaceChildren();
    if (memory.pending) {
      const pick = el("div", "cb-promote");
      pick.append(el("strong", "", "Promote to"));
      for (const p of ["q", "r", "b", "n"]) {
        const button = el("button", "btn");
        button.type = "button";
        button.setAttribute("aria-label", NAMES[p]);
        button.append(art(state.turn === 0 ? p.toUpperCase() : p));
        button.addEventListener("click", () => { const move = { ...memory.pending, promo: p }; memory.pending = null; onMove(move); });
        pick.append(button);
      }
      view.extra.append(pick);
    } else if (state.last) {
      view.extra.append(el("p", "small muted center", `Last move: ${name(state.last[0])} → ${name(state.last[1])}`));
    }
  };
})();
