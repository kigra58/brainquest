/* Decorative motion. Content never depends on it, and reduced-motion users get none. */
(() => {
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  const spring = "cubic-bezier(.2, .8, .2, 1)";
  const enter = (el, delay) => el.animate(
    [{ opacity: 0, transform: "translateY(18px) scale(.98)" }, { opacity: 1, transform: "none" }],
    { duration: 520, delay, easing: spring, fill: "backwards" });

  /* Buttons ripple from the point that was pressed. */
  document.addEventListener("pointerdown", (e) => {
    const button = e.target.closest(".btn:not(:disabled)");
    if (!button) return;
    const box = button.getBoundingClientRect();
    const dot = document.createElement("span");
    dot.className = "ripple";
    dot.style.left = `${e.clientX - box.left}px`;
    dot.style.top = `${e.clientY - box.top}px`;
    button.append(dot);
    setTimeout(() => dot.remove(), 600);
  });

  /* The rest is per page, so navigation calls it for each new one. */
  window.BQMotion = () => {
    /* Page blocks arrive one after another as they scroll into view. */
    let queued = 0;
    const seen = new IntersectionObserver((entries) => {
      entries.filter((e) => e.isIntersecting).forEach((e) => {
        seen.unobserve(e.target);
        enter(e.target, queued++ * 60);
      });
      setTimeout(() => { queued = 0; }, 0);
    }, { threshold: 0.08 });
    document.querySelectorAll(".page > h1, .page > h2, .page .card:not(.game .card), .tier, .settings > header, .auth form")
      .forEach((el) => seen.observe(el));

    /* Whole numbers count up from zero. */
    document.querySelectorAll(".num").forEach((el) => {
      const end = Number(el.textContent);
      if (!Number.isInteger(end) || end <= 0) return;
      const start = performance.now();
      const tick = (now) => {
        const t = Math.min(1, (now - start) / 900);
        el.textContent = Math.round(end * (1 - (1 - t) ** 3));
        if (t < 1) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    });

    /* A soft light follows the pointer across game cards. */
    document.querySelectorAll(".game-card, .hero").forEach((card) => {
      card.addEventListener("pointermove", (e) => {
        const box = card.getBoundingClientRect();
        card.style.setProperty("--x", `${e.clientX - box.left}px`);
        card.style.setProperty("--y", `${e.clientY - box.top}px`);
      });
    });

    /* Boards deal their squares in, then each changed square pops. */
    const board = document.querySelector("[data-board]");
    if (board) {
      const last = new WeakMap();
      new MutationObserver(() => {
        let fresh = 0;
        board.querySelectorAll(".cell").forEach((cell) => {
          const now = cell.textContent + (cell.classList.contains("on-path") ? "*" : "");
          if (!last.has(cell)) {
            cell.animate([{ opacity: 0, transform: "scale(.5)" }, { opacity: 1, transform: "none" }],
              { duration: 380, delay: fresh++ * 14, easing: spring, fill: "backwards" });
          } else if (last.get(cell) !== now) {
            cell.animate([{ transform: "scale(.8)" }, { transform: "scale(1.09)" }, { transform: "none" }],
              { duration: 280, easing: spring });
          }
          last.set(cell, now);
        });
      }).observe(board, { childList: true, subtree: true, characterData: true });

      const status = document.querySelector("[data-status]");
      new MutationObserver(() => status.animate(
        [{ opacity: 0, transform: "translateY(6px)" }, { opacity: 1, transform: "none" }], 220))
        .observe(status, { childList: true });
    }

    /* Confetti when the completion dialog opens. */
    const dialog = document.querySelector("[data-summary]");
    if (dialog) {
      const colours = ["#4f46c9", "#e8871e", "#0f8b8d", "#d9467a", "#f2c230"];
      new MutationObserver(() => {
        if (!dialog.open) return;
        for (let i = 0; i < 70; i++) {
          const piece = document.createElement("i");
          piece.className = "confetti";
          piece.style.background = colours[i % colours.length];
          dialog.append(piece);
          const x = (Math.random() - 0.5) * 420;
          const y = -80 - Math.random() * 160;
          piece.animate([
            { transform: "translate(0, 0) rotate(0)", opacity: 1 },
            { transform: `translate(${x * 0.7}px, ${y}px) rotate(${x}deg)`, opacity: 1, offset: 0.35 },
            { transform: `translate(${x}px, ${260 + Math.random() * 120}px) rotate(${x * 3}deg)`, opacity: 0 },
          ], { duration: 1300 + Math.random() * 700, easing: "cubic-bezier(.2,.6,.4,1)" })
            .finished.then(() => piece.remove());
        }
      }).observe(dialog, { attributes: true, attributeFilter: ["open"] });
    }
  };
})();
