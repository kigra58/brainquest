BQ.register("letter-trail", (root, game) => {
  let grid, pub, path = [], dragging = false, moved = false, finished = false;
  const word = document.createElement("p");
  word.className = "current-word";
  const controls = document.createElement("div");
  controls.className = "row center";
  const found = document.createElement("div");
  found.className = "row wrap center";

  const touching = (a, b) => {
    const n = pub.size;
    return a !== b && Math.abs(Math.floor(a / n) - Math.floor(b / n)) <= 1 && Math.abs((a % n) - (b % n)) <= 1;
  };
  const paint = (hinted = []) => {
    grid.cells.forEach((cell, i) => {
      cell.classList.toggle("on-path", path.includes(i));
      cell.classList.toggle("is-hint", hinted.includes(i));
    });
    word.textContent = path.map((i) => pub.letters[i]).join("") || "\u00a0";
  };
  const submit = () => {
    if (path.length) game.act({ path: [...path] });
    path = [];
    paint();
  };
  const add = (i) => {
    if (finished) return;
    if (path[path.length - 2] === i) path.pop();
    else if (!path.includes(i) && (!path.length || touching(path[path.length - 1], i))) path.push(i);
    paint();
  };
  const press = (i) => {
    if (path.length && path[path.length - 1] === i) submit();
    else {
      if (path.length && !touching(path[path.length - 1], i)) path = [];
      add(i);
    }
  };
  const clear = () => { path = []; paint(); };
  for (const [label, action] of [["Submit word", submit], ["Clear", clear]]) {
    const b = Object.assign(document.createElement("button"), { type: "button", className: "btn", textContent: label });
    b.addEventListener("click", action);
    controls.append(b);
  }
  root.addEventListener("keydown", (e) => {
    if (e.key === "Escape") clear();
    if (e.key === "Enter" && e.shiftKey) { e.preventDefault(); submit(); }
  });

  const build = () => {
    grid = BQ.grid(root, pub.size, pub.size * pub.size, (i, e) => {
      if (e.detail === 0 && !finished) press(i);
    });
    grid.el.classList.add("board-letters");
    grid.cells.forEach((cell, i) => {
      cell.textContent = pub.letters[i];
      cell.setAttribute("aria-label", `${BQ.where(i, pub.size)}, ${pub.letters[i]}`);
    });
    grid.el.addEventListener("pointerdown", (e) => {
      const cell = e.target.closest(".cell");
      if (!cell || finished) return;
      e.preventDefault();
      grid.el.setPointerCapture(e.pointerId);
      dragging = true;
      moved = false;
      press(Number(cell.dataset.index));
    });
    grid.el.addEventListener("pointermove", (e) => {
      if (!dragging) return;
      const cell = document.elementFromPoint(e.clientX, e.clientY)?.closest(".cell");
      if (!cell) return;
      const i = Number(cell.dataset.index);
      /* Only react near the centre so diagonal drags do not clip neighbours. */
      const box = cell.getBoundingClientRect();
      const near = Math.hypot(e.clientX - box.x - box.width / 2, e.clientY - box.y - box.height / 2) < box.width * 0.4;
      if (near && i !== path[path.length - 1]) { moved = true; add(i); }
    });
    grid.el.addEventListener("pointerup", () => {
      if (dragging && moved) submit();
      dragging = false;
    });
    grid.el.addEventListener("pointercancel", () => { dragging = false; });
    root.append(word, controls, found);
  };

  return {
    actions: true,
    initial: () => ({}),
    draw(model) {
      pub = model.pub;
      finished = model.done;
      if (!grid) build();
      paint(model.hinted);
      const summary = Object.assign(document.createElement("strong"), { textContent: `${pub.found.length} / ${pub.goal} words` });
      found.replaceChildren(summary, ...pub.found.map((w) =>
        Object.assign(document.createElement("span"), { className: "badge", textContent: w })));
    },
  };
});
