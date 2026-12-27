BQ.register("common-thread", (root, game) => {
  root.innerHTML = `
    <ol class="clues"></ol>
    <form class="row wrap center">
      <input class="input grow" name="guess" maxlength="80" autocomplete="off" aria-label="Your guess" placeholder="What links them?">
      <button class="btn btn-primary">Guess</button>
      <button class="btn" type="button" data-reveal>Reveal clue</button>
    </form>`;
  const form = root.querySelector("form");
  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const guess = form.guess.value.trim();
    if (guess) game.act({ guess });
    form.guess.value = "";
  });
  root.querySelector("[data-reveal]").addEventListener("click", () => game.act({ reveal: true }));
  return {
    actions: true,
    initial: () => ({}),
    draw({ pub, done }) {
      root.querySelector(".clues").replaceChildren(...Array.from({ length: pub.total }, (_, i) => {
        const li = document.createElement("li");
        li.textContent = pub.clues[i] ?? "Hidden clue";
        li.className = pub.clues[i] ? "clue" : "clue is-hidden-clue";
        return li;
      }));
      if (done && pub.answer) game.status(`Answer: ${pub.answer}`);
      form.querySelectorAll("input, button").forEach((el) => { el.disabled = done; });
      root.querySelector("[data-reveal]").disabled = done || pub.clues.length >= pub.total;
    },
  };
});
