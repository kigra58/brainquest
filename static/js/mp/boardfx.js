/* Effects layered on a drawn board, worked out by comparing it with the previous position. */
(() => {
  const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
  const spring = "cubic-bezier(.2,.9,.3,1.3)";
  const animate = (node, frames, options) => !still() && node?.animate(frames, { fill: "backwards", ...options });
  const all = (root, selector) => [...root.querySelectorAll(selector)];

  /* Cells of the first line of `need` equal marks, used to highlight a win. */
  const winningLine = (cells, width, need) => {
    const height = cells.length / width;
    for (let i = 0; i < cells.length; i++) {
      if (!cells[i]) continue;
      for (const [dr, dc] of [[0, 1], [1, 0], [1, 1], [1, -1]]) {
        const line = [i];
        for (let k = 1; k < need; k++) {
          const r = Math.floor(i / width) + dr * k, c = (i % width) + dc * k;
          if (r >= height || c < 0 || c >= width || cells[r * width + c] !== cells[i]) break;
          line.push(r * width + c);
        }
        if (line.length === need) return line;
      }
    }
    return [];
  };
  const won = (state) => state.winner !== null && state.winner >= 0;
  const markWin = (nodes, state, width, need) => {
    if (won(state)) winningLine(state.cells, width, need).forEach((i) => nodes[i].classList.add("win"));
  };
  const added = (before, after) => after.flatMap((v, i) => (v && before && !before[i] ? [i] : []));

  const centre = (node) => ({ x: node.offsetLeft + node.offsetWidth / 2, y: node.offsetTop + node.offsetHeight / 2, w: node.offsetWidth });

  /* A burst of coloured pieces from a point inside `host`. */
  const burst = (host, x, y, count, spread) => {
    if (still()) return;
    const colours = ["#22d3ee", "#ff9f43", "#a78bfa", "#f472b6", "#facc15", "#4ade80"];
    for (let i = 0; i < count; i++) {
      const bit = document.createElement("i");
      bit.className = "fx-bit";
      bit.style.left = `${x}px`;
      bit.style.top = `${y}px`;
      bit.style.background = colours[i % colours.length];
      host.append(bit);
      const angle = Math.random() * Math.PI * 2, far = spread * (0.35 + Math.random() * 0.65);
      bit.animate([
        { transform: "translate(0,0) rotate(0)", opacity: 1 },
        { transform: `translate(${Math.cos(angle) * far}px, ${Math.sin(angle) * far - 40}px) rotate(${far * 3}deg)`, opacity: 1, offset: 0.6 },
        { transform: `translate(${Math.cos(angle) * far}px, ${Math.sin(angle) * far + 60}px) rotate(${far * 5}deg)`, opacity: 0 },
      ], { duration: 900 + Math.random() * 500, easing: "cubic-bezier(.2,.6,.4,1)" }).finished.then(() => bit.remove());
    }
  };

  const games = {
    four(root, before, state) {
      const holes = all(root, ".hole");
      markWin(holes, state, 7, 4);
      for (const i of added(before?.cells, state.cells)) {
        const rows = Math.floor(i / 7) + 1;
        /* The disc falls from above the frame and bounces once. */
        const disc = document.createElement("span");
        disc.className = `falling p${state.cells[i]}`;
        holes[i].append(disc);
        if (still()) { disc.remove(); continue; }
        const colour = holes[i].className;
        holes[i].classList.add("waiting");
        disc.animate([
          { transform: `translateY(${-rows * 112}%)`, easing: "cubic-bezier(.5,0,.9,.5)" },
          { transform: "translateY(0)", offset: 0.72, easing: "ease-out" },
          { transform: "translateY(-14%)", offset: 0.86, easing: "ease-in" },
          { transform: "translateY(0)" },
        ], { duration: 260 + rows * 70 }).finished.then(() => { holes[i].className = colour.replace(" waiting", ""); disc.remove(); });
      }
    },

    tictactoe(root, before, state) {
      const marks = all(root, ".mark");
      const fresh = new Set(added(before?.cells, state.cells));
      marks.forEach((mark, i) => {
        if (!state.cells[i]) return;
        mark.innerHTML = state.cells[i] === 1
          ? '<svg viewBox="0 0 100 100" aria-hidden="true"><path d="M24 24L76 76"/><path d="M76 24L24 76"/></svg>'
          : '<svg viewBox="0 0 100 100" aria-hidden="true"><path d="M50 22a28 28 0 1 1-.1 0"/></svg>';
        if (fresh.has(i)) {
          mark.querySelectorAll("path").forEach((path, k) => {
            const length = path.getTotalLength();
            path.style.strokeDasharray = length;
            animate(path, [{ strokeDashoffset: length }, { strokeDashoffset: 0 }], { duration: 320, delay: k * 220, easing: "ease-out" });
          });
          animate(mark, [{ scale: 0.9 }, { scale: 1.06 }, { scale: 1 }], { duration: 300 });
        }
      });
      markWin(marks, state, 3, 3);
    },

    gomoku(root, before, state) {
      const points = all(root, ".point");
      for (const i of added(before?.cells, state.cells)) {
        const stone = points[i].querySelector(".disc");
        animate(stone, [{ scale: 2.4, opacity: 0, translate: "0 -60%" }, { scale: 0.9, opacity: 1, translate: "0 0", offset: 0.75 }, { scale: 1, opacity: 1 }], { duration: 340, easing: "ease-in" });
        const ring = document.createElement("span");
        ring.className = "fx-ring";
        points[i].append(ring);
        animate(ring, [{ scale: 0.6, opacity: 0.9 }, { scale: 2.6, opacity: 0 }], { duration: 500, delay: 220, fill: "both" })?.finished.then(() => ring.remove());
        if (still()) ring.remove();
      }
      markWin(points, state, 15, 5);
    },

    reversi(root, before, state) {
      const squares = all(root, ".felt");
      if (!before) {
        squares.forEach((s, i) => animate(s.querySelector(".disc"), [{ scale: 0 }, { scale: 1 }], { duration: 360, delay: (i % 8) * 40, easing: spring }));
        return;
      }
      const placed = state.last;
      for (const i of added(before.cells, state.cells)) {
        animate(squares[i].querySelector(".disc"), [{ scale: 2, opacity: 0 }, { scale: 1, opacity: 1 }], { duration: 260, easing: "ease-in" });
      }
      state.cells.forEach((disc, i) => {
        if (!before.cells[i] || before.cells[i] === disc) return;
        /* Each captured disc turns over, rippling outwards from the one just placed. */
        const distance = Math.max(Math.abs((i % 8) - (placed % 8)), Math.abs(Math.floor(i / 8) - Math.floor(placed / 8)));
        const node = squares[i].querySelector(".disc");
        const old = before.cells[i] === 1 ? "radial-gradient(circle at 35% 30%, #666c80, #0a0c14 70%)" : "radial-gradient(circle at 35% 30%, #fff, #c9cedd 85%)";
        animate(node, [
          { transform: "scaleX(1) translateY(0)", background: old },
          { transform: "scaleX(.05) translateY(-18%)", background: old, offset: 0.5 },
          { transform: "scaleX(.05) translateY(-18%)", offset: 0.501 },
          { transform: "scaleX(1) translateY(0)" },
        ], { duration: 420, delay: 180 + distance * 90 });
      });
    },

    checkers(root, before, state) {
      const at = (i) => root.querySelector(`.sq[data-i="${i}"]`);
      if (!before) {
        all(root, ".man").forEach((man, i) => animate(man, [{ scale: 0, opacity: 0 }, { scale: 1, opacity: 1 }], { duration: 320, delay: i * 18, easing: spring }));
        return;
      }
      if (before.board === state.board || !state.last) return;
      const [from, to] = state.last;
      const man = at(to)?.querySelector(".man");
      if (!man || before.board[to] !== ".") return;
      const a = centre(at(from)), b = centre(at(to));
      const jump = Math.abs(Math.floor(from / 8) - Math.floor(to / 8)) === 2;
      animate(man, [
        { translate: `${a.x - b.x}px ${a.y - b.y}px`, scale: 1 },
        { translate: `${(a.x - b.x) / 2}px ${(a.y - b.y) / 2 - (jump ? b.w * 0.7 : 0)}px`, scale: jump ? 1.4 : 1.15 },
        { translate: "0px 0px", scale: 1 },
      ], { duration: jump ? 480 : 300, easing: "ease-in-out" });
      man.parentNode.classList.add("travelling");
      if (jump) {
        const middle = (from + to) / 2;
        const taken = before.board[middle];
        const ghost = document.createElement("span");
        ghost.className = `man ghost ${taken.toLowerCase() === "r" ? "red" : "black"}`;
        at(middle).append(ghost);
        if (still()) ghost.remove();
        else ghost.animate([{ scale: 1, opacity: 1, rotate: "0deg" }, { scale: 0.2, opacity: 0, rotate: "90deg" }], { duration: 320, delay: 240, fill: "both" }).finished.then(() => ghost.remove());
      }
      if (state.board[to] !== before.board[from]) animate(man, [{ rotate: "-360deg", scale: 1.6 }, { rotate: "0deg", scale: 1 }], { duration: 600, delay: 300 });
    },

    dots(root, before, state) {
      if (!before) {
        all(root, ".dot-point").forEach((dot, i) => animate(dot, [{ scale: 0 }, { scale: 1 }], { duration: 300, delay: i * 14, easing: spring }));
        return;
      }
      state.edges.forEach((owner, e) => {
        if (!owner || before.edges[e]) return;
        const line = root.querySelector(`[data-edge="${e}"]`);
        const across = e < 30;
        line.style.transformOrigin = across ? "left center" : "center top";
        animate(line, [{ transform: across ? "scaleX(0)" : "scaleY(0)" }, { transform: "none" }], { duration: 300, easing: "ease-out" });
      });
      const boxes = all(root, ".box");
      state.boxes.forEach((owner, b) => {
        if (!owner || before.boxes[b]) return;
        animate(boxes[b], [{ scale: 0, rotate: "-90deg" }, { scale: 1.15, rotate: "0deg" }, { scale: 1 }], { duration: 480, delay: 220, easing: spring });
      });
    },

    ludo(root, before, state) {
      if (!before) return;
      const board = root.querySelector(".ludo");
      state.tokens.forEach((tokens, seat) => tokens.forEach((progress, index) => {
        const old = before.tokens[seat]?.[index];
        /* Celebrate a token reaching home. A captured token goes back without one. */
        const goal = state.tokens.length > 4 ? 82 : 56;
        if (progress !== goal || old === goal) return;
        const token = board.querySelector(`[data-id="${state.colors[seat]}-${index}"]`);
        setTimeout(() => {
          const x = token.offsetLeft, y = token.offsetTop;
          burst(board, x, y, 26, 90);
        }, 700);
      }));
    },
  };

  /* Confetti over the whole screen and the winner's name, until pressed or a few seconds pass.
     It sits outside the board, so a redraw cannot wipe it. */
  let party = null;
  const endParty = () => { party?.stopFireworks?.(); party?.remove(); party = null; };
  const celebrate = (name, won) => {
    endParty();
    const layer = party = Object.assign(document.createElement("div"), { className: "win-layer" });
    document.body.append(layer);
    const note = document.createElement("button");
    note.type = "button";
    note.className = "win-banner";
    note.title = "Close";
    note.setAttribute("aria-live", "assertive");
    const cup = Object.assign(document.createElement("span"), { textContent: "🏆" });
    cup.setAttribute("aria-hidden", "true");
    note.append(cup, Object.assign(document.createElement("strong"), { textContent: name === "You" ? "You win!" : `${name} wins!` }));
    note.addEventListener("click", endParty);
    layer.append(note);
    /* No firecrackers for the side that lost. */
    if (won) layer.stopFireworks = window.BQFireworks?.();
    animate(note, [{ scale: 0, rotate: "-8deg" }, { scale: 1.08, rotate: "2deg" }, { scale: 1, rotate: "0deg" }], { duration: 600, easing: spring });
    setTimeout(() => party === layer && endParty(), 8000);
    window.BQ?.onLeave?.(endParty);
  };

  window.BQBoardFx = (root, game, before, state, names, viewer) => {
    games[game]?.(root, before, state);
    if (!won(state)) endParty(); // a new game has started
    /* A win is celebrated once, when it happens. */
    if (before && before.winner === null && won(state)) {
      setTimeout(() => {
        const mine = state.winner === viewer;
        if (root.isConnected) celebrate(mine ? "You" : names?.[state.winner] ?? "Player " + (state.winner + 1), mine || viewer === undefined);
      }, 500);
    }
  };
})();
