BQ.register("sol-luna", (root, game) => {
  let grid, current;
  const names = ["empty", "sun", "moon"];
  return {
    initial: (pub) => ({ cells: [...pub.givens] }),
    apply(state, hint) {
      const cells = [...state.cells];
      cells[hint.index] = hint.value;
      return { cells };
    },
    draw({ pub, state, conflicts, hinted }) {
      current = state;
      grid ||= BQ.grid(root, pub.size, pub.size * pub.size, (i) => {
        if (pub.givens[i]) return;
        const cells = [...current.cells];
        cells[i] = (cells[i] + 1) % 3;
        game.set({ cells });
      });
      grid.cells.forEach((cell, i) => {
        const value = state.cells[i];
        cell.className = "cell";
        cell.classList.toggle("is-given", pub.givens[i] > 0);
        cell.classList.toggle("is-bad", conflicts.includes(i));
        cell.classList.toggle("is-hint", hinted.includes(i));
        const symbol = document.createElement("span");
        symbol.className = `symbol-${value}`;
        symbol.textContent = ["", "☀", "☾"][value];
        cell.replaceChildren(symbol);
        let label = `${BQ.where(i, pub.size)}, ${names[value]}`;
        for (const link of pub.links.filter((l) => l.a === i)) {
          const mark = document.createElement("span");
          const side = link.b === i + 1 ? "right" : "below";
          mark.className = `link link-${side}`;
          mark.textContent = link.same ? "=" : "×";
          cell.append(mark);
          label += `, ${link.same ? "matches" : "differs from"} the square ${side}`;
        }
        cell.setAttribute("aria-label", label);
      });
    },
  };
});
