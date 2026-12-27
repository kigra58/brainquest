(() => {
  const host = document.querySelector("[data-table]");
  const $ = (s) => host.querySelector(s);
  const id = host.dataset.table;
  let view, draw, chat, call;

  const statusText = () => {
    const { status, state, players, you, seats } = view;
    const name = (seat) => (seat === you ? "You" : players.find((p) => p.seat === seat)?.name ?? "A player");
    if (status === "waiting") return `Waiting for players (${players.length}/${seats}). Share code ${view.code}.`;
    if (status === "done") {
      if (state?.winner === -1) return `Draw. ${state.note || ""}`;
      return state?.winner === undefined || state?.winner === null ? "This game has ended." : `${name(state.winner)} won! ${state.note || ""}`;
    }
    return `${state.turn === you ? "Your turn" : `${name(state.turn)}'s turn`}${state.check ? " · Check!" : ""}`;
  };

  const render = () => {
    const { players, you, status, state, legal } = view;
    $("[data-status]").textContent = statusText();
    $("[data-players]").replaceChildren(...players.map((p) => {
      const li = document.createElement("li");
      const dot = Object.assign(document.createElement("span"), { className: `dot${p.online ? " on" : ""}`, title: p.online ? "Online" : "Offline" });
      const side = view.game === "chess" ? ["White", "Black"][p.seat] : view.game === "ludo" && state ? ["Red", "Green", "Yellow", "Blue"][state.colors[p.seat]] : view.game === "four" ? ["Coral", "Gold"][p.seat] : view.game === "tictactoe" ? ["X", "O"][p.seat]
        : view.game === "checkers" ? ["Red", "Black"][p.seat] : view.game === "reversi" || view.game === "gomoku" ? ["Black", "White"][p.seat]
        : view.game === "dots" ? ["Cyan", "Coral", "Gold", "Violet"][p.seat] : "";
      li.append(dot, Object.assign(document.createElement("strong"), { textContent: `${p.name}${p.seat === you ? " (you)" : ""}` }),
        Object.assign(document.createElement("span"), { className: "small muted", textContent: `${side} · ${p.online ? "online" : "offline"}` }));
      return li;
    }));
    $("[data-start]").hidden = !(status === "waiting" && you === 0 && players.length >= 2);
    $("[data-leave]").hidden = status === "done";
    $("[data-leave]").textContent = status === "waiting" ? "Leave table" : "Resign";
    const board = $("[data-board]");
    if (!state) {
      board.replaceChildren(Object.assign(document.createElement("p"), { className: "empty", textContent: "The board appears when the game starts." }));
      return;
    }
    draw ||= BQBoards(board, view.game);
    const seatNames = [];
    players.forEach((p) => { seatNames[p.seat] = p.name; });
    draw({ state, legal, seat: you, names: seatNames, onMove: (move) => send({ type: "move", match: id, move }) });
  };

  const send = BQSocket(() => send({ type: "watch", match: id }), (msg) => {
    if (msg.type === "match") {
      const first = !view;
      view = msg.data;
      render();
      if (first) chat.set(view.chat);
    } else if (msg.type === "chat") chat.add(msg.line);
    else if (msg.type === "typing") chat.typing(msg.from, msg.on);
    else if (msg.type === "signal") call.receive(msg.from, msg.name, msg.data);
    else if (msg.type === "gone") BQ.visit("/play");
    else if (msg.type === "error") BQ.toast(msg.message, "danger");
  });
  chat = BQChat(send, id);
  call = BQCall({ send, matchId: id, ice: JSON.parse(host.dataset.ice), players: () => view?.players ?? [], me: () => view?.yourId });
  $("[data-start]").addEventListener("click", () => send({ type: "start", match: id }));
  let armed = false;
  $("[data-leave]").addEventListener("click", (e) => {
    /* A second press confirms, so one stray click cannot resign a game. */
    if (view?.status === "active" && !armed) {
      armed = true;
      e.currentTarget.textContent = "Press again to resign";
      setTimeout(() => { armed = false; if (view.status === "active") $("[data-leave]").textContent = "Resign"; }, 4000);
      return;
    }
    send({ type: "leave", match: id });
    if (view?.status === "waiting") setTimeout(() => { if (host.isConnected) BQ.visit("/play"); }, 300);
  });
})();
