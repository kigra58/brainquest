/* One WebSocket per page with automatic reconnect and the "appear offline" switch. */
window.BQSocket = (onOpen, onMessage) => {
  const badge = document.querySelector("[data-network]");
  const toggle = document.querySelector("[data-hidden]");
  const hidden = () => { try { return localStorage.getItem("bq-hidden") === "1"; } catch { return false; } };
  let socket, retry, delay = 1000, closed = false;
  const show = (online) => {
    if (!badge) return;
    badge.textContent = online ? (hidden() ? "Appearing offline" : "Online") : "Offline · reconnecting";
    badge.className = `badge${online && !hidden() ? " badge-success" : ""}`;
  };
  const send = (message) => {
    if (socket?.readyState !== WebSocket.OPEN) return message.type === "typing" ? undefined : BQ.toast("You are offline. Try again in a moment.", "danger");
    socket.send(JSON.stringify(message));
  };
  const connect = () => {
    socket = new WebSocket(`${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/ws`);
    socket.addEventListener("open", () => {
      delay = 1000;
      send({ type: "status", hidden: hidden() });
      show(true);
      onOpen();
    });
    socket.addEventListener("message", (e) => { if (!closed) onMessage(JSON.parse(e.data)); });
    socket.addEventListener("close", () => {
      show(false);
      if (!closed) retry = setTimeout(connect, (delay = Math.min(delay * 2, 15000)));
    });
  };
  if (toggle) {
    toggle.checked = hidden();
    toggle.addEventListener("change", () => {
      try { localStorage.setItem("bq-hidden", toggle.checked ? "1" : "0"); } catch { /* storage blocked */ }
      send({ type: "status", hidden: toggle.checked });
      show(true);
    });
  }
  window.addEventListener("beforeunload", () => { closed = true; }, { signal: BQ.signal });
  BQ.onLeave(() => {
    closed = true;
    clearTimeout(retry);
    socket?.close();
  });
  connect();
  return send;
};

const EMOJI = "😀 😂 🤣 😊 😍 😎 🤔 😅 😉 😜 😢 😭 😡 😱 😴 🤯 🙄 😇 🥳 🤝 👍 👎 👏 🙌 🙏 💪 👋 ✌️ 🔥 ✨ 🎉 🏆 🎯 🎲 ♟️ ❤️ 💔 💯 ⭐ 👀".split(" ");

/* Chat list and form shared by the lobby and the table. */
window.BQChat = (send, matchId) => {
  const list = document.querySelector("[data-chat]");
  const form = document.querySelector("[data-chat-form]");
  const input = form.text;

  /* Who else is writing. Each name expires in case the "stopped" notice never arrives. */
  const writers = new Map();
  const notice = Object.assign(document.createElement("p"), { className: "typing small muted" });
  notice.setAttribute("aria-live", "polite");
  form.before(notice);
  const showWriters = () => {
    const names = [...writers.keys()];
    notice.classList.toggle("on", names.length > 0);
    notice.textContent = !names.length ? ""
      : names.length === 1 ? `${names[0]} is typing`
      : names.length === 2 ? `${names[0]} and ${names[1]} are typing` : "Several people are typing";
  };
  const typing = (from, on) => {
    clearTimeout(writers.get(from));
    if (on) writers.set(from, setTimeout(() => typing(from, false), 4000));
    else writers.delete(from);
    showWriters();
  };

  let toldAt = 0;
  const tell = (on) => {
    if (on ? Date.now() - toldAt < 2000 : !toldAt) return;
    toldAt = on ? Date.now() : 0;
    send({ type: "typing", match: matchId, on });
  };
  input.addEventListener("input", () => tell(input.value.trim() !== ""));

  /* Emoji picker. */
  const toggle = Object.assign(document.createElement("button"), { type: "button", className: "btn emoji-toggle", textContent: "😊", title: "Add an emoji" });
  toggle.setAttribute("aria-label", "Add an emoji");
  toggle.setAttribute("aria-expanded", "false");
  const picker = Object.assign(document.createElement("div"), { className: "emoji-picker", hidden: true });
  const open = (yes) => { picker.hidden = !yes; toggle.setAttribute("aria-expanded", String(yes)); };
  picker.append(...EMOJI.map((emoji) => {
    const button = Object.assign(document.createElement("button"), { type: "button", textContent: emoji });
    button.addEventListener("click", () => {
      const { selectionStart: from, selectionEnd: to, value } = input;
      if (value.length - (to - from) + emoji.length > input.maxLength) return;
      input.setRangeText(emoji, from, to, "end");
      input.focus();
      input.dispatchEvent(new Event("input"));
    });
    return button;
  }));
  toggle.addEventListener("click", () => open(picker.hidden));
  document.addEventListener("click", (e) => { if (!picker.contains(e.target) && e.target !== toggle) open(false); }, { signal: BQ.signal });
  form.addEventListener("keydown", (e) => { if (e.key === "Escape") open(false); });
  form.prepend(toggle);
  form.append(picker);

  const add = (line) => {
    typing(line.from, false);
    const item = document.createElement("li");
    const name = Object.assign(document.createElement("strong"), { textContent: line.from });
    const time = Object.assign(document.createElement("time"), { textContent: new Date(line.at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) });
    item.append(name, time, Object.assign(document.createElement("p"), { textContent: line.text }));
    list.append(item);
    list.scrollTop = list.scrollHeight;
  };
  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = form.text.value.trim();
    if (text) send({ type: "chat", match: matchId, text });
    form.text.value = "";
    toldAt = 0;
    open(false);
  });
  return { add, typing, set: (lines) => { list.replaceChildren(); lines.forEach(add); } };
};
