BQ.register("sixfold", (root, game) => {
  let grid, current, pub;
  let selected = 0;
  let noteMode = false;
  const copy = () => ({ cells: [...current.cells], notes: current.notes.map((n) => [...n]) });
  const withNotes = (state) => ({ cells: state.cells, notes: state.notes || Array.from({ length: 36 }, () => []) });

  const enter = (digit) => {
    if (pub.givens[selected]) return;
    const next = copy();
    if (digit === 0) {
      next.cells[selected] = 0;
      next.notes[selected] = [];
    } else if (noteMode) {
      next.cells[selected] = 0;
      const notes = next.notes[selected];
      next.notes[selected] = notes.includes(digit) ? notes.filter((n) => n !== digit) : [...notes, digit].sort();
    } else {
      next.cells[selected] = digit;
      next.notes[selected] = [];
    }
    game.set(next);
  };

  const pad = document.createElement("div");
  pad.className = "keypad";
  const key = (label, onClick) => {
    const b = Object.assign(document.createElement("button"), { type: "button", className: "btn", textContent: label });
    b.addEventListener("click", onClick);
    pad.append(b);
    return b;
  };
  [1, 2, 3, 4, 5, 6].forEach((d) => key(String(d), () => enter(d)));
  key("Erase", () => enter(0));
  const notes = key("Notes: off", () => {
    noteMode = !noteMode;
    notes.textContent = `Notes: ${noteMode ? "on" : "off"}`;
    notes.setAttribute("aria-pressed", String(noteMode));
  });

  root.addEventListener("keydown", (e) => {
    if (/^[1-6]$/.test(e.key)) enter(Number(e.key));
    else if (["Backspace", "Delete", "0"].includes(e.key)) enter(0);
    else if (e.key.toLowerCase() === "n") notes.click();
  });
  root.addEventListener("focusin", (e) => {
    if (e.target.dataset.index === undefined) return;
    selected = Number(e.target.dataset.index);
    game.redraw();
  });

  return {
    initial: (p) => withNotes({ cells: [...p.givens] }),
    apply(state, hint) {
      const next = withNotes(state);
      const cells = [...next.cells];
      cells[hint.index] = hint.value;
      return { cells, notes: next.notes.map((n, i) => (i === hint.index ? [] : n)) };
    },
    draw(model) {
      pub = model.pub;
      current = withNotes(model.state);
      if (!grid) {
        grid = BQ.grid(root, 6, 36, (i, e) => { selected = i; e.currentTarget.focus(); game.redraw(); });
        grid.el.classList.add("board-sudoku");
        root.append(pad);
      }
      grid.cells.forEach((cell, i) => {
        const value = current.cells[i];
        cell.className = "cell";
        cell.classList.toggle("is-given", pub.givens[i] > 0);
        cell.classList.toggle("is-selected", i === selected);
        cell.classList.toggle("is-bad", model.conflicts.includes(i));
        cell.classList.toggle("is-hint", model.hinted.includes(i));
        cell.replaceChildren();
        if (value) cell.textContent = value;
        else if (current.notes[i].length) {
          cell.append(Object.assign(document.createElement("span"), { className: "notes", textContent: current.notes[i].join(" ") }));
        }
        cell.setAttribute("aria-label", `${BQ.where(i, 6)}, ${value || "empty"}`);
      });
    },
  };
});
