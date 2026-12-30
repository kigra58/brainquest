/* Session lifecycle shared by every game. Boards only draw and report moves. */
(() => {
  const host = document.getElementById("game");
  if (!host) return;
  const { api, toast } = window.BQ;
  const $ = (selector) => host.querySelector(selector);
  const board = $("[data-board]");
  const dialog = document.querySelector("[data-summary]");
  const slug = host.dataset.slug;
  const base = `/api/games/${slug}`;
  const clock = (s) => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
  const hud = (name, value) => { $(`[data-hud="${name}"]`).textContent = value; };
  const status = (text) => { $("[data-status]").textContent = text; };
  const button = (act) => $(`[data-act="${act}"]`);

  let daily = host.dataset.daily === "true";
  let number = Number(host.dataset.number) || null;
  const difficulty = Number(host.dataset.difficulty);
  let session, renderer, state, past, future, conflicts, hinted, elapsed, paused, done, queue;
  let mistakes = 0, acted = false;
  const sound = (event, delay) => { acted = true; window.BQSfx?.play(slug, event, delay); };

  const draw = () => {
    renderer.draw({ pub: session.public, state, conflicts, hinted, done });
    button("undo").disabled = done || !past.length;
    button("redo").disabled = done || !future.length;
    button("hint").disabled = done;
    button("pause").disabled = done;
    button("reset").disabled = done;
  };

  const fail = (error) => {
    if (!host.isConnected) return;
    status(error.message);
    toast(error.message, "danger");
  };

  /* Requests run one at a time so the server sees moves in order. */
  const enqueue = (job) => { queue = queue.then(job).catch(fail); return queue; };

  const finish = async (finalState) => {
    const result = await api(`${base}/complete`, { session_id: session.session_id, state: finalState });
    done = true;
    elapsed = result.time_taken;
    hud("time", clock(elapsed));
    hud("score", result.score);
    number = result.number;
    draw();
    sound("win", 0.15);
    showSummary(result);
  };

  const submit = (move) => enqueue(async () => {
    if (done) return;
    const current = session.session_id;
    const result = await api(`${base}/validate`, { session_id: current, state: move });
    if (current !== session.session_id) return;
    session.public = result.public;
    conflicts = result.conflicts;
    hud("mistakes", result.total_mistakes);
    if (result.total_mistakes > mistakes) sound("bad", 0.1);
    mistakes = result.total_mistakes;
    if (result.public.points !== undefined) hud("score", result.public.points);
    status(result.message);
    draw();
    if (result.solved) await finish(move);
  });

  const controller = {
    /* A board change that can be undone. */
    set(next) {
      if (done || paused) return;
      past.push(state);
      future = [];
      state = next;
      hinted = [];
      sound("move");
      draw();
      submit(next);
    },
    /* A one-off action such as a guess or a found word. */
    act(payload) {
      if (done || paused) return;
      hinted = [];
      sound("move");
      submit(payload);
    },
    status,
    redraw: () => draw(),
  };

  const travel = (from, to) => {
    if (done || paused || !from.length) return;
    to.push(state);
    state = from.pop();
    hinted = [];
    conflicts = [];
    sound("select");
    draw();
    submit(state);
  };

  /* The button is an icon, so its state is a class and its name a tooltip. */
  const showPause = (value) => {
    const el = button("pause");
    el.querySelector("path").setAttribute("d", value ? "M7 5l12 7-12 7z" : "M9 5v14M15 5v14");
    el.title = value ? "Resume" : "Pause";
    el.setAttribute("aria-label", el.title);
  };

  const setPaused = async (value) => {
    if (done || !session || paused === value) return;
    paused = value;
    $("[data-paused]").hidden = !value;
    board.classList.toggle("is-hidden", value);
    showPause(value);
    const result = await api(`${base}/pause`, { session_id: session.session_id, paused: value }, { keepalive: true });
    elapsed = result.elapsed;
  };

  const load = (restart = false) => enqueue(async () => {
    status("Loading puzzle…");
    dialog.close();
    session = await api(`${base}/start`, { difficulty, number, daily, restart });
    number = session.number;
    elapsed = session.elapsed;
    done = false;
    paused = false;
    past = [];
    future = [];
    conflicts = [];
    hinted = [];
    $("[data-paused]").hidden = true;
    board.classList.remove("is-hidden");
    showPause(false);
    board.replaceChildren();
    renderer = window.BQ.renderers[slug](board, controller);
    state = session.state ?? renderer.initial(session.public);
    for (const act of ["undo", "redo", "reset"]) button(act).hidden = renderer.actions === true;
    hud("level", `${session.difficulty_name} #${session.number}`);
    mistakes = session.mistakes;
    hud("mistakes", session.mistakes);
    hud("hints", session.hints);
    hud("time", clock(elapsed));
    hud("score", session.public.points ?? "–");
    status(session.state ? "Saved game restored." : "Good luck!");
    draw();
  });

  const showSummary = (r) => {
    if (!dialog.isConnected) return;
    const q = (s) => dialog.querySelector(s);
    q("[data-summary-title]").textContent = r.level_up ? `Level up! You reached level ${r.level}` : "Puzzle solved!";
    let note = r.guest ? "Create an account to earn XP, keep streaks and unlock harder levels."
      : r.replay ? "You had solved this one before, so it earns no puzzle XP." : `+${r.xp_earned} XP`;
    if (session.public.explanation) note = `${session.public.explanation} ${note}`;
    q("[data-summary-note]").textContent = note;
    const rows = [["Score", r.score], ["Time", clock(r.time_taken)], ["Mistakes", r.mistakes], ["Hints", r.hints]];
    r.rewards.forEach((w) => rows.push([w.label, `+${w.xp} XP`]));
    if (!r.guest) rows.push(["Streak", `${r.streak} day(s)`]);
    r.achievements.forEach((a) => rows.push(["Achievement unlocked", a]));
    if (r.unlocked) rows.push(["New difficulty", r.unlocked]);
    q("[data-summary-list]").replaceChildren(...rows.map(([label, value]) => {
      const li = document.createElement("li");
      li.append(Object.assign(document.createElement("span"), { textContent: label }),
        Object.assign(document.createElement("strong"), { textContent: value }));
      return li;
    }));
    dialog.showModal();
  };

  const actions = {
    undo: () => travel(past, future),
    redo: () => travel(future, past),
    reset: () => controller.set(renderer.initial(session.public)),
    pause: () => setPaused(!paused).catch(fail),
    retry: () => load(true),
    next: () => {
      const wasDaily = daily;
      daily = false;
      number = wasDaily ? null : (session?.number ?? 0) + 1;
      load();
    },
    hint: () => enqueue(async () => {
      if (done || paused) return;
      const result = await api(`${base}/hint`, { session_id: session.session_id, state });
      hud("hints", result.hints_used);
      sound("hint");
      const next = result.apply && renderer.apply?.(state, result.apply);
      status(result.message);
      hinted = result.cells;
      if (next) {
        past.push(state);
        future = [];
        state = next;
        draw();
        const hintText = result.message;
        submit(next).then(() => { if (!done) status(hintText); });
      } else {
        draw();
      }
    }),
  };

  const { signal } = window.BQ;
  /* A press that only picks something up is heard too; moves already made their own sound. */
  board.addEventListener("click", (event) => {
    if (!acted && !done && !paused && event.target.closest("button")) sound("select");
    acted = false;
  }, { signal });
  board.addEventListener("pointerdown", () => { acted = false; }, { signal });
  document.addEventListener("click", (event) => {
    const target = event.target.closest("[data-act]");
    if (target) actions[target.dataset.act]?.();
    if (event.target.closest("[data-close]")) dialog.close();
  }, { signal });
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) setPaused(true).catch(() => {});
  }, { signal });
  const ticking = setInterval(() => {
    if (session && !done && !paused) hud("time", clock(++elapsed));
  }, 1000);

  /* Helper used by grid based boards: buttons in a CSS grid with arrow key movement. */
  window.BQ.grid = (parent, width, count, onCell) => {
    const el = document.createElement("div");
    el.className = "board";
    el.style.setProperty("--cols", width);
    const cells = Array.from({ length: count }, (_, i) => {
      const cell = document.createElement("button");
      cell.type = "button";
      cell.className = "cell";
      cell.dataset.index = i;
      cell.tabIndex = i ? -1 : 0;
      cell.addEventListener("click", (e) => onCell?.(i, e));
      el.append(cell);
      return cell;
    });
    el.addEventListener("keydown", (e) => {
      const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -width, ArrowDown: width }[e.key];
      const at = cells.indexOf(document.activeElement);
      if (!step || at < 0 || el.dataset.ownKeys) return;
      e.preventDefault();
      const next = cells[at + step];
      if (!next || (Math.abs(step) === 1 && Math.floor((at + step) / width) !== Math.floor(at / width))) return;
      cells[at].tabIndex = -1;
      next.tabIndex = 0;
      next.focus();
    });
    parent.append(el);
    return { el, cells };
  };
  window.BQ.where = (i, width) => `Row ${Math.floor(i / width) + 1}, column ${(i % width) + 1}`;

  window.BQ.onLeave(() => {
    clearInterval(ticking);
    setPaused(true).catch(() => {});
  });
  window.BQ.ready(() => load());
  queue = Promise.resolve();
})();
