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
    if (socket?.readyState !== WebSocket.OPEN) {
      if (message.type !== "typing") BQ.toast("You are offline. Try again in a moment.", "danger");
      return false;
    }
    socket.send(JSON.stringify(message));
    return true;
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
  const me = list.closest(".chat").dataset.me;
  const jump = document.querySelector("[data-chat-jump]");
  const count = document.querySelector("[data-chat-count]");
  const submit = form.querySelector(".send-btn");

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
  /* Send stays off while there is nothing to send; the count appears near the limit. */
  const refresh = () => {
    submit.disabled = !input.value.trim();
    count.hidden = input.value.length < input.maxLength - 100;
    count.textContent = input.maxLength - input.value.length;
  };
  input.addEventListener("input", () => {
    refresh();
    tell(input.value.trim() !== "");
  });

  /* Emoji picker. */
  const toggle = Object.assign(document.createElement("button"), { type: "button", className: "emoji-toggle", textContent: "😊", title: "Add an emoji" });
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
  document.addEventListener("click", (e) => { if (!picker.contains(e.target) && !toggle.contains(e.target)) open(false); }, { signal: BQ.signal });
  form.addEventListener("keydown", (e) => { if (e.key === "Escape") open(false); });
  form.prepend(toggle);
  form.append(picker);

  /* Messages: bubbles, grouped by sender, split by day. */
  const make = (tag, className, text = "") => Object.assign(document.createElement(tag), { className, textContent: text });
  const keyOf = (line) => JSON.stringify([line.from, line.at, line.text]);
  let last, unread = 0;

  const dayName = (date) => {
    const yesterday = new Date();
    yesterday.setDate(yesterday.getDate() - 1);
    if (date.toDateString() === new Date().toDateString()) return "Today";
    if (date.toDateString() === yesterday.toDateString()) return "Yesterday";
    return date.toLocaleDateString([], { day: "numeric", month: "short", year: "numeric" });
  };

  const hue = (name) => [...name].reduce((sum, c) => (sum * 31 + c.codePointAt(0)) % 360, 7);

  const atBottom = () => list.scrollHeight - list.scrollTop - list.clientHeight < 40;
  const toBottom = () => {
    list.scrollTop = list.scrollHeight;
    unread = 0;
    jump.hidden = true;
  };
  jump.addEventListener("click", () => { toBottom(); list.focus(); });
  list.addEventListener("scroll", () => { if (atBottom()) { unread = 0; jump.hidden = true; } });

  const append = (line) => {
    const date = new Date(line.at);
    const before = last && new Date(last.at);
    const newDay = before?.toDateString() !== date.toDateString();
    /* A follow-up from the same person within five minutes drops the name and picture. */
    const grouped = !newDay && last.from === line.from && date - before < 5 * 60 * 1000;
    list.querySelector(".chat-empty")?.remove();
    if (newDay) list.append(make("li", "chat-day", dayName(date)));

    const mine = line.from === me;
    const item = make("li", `chat-msg${mine ? " is-mine" : ""}${grouped ? " is-grouped" : ""}`);
    if (!mine) {
      const avatar = make("span", "chat-avatar", [...line.from][0]?.toUpperCase());
      avatar.setAttribute("aria-hidden", "true");
      avatar.style.setProperty("--hue", hue(line.from));
      item.append(avatar);
    }
    const meta = make("div", "chat-meta");
    const time = make("time", "", date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }));
    time.dateTime = line.at;
    meta.append(make("strong", "", mine ? "You" : line.from), time);
    const bubble = make("p", "chat-bubble", line.text);
    bubble.title = date.toLocaleString();
    const body = make("div", "chat-body");
    body.append(meta, bubble);
    item.append(body);
    list.append(item);
    last = line;
  };

  /* New messages never pull someone away from older ones they are reading. */
  const add = (line) => {
    typing(line.from, false);
    const follow = line.from === me || atBottom();
    append(line);
    if (follow) return toBottom();
    unread += 1;
    jump.textContent = `${unread} new message${unread === 1 ? "" : "s"} ↓`;
    jump.hidden = false;
  };

  const set = (lines) => {
    /* The server resends history often; redraw only when something is new. */
    if (last && lines.length && keyOf(lines.at(-1)) === keyOf(last)) return;
    const follow = !last || atBottom(), from = list.scrollTop;
    last = undefined;
    list.replaceChildren();
    lines.forEach(append);
    if (!lines.length) list.append(make("li", "chat-empty", "No messages yet. Say hello 👋"));
    if (follow) toBottom();
    else list.scrollTop = from;
  };

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    /* Keep the draft when the message could not be sent. */
    if (!text || !send({ type: "chat", match: matchId, text })) return;
    input.value = "";
    toldAt = 0;
    refresh();
    open(false);
  });
  return { add, typing, set };
};
