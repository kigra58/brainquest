BQ.register("trailline", (root, game) => {
  let grid, pub, committed = [], working = [], dragging = false, finished = false;

  const adjacent = (a, b) => {
    const n = pub.size;
    return Math.abs(Math.floor(a / n) - Math.floor(b / n)) + Math.abs((a % n) - (b % n)) === 1;
  };
  /* Extend the trail to a neighbour, or cut it back to a square already on it. */
  const visit = (i) => {
    const at = working.indexOf(i);
    if (at >= 0) working = working.slice(0, at + 1);
    else if (!working.length) { if (pub.numbers[i] === 1) working = [i]; }
    else if (adjacent(working[working.length - 1], i)) {
      const reached = Math.max(0, ...working.map((c) => pub.numbers[c]));
      if (!pub.numbers[i] || pub.numbers[i] === reached + 1) working = [...working, i];
    }
    paint([], []);
  };
  const commit = () => {
    dragging = false;
    if (working.join() !== committed.join()) game.set({ path: working });
  };

  const paint = (conflicts, hinted) => {
    const n = pub.size;
    grid.cells.forEach((cell, i) => {
      const at = working.indexOf(i);
      cell.className = "cell";
      cell.classList.toggle("on-path", at >= 0);
      cell.classList.toggle("path-end", at >= 0 && at === working.length - 1);
      cell.classList.toggle("is-bad", conflicts.includes(i));
      cell.classList.toggle("is-hint", hinted.includes(i));
      for (const other of [working[at - 1], working[at + 1]]) {
        if (at < 0 || other === undefined) continue;
        const side = other === i - n ? "up" : other === i + n ? "down" : other === i - 1 ? "left" : "right";
        cell.classList.add(`to-${side}`);
      }
      cell.replaceChildren();
      if (pub.numbers[i]) {
        cell.append(Object.assign(document.createElement("span"), { className: "pin", textContent: pub.numbers[i] }));
      }
      cell.setAttribute("aria-label",
        `${BQ.where(i, n)}${pub.numbers[i] ? `, number ${pub.numbers[i]}` : ""}${at >= 0 ? `, step ${at + 1}` : ""}`);
    });
  };

  const build = () => {
    grid = BQ.grid(root, pub.size, pub.size * pub.size, (i, e) => {
      if (e.detail === 0 && !finished) { visit(i); commit(); }
    });
    grid.el.classList.add("board-trail");
    grid.el.dataset.ownKeys = "1";
    grid.el.addEventListener("pointerdown", (e) => {
      const cell = e.target.closest(".cell");
      if (!cell || finished) return;
      e.preventDefault();
      dragging = true;
      grid.el.setPointerCapture(e.pointerId);
      visit(Number(cell.dataset.index));
    });
    grid.el.addEventListener("pointermove", (e) => {
      if (!dragging) return;
      const cell = document.elementFromPoint(e.clientX, e.clientY)?.closest(".cell");
      const i = cell && Number(cell.dataset.index);
      if (cell && i !== working[working.length - 1]) visit(i);
    });
    grid.el.addEventListener("pointerup", () => dragging && commit());
    grid.el.addEventListener("pointercancel", () => dragging && commit());
    grid.el.addEventListener("keydown", (e) => {
      const n = pub.size;
      const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -n, ArrowDown: n }[e.key];
      if (!step || finished) return;
      e.preventDefault();
      const tail = working.length ? working[working.length - 1] : pub.numbers.indexOf(1);
      if (!working.length) working = [tail];
      const next = tail + step;
      if (next >= 0 && next < n * n && adjacent(tail, next)) visit(working[working.length - 2] === next ? next : next);
      commit();
    });
  };

  return {
    initial: () => ({ path: [] }),
    apply: (_, hint) => ({ path: hint.path }),
    draw(model) {
      pub = model.pub;
      finished = model.done;
      committed = model.state.path;
      working = [...committed];
      if (!grid) build();
      paint(model.conflicts, model.hinted);
    },
  };
});
