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
    draw({
      state,
      legal: busy ? [] : rules.legal(state),
      seat: mode === "computer" || game === "chess" || game === "checkers" ? 0 : state.turn,
      names: Array.from({ length: seats }, (_, i) => who(i)),
      onMove: move,
    });
    $("#status").textContent = state.winner === null
      ? `${who(state.turn)}${who(state.turn) === "You" ? "r" : "'s"} turn`
      : state.winner === -1 ? `Draw. ${state.note || ""}` : `${who(state.winner)}${who(state.winner) === "You" ? " win!" : " wins!"} ${state.note || ""}`;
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
    seats = many.includes(game) ? Number($("#seats").value) : 2;
    $("#seats-field").hidden = !many.includes(game);
    state = (!fresh && restore()) || BQRules[game].start(seats);
    $("#title").textContent = titles[game];
    draw = BQBoards($("#board"), game);
    render();
  };

  for (const id of ["#game", "#mode", "#seats"]) $(id).addEventListener("change", () => begin(false));
  $("#reset").addEventListener("click", () => begin(true));
  /* Back returns to the previous screen; opened directly, it goes to the home page. */
  $("#back").addEventListener("click", (e) => {
    if (history.length < 2) return;
    e.preventDefault();
    history.back();
  });
  const network = () => {
    $("#network").textContent = navigator.onLine ? "Online" : "Offline";
    $("#network").className = `badge${navigator.onLine ? " badge-success" : ""}`;
  };
  window.addEventListener("online", network);
  window.addEventListener("offline", network);
  network();
  const wanted = location.hash.slice(1);
  if (titles[wanted]) $("#game").value = wanted;
  begin(false);
  navigator.serviceWorker?.register("/sw.js").catch(() => {});
})();
