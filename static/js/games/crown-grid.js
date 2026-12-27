BQ.register("crown-grid", (root, game) => {
  let grid, current;
  const names = ["empty", "crossed out", "crown"];
  return {
    initial: (pub) => ({ cells: Array(pub.size * pub.size).fill(0) }),
    apply(state, hint) {
      const cells = [...state.cells];
      cells[hint.index] = hint.value;
      return { cells };
    },
    draw({ pub, state, conflicts, hinted }) {
      current = state;
      grid ||= BQ.grid(root, pub.size, pub.size * pub.size, (i) => {
        const cells = [...current.cells];
        cells[i] = (cells[i] + 1) % 3;
        game.set({ cells });
      });
      grid.el.classList.add("board-regions");
      grid.cells.forEach((cell, i) => {
        const value = state.cells[i];
        cell.className = `cell region-${pub.regions[i]}`;
        const n = pub.size;
        cell.classList.toggle("edge-right", i % n < n - 1 && pub.regions[i + 1] !== pub.regions[i]);
        cell.classList.toggle("edge-bottom", i + n < n * n && pub.regions[i + n] !== pub.regions[i]);
        cell.classList.toggle("is-bad", conflicts.includes(i));
        cell.classList.toggle("is-hint", hinted.includes(i));
        cell.textContent = ["", "×", "♛"][value];
        cell.setAttribute("aria-label",
          `${BQ.where(i, pub.size)}, field ${pub.regions[i] + 1}, ${names[value]}`);
      });
    },
  };
});
