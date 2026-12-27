BQ.register("quiltwork", (root, game) => {
  let grid, pub, state, turned, selected = 0, finished = false;
  const tray = document.createElement("div");
  tray.className = "tray";
  const tools = document.createElement("div");
  tools.className = "row center";

  const normalise = (shape) => {
    const r = Math.min(...shape.map((p) => p[0]));
    const c = Math.min(...shape.map((p) => p[1]));
    return shape.map((p) => [p[0] - r, p[1] - c]).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  };
  const transform = (fn) => {
    turned[selected] = normalise(turned[selected].map(fn));
    game.redraw();
  };
  const rotate = () => transform(([r, c]) => [c, -r]);
  const flip = () => transform(([r, c]) => [r, -c]);
  for (const [label, action] of [["Rotate (R)", rotate], ["Flip (F)", flip]]) {
    const b = Object.assign(document.createElement("button"), { type: "button", className: "btn", textContent: label });
    b.addEventListener("click", action);
    tools.append(b);
  }
  root.addEventListener("keydown", (e) => {
    if (e.key.toLowerCase() === "r") rotate();
    if (e.key.toLowerCase() === "f") flip();
  });

  const place = (i) => {
    if (finished) return;
    const existing = state.placements.find((p) => p.cells.includes(i));
    if (existing) {
      selected = existing.piece;
      game.set({ placements: state.placements.filter((p) => p !== existing) });
      return;
    }
    if (state.placements.some((p) => p.piece === selected)) return;
    const w = pub.width;
    const [ar, ac] = turned[selected][0];
    const cells = turned[selected].map(([r, c]) => [Math.floor(i / w) + r - ar, (i % w) + c - ac]);
    const fits = cells.every(([r, c]) => r >= 0 && c >= 0 && r < w && c < w
      && !state.placements.some((p) => p.cells.includes(r * w + c)));
    if (!fits) return game.status("That patch does not fit there");
    const indexes = cells.map(([r, c]) => r * w + c);
    const numbers = indexes.filter((x) => pub.clues[x]);
    if (numbers.length !== 1 || pub.clues[numbers[0]] !== indexes.length) {
      return game.status(`A patch of ${indexes.length} must cover exactly one ${indexes.length}`);
    }
    const piece = selected;
    const used = new Set([...state.placements.map((p) => p.piece), piece]);
    selected = pub.pieces.findIndex((_, k) => !used.has(k));
    if (selected < 0) selected = piece;
    game.set({ placements: [...state.placements, { piece, cells: indexes }] });
  };

  const preview = (shape, index) => {
    const rows = Math.max(...shape.map((p) => p[0])) + 1;
    const cols = Math.max(...shape.map((p) => p[1])) + 1;
    const el = document.createElement("span");
    el.className = "shape";
    el.style.setProperty("--cols", cols);
    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        const on = shape.some((p) => p[0] === r && p[1] === c);
        const square = document.createElement("i");
        if (on) square.className = `region-${index % 10}`;
        if (on && r === shape[0][0] && c === shape[0][1]) square.textContent = "•";
        el.append(square);
      }
    }
    return el;
  };

  return {
    initial: () => ({ placements: [] }),
    apply(current, hint) {
      const placements = current.placements.filter((p) =>
        p.piece !== hint.piece && !p.cells.some((c) => hint.cells.includes(c)));
      return { placements: [...placements, hint] };
    },
    draw(model) {
      pub = model.pub;
      state = model.state;
      finished = model.done;
      turned ||= pub.pieces.map((s) => normalise(s));
      if (!grid) {
        grid = BQ.grid(root, pub.width, pub.width * pub.width, place);
        root.append(tools, tray);
      }
      grid.cells.forEach((cell, i) => {
        const owner = state.placements.find((p) => p.cells.includes(i));
        cell.className = `cell${owner ? ` region-${owner.piece % 10}` : ""}`;
        cell.classList.toggle("is-hint", model.hinted.includes(i));
        cell.textContent = pub.clues[i] || "";
        cell.setAttribute("aria-label",
          `${BQ.where(i, pub.width)}${pub.clues[i] ? `, number ${pub.clues[i]}` : ""}, ${owner ? `patch ${owner.piece + 1}` : "empty"}`);
      });
      tray.replaceChildren(...turned.map((shape, k) => {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "piece";
        b.disabled = state.placements.some((p) => p.piece === k);
        b.classList.toggle("is-selected", k === selected);
        b.setAttribute("aria-label", `Patch ${k + 1}, ${shape.length} squares`);
        b.append(preview(shape, k));
        b.addEventListener("click", () => { selected = k; game.redraw(); });
        return b;
      }));
    },
  };
});
