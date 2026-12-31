(() => {
  const host = document.querySelector("[data-table]");
  const $ = (s) => host.querySelector(s);
  const id = host.dataset.table;
  let view, draw, chat;

  const statusText = () => {
    const { status, state, players, you, seats } = view;
    const name = (seat) => (seat === you ? "You" : players.find((p) => p.seat === seat)?.name ?? "A player");
    if (status === "waiting") return "Waiting for players";
    if (status === "done") {
      if (state?.winner === -1) return `Draw. ${state.note || ""}`;
      return state?.winner === undefined || state?.winner === null ? "This game has ended." : `${name(state.winner)} won! ${state.note || ""}`;
    }
    return `${state.turn === you ? "Your turn" : `${name(state.turn)}'s turn`}${state.check ? " · Check!" : ""}`;
  };

  /* A new game needs everyone's yes, so the button shows who is still to press it. */
  const restartState = () => {
    const asked = view.state?.restart ?? [];
    const button = $("[data-restart]");
    button.hidden = view.status === "waiting" || !view.state;
    const mine = asked.includes(view.you);
    const names = asked.map((seat) => view.players.find((p) => p.seat === seat)?.name ?? "A player");
    button.classList.toggle("is-asked", asked.length > 0);
    button.title = mine ? "Waiting for others to agree" : asked.length ? "Agree to restart" : "Restart game";
    button.setAttribute("aria-label", button.title);
    if (!asked.length) return "";
    return ` · Restart asked by ${mine && asked.length === 1 ? "you" : names.join(", ")} (${asked.length}/${view.players.length})`;
  };

  const copyButton = (code) => {
    const button = Object.assign(document.createElement("button"), { type: "button", className: "btn btn-ghost copy-btn", title: "Copy code" });
    button.setAttribute("aria-label", "Copy code");
    button.innerHTML = '<svg class="call-icon" viewBox="0 0 24 24" aria-hidden="true"><rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15H4V4h11v1"/></svg>';
    button.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(code);
        BQ.toast("Code copied");
      } catch {
        BQ.toast("Could not copy. Select the code and copy it yourself.", "danger");
      }
    });
    return button;
  };

  /* Before the game starts: the code to share and who has taken a seat. */
  const lobbyPanel = () => {
    const { players, you, seats, code } = view;
    const el = (tag, className, text = "") => Object.assign(document.createElement(tag), { className, textContent: text });
    const panel = el("div", "wait-panel");
    const share = el("div", "wait-code");
    share.append(el("span", "small muted", "Share code"), el("strong", "", code), copyButton(code));
    const list = el("ul", "wait-seats");
    for (let seat = 0; seat < seats; seat++) {
      const player = players.find((p) => p.seat === seat);
      const item = el("li", player ? "is-taken" : "");
      item.append(el("strong", "", player ? player.name : "Open seat"),
        el("span", "small muted", !player ? "Waiting…" : seat === you ? "You" : "Joined"));
      list.append(item);
    }
    const hint = players.length < 2 ? "Invite a friend with the code. The game can start with 2 players."
      : you === 0 ? "Press Start game when everyone is in." : "Waiting for the host to start the game.";
    panel.append(share, el("p", "small muted", `${players.length} of ${seats} seats filled`), list, el("p", "small muted", hint));
    return panel;
  };

  const render = () => {
    const { players, you, status, state, legal } = view;
    $("[data-status]").textContent = statusText() + restartState();
    $("[data-board]").closest(".card").classList.toggle("is-waiting", status === "waiting");
    $("[data-players]").replaceChildren(...players.map((p) => {
      const li = document.createElement("li");
      const dot = Object.assign(document.createElement("span"), { className: `dot${p.online ? " on" : ""}`, title: p.online ? "Online" : "Offline" });
      const side = view.game === "chess" ? ["White", "Black"][p.seat] : view.game === "ludo" && state ? ["Red", "Green", "Yellow", "Blue", "Purple", "Orange"][state.colors[p.seat]] : view.game === "four" ? ["Coral", "Gold"][p.seat] : view.game === "tictactoe" ? ["X", "O"][p.seat]
        : view.game === "checkers" ? ["Red", "Black"][p.seat] : view.game === "reversi" || view.game === "gomoku" ? ["Black", "White"][p.seat]
        : view.game === "dots" ? ["Cyan", "Coral", "Gold", "Violet"][p.seat] : "";
      li.append(dot, Object.assign(document.createElement("strong"), { textContent: `${p.name}${p.seat === you ? " (you)" : ""}` }),
        Object.assign(document.createElement("span"), { className: "small muted", textContent: `${side} · ${p.online ? "online" : "offline"}` }));
      return li;
    }));
    $("[data-start]").hidden = !(status === "waiting" && you === 0 && players.length >= 2);
    $("[data-leave]").hidden = status === "done";
    const leave = $("[data-leave]"), waiting = status === "waiting";
    leave.title = waiting ? "Leave table" : "Resign";
    leave.setAttribute("aria-label", leave.title);
    leave.classList.toggle("is-resign", !waiting);
    const help = $("[data-how-to]");
    BQHowTo(help, view.game);
    help.hidden = false;
    const board = $("[data-board]");
    if (!state) {
      board.replaceChildren(status === "waiting" ? lobbyPanel() : Object.assign(document.createElement("p"), { className: "empty", textContent: "The game did not start." }));
      return;
    }
    draw ||= BQBoards(board, view.game);
    const seatNames = [];
    players.forEach((p) => { seatNames[p.seat] = p.name; });
    draw({ state, legal, seat: you, viewer: you, names: seatNames, onMove: (move) => send({ type: "move", match: id, move }) });
  };

  const send = BQSocket(() => send({ type: "watch", match: id }), (msg) => {
    if (msg.type === "match") {
      const before = view?.state?.restart?.length ?? 0;
      const asked = msg.data.state?.restart ?? [];
      if (asked.length > before && !asked.includes(msg.data.you)) {
        BQ.toast("Restart requested. Press the restart button to agree.");
        window.BQSfx?.chime();
      }
      view = msg.data;
      render();
      chat.set(view.chat);
    } else if (msg.type === "restarted") {
      draw = null;
      view = null;
      $("[data-board]").replaceChildren();
      document.querySelector(".win-layer")?.remove();
      BQ.toast("New game");
    } else if (msg.type === "chat") chat.add(msg.line);
    else if (msg.type === "typing") chat.typing(msg.from, msg.on);
    else if (msg.type === "signal") BQCall.heard(msg.name, msg.data);
    else if (msg.type === "gone") BQ.visit("/play/friends");
    else if (msg.type === "error") BQ.toast(msg.message, "danger");
  });
  chat = BQChat(send, id);
  BQCall.attach({ matchId: id, ice: JSON.parse(host.dataset.ice), root: host });
  $("[data-start]").addEventListener("click", () => send({ type: "start", match: id }));
  $("[data-restart]").addEventListener("click", () => send({ type: "restart", match: id }));
  let armed = false;
  $("[data-leave]").addEventListener("click", (e) => {
    /* A second press confirms, so one stray click cannot resign a game. */
    if (view?.status === "active" && !armed) {
      armed = true;
      const button = e.currentTarget;
      button.classList.add("is-armed");
      button.title = "Press again to resign";
      button.setAttribute("aria-label", button.title);
      BQ.toast(button.title, "danger");
      setTimeout(() => {
        armed = false;
        button.classList.remove("is-armed");
        if (view.status !== "active") return;
        button.title = "Resign";
        button.setAttribute("aria-label", "Resign");
      }, 4000);
      return;
    }
    send({ type: "leave", match: id });
    if (view?.status === "waiting") setTimeout(() => { if (host.isConnected) BQ.visit("/play/friends"); }, 300);
  });
})();
