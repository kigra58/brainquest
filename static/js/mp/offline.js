/* Offline play: against the computer or on one device. Nothing here needs the network. */
(() => {
  const $ = (s) => document.querySelector(s);
  const titles = { chess: "Chess", ludo: "Ludo", four: "Four in a Row", tictactoe: "Tic-Tac-Toe", checkers: "Checkers", reversi: "Reversi", gomoku: "Gomoku", dots: "Dots and Boxes" };
  const many = ["ludo", "dots"];
  let game, mode, seats, state, draw, timer;

  const key = () => `bq-offline-${game}-${mode}-${seats}`;
  const save = () => { try { localStorage.setItem(key(), JSON.stringify(state)); } catch { /* storage blocked */ } };
  const restore = () => { try { return JSON.parse(localStorage.getItem(key())); } catch { return null; } };
  const computerTurn = () => mode === "computer" && state.turn !== 0 && state.winner === null;
  const who = (seat) => (mode === "computer" ? (seat === 0 ? "You" : "Computer") : `Player ${seat + 1}`);

  const render = () => {
    const rules = BQRules[game];
    const busy = computerTurn();
    const status = state.winner === null
      ? `${who(state.turn)}${who(state.turn) === "You" ? "r" : "'s"} turn`
      : state.winner === -1 ? `Draw. ${state.note || ""}` : `${who(state.winner)}${who(state.winner) === "You" ? " win!" : " wins!"} ${state.note || ""}`;
    /* Chess shows this inside the opponent's bar; the line itself stays for screen readers. */
    $("#play").classList.toggle("status-in-bar", game === "chess");
    draw({
      status,
      state,
      legal: busy ? [] : rules.legal(state),
      seat: mode === "computer" || game === "chess" || game === "checkers" ? 0 : state.turn,
      viewer: mode === "computer" ? 0 : undefined,
      names: Array.from({ length: seats }, (_, i) => who(i)),
      onMove: move,
    });
    $("#status").textContent = status;
    clearTimeout(timer);
    if (busy) timer = setTimeout(() => move(rules.computer(state)), 600);
  };
  const move = (m) => {
    state = BQRules[game].apply(state, m);
    save();
    render();
  };
  const begin = (fresh) => {
    game = $("#game").value;
    mode = $("#mode").value;
    const most = game === "ludo" ? 6 : 4;
    for (const option of $("#seats").options) option.hidden = option.disabled = Number(option.value) > most;
    if (Number($("#seats").value) > most) $("#seats").value = String(most);
    seats = many.includes(game) ? Number($("#seats").value) : 2;
    $("#seats-field").hidden = !many.includes(game);
    state = (!fresh && restore()) || BQRules[game].start(seats);
    $("#title").textContent = titles[game];
    BQHowTo($("#how-to"), game);
    draw = BQBoards($("#board"), game);
    render();
  };

  /* Each card has one Play button: against the computer, or ?with=friends for two people on this device. */
  const friends = new URLSearchParams(location.search).get("with") === "friends";
  const heading = friends ? "Play on this device" : "Play with computer";
  document.title = `${heading} · BrainQuest`;
  for (const button of document.querySelectorAll("#picker [data-mode]")) {
    if (button.dataset.mode !== (friends ? "local" : "computer")) button.remove();
    else Object.assign(button, { textContent: "Play", className: "btn btn-primary" });
  }

  /* The address picks the screen: no game after # shows the cards, #chess opens that board. */
  let picked = false;
  const show = () => {
    const wanted = location.hash.slice(1);
    const open = Object.hasOwn(titles, wanted);
    $("#picker").hidden = open;
    $("#play").hidden = !open;
    $("#how-to").hidden = !open;
    clearTimeout(timer);
    if (!open) {
      $("#title").textContent = heading;
      picked = true;
      return;
    }
    $("#game").value = wanted;
    begin(false);
  };
  window.addEventListener("hashchange", show);
  /* A card button carries the choices into the board's own controls, then opens it. */
  $("#picker").addEventListener("click", (e) => {
    const button = e.target.closest("[data-mode]");
    if (!button) return;
    const card = button.closest("[data-game]");
    $("#mode").value = button.dataset.mode;
    const players = card.querySelector("select");
    if (players) $("#seats").value = players.value;
    location.hash = card.dataset.game;
  });

  $("#game").addEventListener("change", () => {
    history.replaceState(history.state, "", `#${$("#game").value}`);
    begin(false);
  });
  for (const id of ["#mode", "#seats"]) $(id).addEventListener("change", () => begin(false));
  $("#reset").addEventListener("click", () => begin(true));
  /* Back goes from a board to the cards. From the cards the link itself leads to the dashboard. */
  $("#back").addEventListener("click", (e) => {
    if ($("#play").hidden) return;
    e.preventDefault();
    if (picked) return history.back();
    history.replaceState(history.state, "", location.pathname + location.search);
    show();
  });
  const network = () => {
    $("#network").textContent = navigator.onLine ? "Online" : "Offline";
    $("#network").className = `badge${navigator.onLine ? " badge-success" : ""}`;
  };
  window.addEventListener("online", network);
  window.addEventListener("offline", network);
  network();
  show();
  navigator.serviceWorker?.register("/sw.js").catch(() => {});
})();
