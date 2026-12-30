/* One WebSocket per page with automatic reconnect and the "appear offline" switch. */
window.BQSocket = (onOpen, onMessage) => {
  const badge = document.querySelector("[data-network]");
  const toggle = document.querySelector("[data-hidden]");
  const hidden = () => { try { return localStorage.getItem("bq-hidden") === "1"; } catch { return false; } };
  let socket, retry, delay = 1000, closed = false;
  const show = (online) => {
    if (!badge) return;
    badge.textContent = online ? (hidden() ? "offline" : "Online") : "Offline · reconnecting";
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

/* Each entry is the emoji, then the words that find it. */
const EMOJI = [
  { id: "smileys", icon: "😀", label: "Smileys", items: ["😀 grin happy", "😂 laugh tears joy lol", "🤣 rofl laugh", "😊 smile blush", "🙂 smile", "😉 wink", "😍 love eyes heart", "🥰 love hearts", "😘 kiss", "😎 cool sunglasses", "🤩 star wow excited", "🥳 party celebrate", "🤔 think hmm", "🤨 doubt", "😏 smirk", "🙄 eye roll", "😅 sweat relief", "😜 tongue wink playful", "🤪 crazy silly", "😇 angel innocent", "🤭 oops giggle", "🤫 quiet secret", "😐 neutral", "😴 sleep tired", "🥱 yawn bored", "😬 awkward", "😮 wow surprised", "😱 scream shock", "🤯 mind blown", "😳 flushed", "🥺 please", "😢 sad cry", "😭 sob cry", "😤 huff proud", "😡 angry mad", "🤬 swear angry", "😈 devil", "🤖 robot computer", "👻 ghost", "💀 skull dead"] },
  { id: "hands", icon: "👍", label: "Gestures", items: ["👍 thumbs up yes good like", "👎 thumbs down no bad", "👏 clap well done", "🙌 raised hands hooray", "🤝 handshake good game gg", "🙏 please thanks pray", "👋 wave hello bye", "✌️ peace victory", "🤞 fingers crossed luck", "👌 ok perfect", "🤌 italian", "💪 strong muscle", "🫡 salute", "🤙 call me", "👊 fist bump", "✊ fist", "☝️ one point up", "👀 eyes look watching", "🧠 brain smart", "🫶 heart hands love"] },
  { id: "hearts", icon: "❤️", label: "Hearts", items: ["❤️ red heart love", "🧡 orange heart", "💛 yellow heart", "💚 green heart", "💙 blue heart", "💜 purple heart", "🖤 black heart", "🤍 white heart", "💔 broken heart", "💖 sparkle heart", "💕 two hearts", "🔥 fire hot", "✨ sparkles", "⭐ star", "🌟 glowing star", "💫 dizzy", "💯 hundred perfect", "⚡ fast lightning", "💥 boom", "❓ question"] },
  { id: "games", icon: "🏆", label: "Games and party", items: ["🏆 trophy win winner", "🥇 gold first medal", "🥈 silver second", "🥉 bronze third", "👑 crown king queen", "🎯 target bullseye", "🎲 dice roll luck", "♟️ chess pawn", "🧩 puzzle", "🎮 game controller", "🃏 joker card", "🎉 party popper celebrate", "🎊 confetti", "🎈 balloon", "🎁 gift", "🚀 rocket go", "⏳ wait hourglass", "⏰ clock time hurry", "🍀 luck clover", "🍕 pizza food"] },
];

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

  /* Emoji picker: search, categories and the ones used lately. */
  const toggle = Object.assign(document.createElement("button"), { type: "button", className: "emoji-toggle", textContent: "😊", title: "Add an emoji" });
  toggle.setAttribute("aria-label", "Add an emoji");
  toggle.setAttribute("aria-expanded", "false");
  const picker = Object.assign(document.createElement("div"), { className: "emoji-picker", hidden: true });
  const search = Object.assign(document.createElement("input"), { type: "search", className: "emoji-search", placeholder: "Search emoji", autocomplete: "off" });
  search.setAttribute("aria-label", "Search emoji");
  const tabs = Object.assign(document.createElement("div"), { className: "emoji-tabs" });
  const heading = Object.assign(document.createElement("p"), { className: "emoji-heading" });
  const grid = Object.assign(document.createElement("div"), { className: "emoji-grid" });
  const all = EMOJI.flatMap((group) => group.items);
  const recent = () => {
    try { return JSON.parse(localStorage.getItem("bq-emoji") || "[]").map((e) => all.find((item) => item.split(" ")[0] === e)).filter(Boolean); }
    catch { return []; }
  };
  const remember = (emoji) => {
    try { localStorage.setItem("bq-emoji", JSON.stringify([emoji, ...recent().map((i) => i.split(" ")[0]).filter((e) => e !== emoji)].slice(0, 16))); }
    catch { /* storage blocked */ }
  };
  const insert = (emoji) => {
    const { selectionStart: from, selectionEnd: to, value } = input;
    if (value.length - (to - from) + emoji.length > input.maxLength) return;
    input.setRangeText(emoji, from, to, "end");
    input.dispatchEvent(new Event("input"));
    remember(emoji);
  };
  const fill = (items, title) => {
    heading.textContent = items.length ? title : "No emoji found";
    grid.replaceChildren(...items.map((item) => {
      const [emoji, ...words] = item.split(" ");
      const button = Object.assign(document.createElement("button"), { type: "button", textContent: emoji, title: words.join(" ") });
      button.setAttribute("aria-label", words.join(" "));
      button.addEventListener("click", () => insert(emoji));
      return button;
    }));
    grid.scrollTop = 0;
  };
  const sections = [{ id: "recent", icon: "🕘", label: "Recently used" }, ...EMOJI];
  const show_section = (id) => {
    search.value = "";
    for (const tab of tabs.children) tab.setAttribute("aria-pressed", String(tab.dataset.id === id));
    const section = sections.find((s) => s.id === id);
    fill(section.items ?? recent(), section.label);
  };
  tabs.append(...sections.map((section) => {
    const tab = Object.assign(document.createElement("button"), { type: "button", textContent: section.icon, title: section.label });
    tab.dataset.id = section.id;
    tab.setAttribute("aria-label", section.label);
    tab.addEventListener("click", () => show_section(section.id));
    return tab;
  }));
  search.addEventListener("input", () => {
    const query = search.value.trim().toLowerCase();
    if (!query) return show_section("smileys");
    for (const tab of tabs.children) tab.setAttribute("aria-pressed", "false");
    fill(all.filter((item) => item.toLowerCase().includes(query)), "Results");
  });
  /* Enter in the search box must not send the message. */
  search.addEventListener("keydown", (e) => { if (e.key === "Enter") { e.preventDefault(); grid.querySelector("button")?.click(); } });
  picker.append(search, tabs, heading, grid);
  const open = (yes) => {
    picker.hidden = !yes;
    toggle.setAttribute("aria-expanded", String(yes));
    if (yes) show_section(recent().length ? "recent" : "smileys");
  };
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
    const marks = line.text.replace(/\s/g, "");
    if (/^(\p{Extended_Pictographic}|\p{Emoji_Modifier}|\uFE0F|\u200D)+$/u.test(marks) && [...new Intl.Segmenter().segment(marks)].length <= 3) bubble.classList.add("is-jumbo");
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
