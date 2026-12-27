(() => {
  const $ = (s) => document.querySelector(s);
  const names = { chess: "Chess", ludo: "Ludo", four: "Four in a Row", tictactoe: "Tic-Tac-Toe", checkers: "Checkers", reversi: "Reversi", gomoku: "Gomoku", dots: "Dots and Boxes" };
  let chat;
  const row = (label, detail, action, onClick) => {
    const li = document.createElement("li");
    const text = document.createElement("span");
    text.append(Object.assign(document.createElement("strong"), { textContent: label }),
      Object.assign(document.createElement("span"), { className: "small muted", textContent: ` ${detail}` }));
    const button = Object.assign(document.createElement("button"), { type: "button", className: "btn", textContent: action });
    button.addEventListener("click", onClick);
    li.append(text, button);
    return li;
  };
  const fill = (selector, items, empty) => {
    const list = $(selector);
    list.replaceChildren(...items);
    if (!items.length) list.append(Object.assign(document.createElement("li"), { className: "empty", textContent: empty }));
  };
  const send = BQSocket(() => send({ type: "lobby" }), (msg) => {
    if (msg.type === "go") location.href = `/play/${msg.match}`;
    else if (msg.type === "chat") chat.add(msg.line);
    else if (msg.type === "typing") chat.typing(msg.from, msg.on);
    else if (msg.type === "error") BQ.toast(msg.message, "danger");
    else if (msg.type === "lobby") {
      const { online, open, mine, chat: lines } = msg.data;
      $("[data-count]").textContent = online.length;
      $("[data-online]").replaceChildren(...online.map((n) => Object.assign(document.createElement("span"), { className: "badge badge-success", textContent: n })));
      fill("[data-open]", open.map((t) => row(names[t.game], `by ${t.host} · ${t.taken}/${t.seats}`, "Join", () => send({ type: "join", code: t.code }))), "No open tables. Start one above.");
      fill("[data-mine]", mine.map((t) => row(names[t.game], `${t.status === "waiting" ? "waiting" : "in progress"} · code ${t.code}`, "Open", () => { location.href = `/play/${t.id}`; })), "No games in progress.");
      chat.set(lines);
    }
  });
  chat = BQChat(send, null);
  document.querySelectorAll("[data-quick]").forEach((b) => b.addEventListener("click", () => send({ type: "quick", game: b.dataset.quick })));
  document.querySelectorAll("[data-create]").forEach((b) => b.addEventListener("click", () => {
    const card = b.closest("article");
    send({ type: "create", game: b.dataset.create, seats: Number(card.querySelector("select")?.value || 2), private: true });
  }));
  $("[data-join]").addEventListener("submit", (e) => {
    e.preventDefault();
    const code = e.target.code.value.trim();
    if (code) send({ type: "join", code });
  });
})();
