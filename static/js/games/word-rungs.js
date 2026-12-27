BQ.register("word-rungs", (root, game) => {
  let inputs, current;
  const build = (pub) => {
    const list = document.createElement("ol");
    list.className = "ladder";
    inputs = pub.clues.map((clue, i) => {
      const li = document.createElement("li");
      const label = document.createElement("label");
      label.textContent = clue;
      const input = Object.assign(document.createElement("input"), {
        className: "input rung", maxLength: 4, autocomplete: "off", spellcheck: false,
      });
      if (i === 0 || i === pub.clues.length - 1) input.readOnly = true;
      input.addEventListener("change", () => {
        const words = [...current.words];
        words[i] = input.value.trim().toUpperCase();
        game.set({ words });
      });
      input.addEventListener("input", () => {
        input.value = input.value.toUpperCase().replace(/[^A-Z]/g, "");
        if (input.value.length === 4) {
          input.dispatchEvent(new Event("change"));
          inputs[i + 1]?.focus();
        }
      });
      label.append(input);
      li.append(label);
      list.append(li);
      return input;
    });
    root.append(list);
  };
  return {
    initial: (pub) => ({
      words: pub.clues.map((_, i) => (i === 0 ? pub.first : i === pub.clues.length - 1 ? pub.last : "")),
    }),
    draw({ pub, state, conflicts, hinted, done }) {
      current = state;
      if (!inputs) build(pub);
      inputs.forEach((input, i) => {
        if (input.value !== state.words[i]) input.value = state.words[i];
        input.disabled = done;
        input.classList.toggle("is-bad", conflicts.includes(i));
        input.classList.toggle("is-hint", hinted.includes(i));
      });
    },
  };
});
