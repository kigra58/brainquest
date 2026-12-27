BQ.register("sumbreak", (root, game) => {
  let grid, pub, state, tiles, from = null, op = "+", finished = false;
  const symbols = { "+": "+", "-": "−", "*": "×", "/": "÷" };
  const goal = document.createElement("p");
  goal.className = "target";
  const ops = document.createElement("div");
  ops.className = "row center";
  const count = document.createElement("p");
  count.className = "small muted center";

  const apply = (o, a, b) => {
    const v = o === "+" ? a + b : o === "-" ? a - b : o === "*" ? a * b : b && a % b === 0 ? a / b : -1;
    return v > 0 && v <= 9999 ? v : null;
  };
  const reachable = (a, b) => {
    const w = pub.width;
    const [lo, hi] = [Math.min(a, b), Math.max(a, b)];
    const step = Math.floor(lo / w) === Math.floor(hi / w) ? 1 : lo % w === hi % w ? w : 0;
    if (!step || a === b || !tiles[a] || !tiles[b]) return false;
    for (let i = lo + step; i < hi; i += step) if (tiles[i]) return false;
    return true;
  };
  const click = (i) => {
    if (finished || !tiles[i]) return;
    if (from === null || from === i || !reachable(from, i)) {
      from = from === i ? null : i;
      return game.redraw();
    }
    if (apply(op, tiles[from], tiles[i]) === null) return game.status("Results must be positive whole numbers");
    const move = { from, to: i, op };
    from = null;
    game.set({ moves: [...state.moves, move] });
  };

  return {
    initial: () => ({ moves: [] }),
    draw(model) {
      pub = model.pub;
      state = model.state;
      finished = model.done;
      tiles = [...pub.tiles];
      for (const m of state.moves) {
        tiles[m.to] = apply(m.op, tiles[m.from], tiles[m.to]);
        tiles[m.from] = 0;
      }
      if (!grid) {
        root.append(goal);
        grid = BQ.grid(root, pub.width, pub.tiles.length, click);
        grid.el.classList.add("board-tiles");
        root.append(ops, count);
      }
      if (from !== null && !tiles[from]) from = null;
      goal.textContent = `Target: ${pub.target}`;
      count.textContent = `Moves: ${state.moves.length}`;
      grid.cells.forEach((cell, i) => {
        cell.className = "cell";
        cell.classList.toggle("is-empty", !tiles[i]);
        cell.classList.toggle("is-selected", i === from);
        cell.classList.toggle("is-reach", from !== null && reachable(from, i));
        cell.classList.toggle("is-hint", model.hinted.includes(i));
        cell.textContent = tiles[i] || "";
        cell.setAttribute("aria-label", `${BQ.where(i, pub.width)}, ${tiles[i] || "empty"}`);
      });
      ops.replaceChildren(...pub.ops.map((o) => {
        const b = Object.assign(document.createElement("button"), { type: "button", className: "btn", textContent: symbols[o] });
        b.classList.toggle("btn-primary", o === op);
        b.setAttribute("aria-pressed", String(o === op));
        b.addEventListener("click", () => { op = o; game.redraw(); });
        return b;
      }));
    },
  };
});
