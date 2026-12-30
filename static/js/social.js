/* Friends, online players, private chat, notifications and calls, on every page.
   One socket for the whole visit: pages are swapped underneath it. */
(() => {
  const make = (tag, className = "", text = "") => Object.assign(document.createElement(tag), { className, textContent: text });
  const button = (text, onClick, className = "btn") => {
    const b = Object.assign(make("button", className, text), { type: "button" });
    b.addEventListener("click", onClick);
    return b;
  };
  const icon = (path, title, onClick, className = "btn") => {
    const b = button("", onClick, `${className} call-btn`);
    b.innerHTML = `<svg class="call-icon" viewBox="0 0 24 24" aria-hidden="true">${path}</svg>`;
    b.title = title;
    b.setAttribute("aria-label", title);
    return b;
  };
  const PHONE = '<path d="M6.5 3.5h3l1.5 4.5-2 1.5a12 12 0 0 0 5.5 5.5l1.5-2 4.5 1.5v3a2.5 2.5 0 0 1-2.7 2.5A16.5 16.5 0 0 1 4 6.2 2.5 2.5 0 0 1 6.5 3.5z"/>';
  const CAMERA = '<rect x="3" y="6" width="12" height="12" rx="2.5"/><path d="M15 10.5l6-3.5v10l-6-3.5"/>';
  const CHAT = '<path d="M4 5h16v11H9l-5 4z"/>';
  const PLAY = '<path d="M7 5l12 7-12 7z"/>';
  const HANGUP = '<path d="M3 15v-2.5c5-5 13-5 18 0V15l-4 1-1-3c-2.7-1-5.3-1-8 0l-1 3z"/>';
  const REMOVE = '<path d="M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13"/>';
  const TABS = [["online", "Online"], ["friends", "Friends"], ["alerts", "Alerts"], ["calls", "Calls"]];
  const CATEGORIES = [["all", "All"], ["friend", "Friends"], ["game", "Games"], ["chat", "Chat"], ["call", "Calls"]];

  let data = { online: [], friends: [], requests: [], unread: {}, games: [] };
  let notices = [], calls = [], lines = [];
  let tab = "online", category = "all", chatWith = null;
  let outgoing = null; // the call being placed
  let ringing = null; // the call coming in
  let socket, delay = 1000, closed = false;

  const hidden = () => { try { return localStorage.getItem("bq-hidden") === "1"; } catch { return false; } };
  const send = (message) => {
    if (socket?.readyState !== WebSocket.OPEN) { BQ.toast("You are offline. Try again in a moment.", "danger"); return false; }
    socket.send(JSON.stringify(message));
    return true;
  };

  /* The switch in the top bar: on shows you to others, off appears offline. */
  const toggle = document.querySelector("[data-online-toggle]");
  const badge = document.querySelector("[data-network]");
  const showStatus = () => {
    const connected = socket?.readyState === WebSocket.OPEN;
    if (toggle) toggle.checked = !hidden();
    if (badge) badge.textContent = !connected ? "Reconnecting" : hidden() ? "Offline" : "Online";
  };
  toggle?.addEventListener("change", () => {
    try { localStorage.setItem("bq-hidden", toggle.checked ? "0" : "1"); } catch { /* storage blocked */ }
    if (socket?.readyState === WebSocket.OPEN) send({ type: "status", hidden: !toggle.checked });
    showStatus();
  });

  /* The panel. */
  const panel = make("aside", "social");
  panel.hidden = true;
  panel.setAttribute("aria-label", "Friends and notifications");
  const head = make("div", "social-head");
  const tabBar = make("div", "social-tabs");
  const body = make("div", "social-body");
  const close = button("✕", () => show(false), "btn btn-ghost");
  close.setAttribute("aria-label", "Close");
  head.append(tabBar, close);
  panel.append(head, body);
  document.body.append(panel);

  const show = (open, which) => {
    panel.hidden = !open;
    if (!open) { chatWith = null; return; }
    if (which) open_tab(which);
  };
  const open_tab = (which) => {
    tab = which;
    chatWith = null;
    if (which === "alerts") send({ type: "notifications" });
    if (which === "calls") send({ type: "callhistory" });
    render();
  };
  const openChat = (friend) => {
    panel.hidden = false;
    tab = "friends";
    chatWith = friend;
    lines = [];
    send({ type: "messages", with: friend.id });
    render();
  };

  const row = (name, detail, ...actions) => {
    const item = make("li", "social-row");
    const who = make("div", "social-who");
    who.append(make("strong", "", name));
    if (detail) who.append(make("span", "small muted", detail));
    const acts = make("div", "social-actions");
    acts.append(...actions);
    item.append(who, acts);
    return item;
  };
  const list = (items, empty) => {
    const ul = make("ul", "social-list");
    ul.append(...items);
    if (!items.length) ul.append(make("li", "empty", empty));
    return ul;
  };

  const invite = (friend) => {
    const pick = make("select", "input");
    pick.setAttribute("aria-label", `Game to play with ${friend.name}`);
    pick.append(new Option("Play…", ""), ...data.games.map((g) => new Option(g.name, g.slug)));
    pick.addEventListener("change", () => {
      if (pick.value && send({ type: "invite", to: friend.id, game: pick.value })) {
        BQ.toast(`Invitation sent to ${friend.name}`);
        show(false);
      }
    });
    return pick;
  };

  const placeCall = async (friend, kind) => {
    if (outgoing) return BQ.toast("A call is already ringing.", "danger");
    const holder = outgoing = { to: friend.id, name: friend.name, kind };
    const stream = await BQCall.media(kind === "video");
    if (outgoing !== holder) return stream?.getTracks().forEach((t) => t.stop());
    if (!stream) { outgoing = null; return; }
    holder.stream = stream;
    if (!send({ type: "call", to: friend.id, kind })) return dropOutgoing();
    holder.silence = window.BQSfx?.ringback();
    ask(friend.name, kind === "video" ? "Video calling…" : "Calling…", [
      choice(HANGUP, "Cancel", () => { if (holder.id) send({ type: "callend", call: holder.id }); dropOutgoing(); }, "btn btn-danger"),
    ]);
    holder.timer = setTimeout(() => {
      if (holder.id) send({ type: "callend", call: holder.id });
      dropOutgoing(`${friend.name} did not answer`);
    }, 30000);
  };
  const dropOutgoing = (message) => {
    if (!outgoing) return;
    clearTimeout(outgoing.timer);
    outgoing.silence?.();
    outgoing.stream?.getTracks().forEach((t) => t.stop());
    outgoing = null;
    dialog.close();
    if (message) BQ.toast(message);
  };

  /* Chosen from a game table: who to call, whether or not they are at the table. */
  const picker = make("dialog", "call-pick card stack");
  picker.setAttribute("aria-label", "Start a call");
  document.body.append(picker);
  picker.addEventListener("click", (e) => { if (e.target === picker) picker.close(); }); // the backdrop
  let joinTable = null;
  const drawPicker = () => {
    const top = make("div", "row between");
    const cross = button("✕", () => picker.close(), "btn btn-ghost");
    cross.setAttribute("aria-label", "Close");
    top.append(make("h2", "", "Start a call"), cross);
    const friends = [...data.friends].sort((a, b) => Number(b.online) - Number(a.online));
    const rows = friends.map((f) => {
      const call = (kind) => () => { picker.close(); placeCall(f, kind); };
      const item = row(f.name, f.online ? "Online" : "Offline",
        icon(PHONE, `Voice call ${f.name}`, call("voice")), icon(CAMERA, `Video call ${f.name}`, call("video")));
      const dot = make("span", `presence-dot${f.online ? " is-online" : ""}`);
      dot.setAttribute("aria-hidden", "true");
      item.querySelector("strong").prepend(dot);
      return item;
    });
    picker.replaceChildren(top,
      button("Join the table call", () => { picker.close(); joinTable?.(); }, "btn btn-primary"),
      make("p", "small muted", "Or call a friend"),
      list(rows, "No friends yet. Add people from the Friends button in the top bar."));
  };
  window.BQSocial = {
    pickCall(join) {
      joinTable = join;
      drawPicker();
      picker.showModal();
      if (socket?.readyState === WebSocket.OPEN) send({ type: "social" }); // fresh presence
    },
  };
  window.addEventListener("popstate", () => picker.close());

  /* One small window for "calling" and "someone is calling you". */
  const dialog = make("dialog", "call-ask card stack");
  dialog.addEventListener("cancel", (e) => e.preventDefault());
  document.body.append(dialog);
  BQCall.draggable(dialog);
  const ask = (name, what, actions) => {
    const buttons = make("div", "call-choices");
    buttons.append(...actions);
    const face = make("span", "call-face", [...name][0]?.toUpperCase() || "?");
    face.setAttribute("aria-hidden", "true");
    dialog.replaceChildren(face, make("h2", "", name), make("p", "muted", what), buttons);
    if (!dialog.open) dialog.showModal();
  };
  /* A round button with its name under it. */
  const choice = (path, label, onClick, className) => {
    const box = make("div", "call-choice");
    box.append(icon(path, label, onClick, className), make("span", "small", label));
    return box;
  };
  const stopRinging = () => {
    if (!ringing) return;
    ringing.silence?.();
    clearTimeout(ringing.timer);
    ringing = null;
    if (!outgoing) dialog.close();
  };
  const ring = (msg) => {
    if (ringing || outgoing) return;
    const holder = ringing = { id: msg.call, name: msg.name };
    ask(msg.name, `Incoming ${msg.kind === "video" ? "video" : "voice"} call`, [
      choice(msg.kind === "video" ? CAMERA : PHONE, "Accept", async () => {
        holder.silence?.();
        const stream = await BQCall.media(msg.kind === "video");
        if (ringing !== holder) return stream?.getTracks().forEach((t) => t.stop());
        if (!stream) return send({ type: "callanswer", call: msg.call, accept: false });
        holder.stream = stream;
        send({ type: "callanswer", call: msg.call, accept: true });
      }, "btn call-accept"),
      choice(HANGUP, "Reject", () => { send({ type: "callanswer", call: msg.call, accept: false }); stopRinging(); }, "btn btn-danger"),
    ]);
    holder.silence = window.BQSfx?.ringtone();
    holder.timer = setTimeout(stopRinging, 35000);
  };

  const callState = ({ call, status }) => {
    if (ringing?.id === call) {
      const { stream, name } = ringing;
      stopRinging();
      /* Only the tab where Accept was pressed has a microphone open, and only it joins. */
      if (status === "answered" && stream) BQCall.direct({ callId: call, name, stream });
      else stream?.getTracks().forEach((t) => t.stop());
    } else if (outgoing?.id === call) {
      if (status === "answered") {
        const { stream, name, timer, silence } = outgoing;
        clearTimeout(timer);
        silence?.();
        outgoing = null;
        dialog.close();
        BQCall.direct({ callId: call, name, stream });
      } else dropOutgoing(status === "declined" ? `${outgoing.name} declined the call` : "The call ended");
    } else if (status !== "answered") BQCall.over(call);
    if (!panel.hidden && tab === "calls") send({ type: "callhistory" });
  };

  /* A green or grey dot before the name, in place of the words. */
  const showPresence = (item, isOnline) => {
    const state = isOnline ? "Online" : "Offline";
    const dot = make("span", `presence-dot${isOnline ? " is-online" : ""}`);
    dot.title = state;
    dot.setAttribute("role", "img");
    dot.setAttribute("aria-label", state);
    item.querySelector("strong").prepend(dot);
    return item;
  };

  const online = () => list(data.online.map((p) => {
    const action = p.relation === "friend" ? [icon(CHAT, `Chat with ${p.name}`, () => openChat(p))]
      : p.relation === "sent" ? [make("span", "badge", "Request sent")]
      : p.relation === "received" ? [button("Accept", () => send({ type: "friendrespond", from: p.id, accept: true }), "btn btn-primary")]
      : [button("Add friend", () => send({ type: "friendrequest", to: p.id }), "btn btn-primary")];
    return showPresence(row(p.name, p.relation === "friend" ? "Friend" : "", ...action), true);
  }), "Nobody else is online right now.");

  const friends = () => {
    const box = make("div", "stack");
    if (data.requests.length) {
      box.append(make("h3", "", "Friend requests"), list(data.requests.map((r) => row(r.name, "Wants to be your friend",
        button("Accept", () => send({ type: "friendrespond", from: r.id, accept: true }), "btn btn-primary"),
        button("Decline", () => send({ type: "friendrespond", from: r.id, accept: false })))), ""));
      box.append(make("h3", "", "Your friends"));
    }
    box.append(list(data.friends.map((f) => {
      const item = row(f.name, f.unread ? `${f.unread} unread` : "",
        icon(CHAT, `Chat with ${f.name}`, () => openChat(f)),
        icon(PHONE, `Voice call ${f.name}`, () => placeCall(f, "voice")),
        icon(CAMERA, `Video call ${f.name}`, () => placeCall(f, "video")),
        invite(f),
        icon(REMOVE, `Remove ${f.name} from friends`, (e) => {
          /* A second press confirms, so one stray click cannot remove a friend. */
          const b = e.currentTarget;
          if (b.classList.contains("btn-danger")) return send({ type: "unfriend", user: f.id });
          b.classList.add("btn-danger");
          BQ.toast(`Press again to remove ${f.name}`, "danger");
          setTimeout(() => b.classList.remove("btn-danger"), 4000);
        }));
      item.classList.add("is-friend");
      return showPresence(item, f.online);
    }), "No friends yet. Add someone from the Online tab."));
    return box;
  };

  /* The chat keeps its own elements, so a presence update never clears what is being typed. */
  const log = make("ul", "social-log");
  log.setAttribute("aria-live", "polite");
  const form = make("form", "social-composer");
  const input = Object.assign(make("input", "input"), { maxLength: 500, autocomplete: "off", placeholder: "Write a message" });
  input.setAttribute("aria-label", "Message");
  form.append(input, make("button", "btn btn-primary", "Send"));
  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (text && chatWith && send({ type: "message", to: chatWith.id, text })) input.value = "";
  });
  const drawLog = () => {
    log.replaceChildren(...lines.map((l) => {
      const item = make("li", l.from === chatWith.id ? "" : "is-mine");
      item.append(make("p", "chat-bubble", l.text), make("time", "small muted", new Date(l.at).toLocaleString([], { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" })));
      return item;
    }));
    if (!lines.length) log.append(make("li", "empty", "No messages yet. Say hello 👋"));
    log.scrollTop = log.scrollHeight;
  };
  let chatBox = null;
  const chat = () => {
    if (chatBox?.dataset.with === String(chatWith.id)) return chatBox;
    chatBox = make("div", "social-chat");
    chatBox.dataset.with = chatWith.id;
    const title = make("div", "row between");
    const f = chatWith;
    const acts = make("div", "row");
    acts.append(icon(PHONE, `Voice call ${f.name}`, () => placeCall(f, "voice")), icon(CAMERA, `Video call ${f.name}`, () => placeCall(f, "video")));
    title.append(button("← Friends", () => open_tab("friends"), "btn btn-ghost"), make("strong", "", f.name), acts);
    input.value = "";
    drawLog();
    chatBox.append(title, log, form);
    return chatBox;
  };

  const when = (at) => new Date(at).toLocaleString([], { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });

  const alerts = () => {
    const box = make("div", "stack");
    const chips = make("div", "row wrap");
    chips.append(...CATEGORIES.map(([id, label]) => {
      const n = id === "all" ? 0 : data.unread[id] || 0;
      const chip = button(n ? `${label} (${n})` : label, () => { category = id; render(); }, "btn chip");
      chip.setAttribute("aria-pressed", String(category === id));
      return chip;
    }));
    const shown = notices.filter((n) => category === "all" || n.category === category);
    box.append(chips, button("Mark as read", () => {
      send({ type: "readnotifications", category: category === "all" ? null : category });
      send({ type: "notifications" });
    }, "btn btn-ghost"), list(shown.map((n) => {
      const actions = [];
      if (n.kind === "request" && data.requests.some((r) => r.id === n.actor)) {
        actions.push(button("Accept", () => { send({ type: "friendrespond", from: n.actor, accept: true }); send({ type: "notifications" }); }, "btn btn-primary"),
          button("Decline", () => { send({ type: "friendrespond", from: n.actor, accept: false }); send({ type: "notifications" }); }));
      } else if (n.category === "game") {
        actions.push(icon(PLAY, "Join this game", () => { send({ type: "join", code: n.ref }); show(false); }, "btn btn-primary"));
      } else if (data.friends.some((f) => f.id === n.actor)) {
        const friend = { id: n.actor, name: n.name };
        if (n.category === "call") actions.push(icon(n.ref === "video" ? CAMERA : PHONE, `Call ${n.name} back`, () => placeCall(friend, n.ref === "video" ? "video" : "voice")));
        else actions.push(icon(CHAT, `Chat with ${n.name}`, () => openChat(friend)));
      }
      const item = row(n.body, when(n.at), ...actions);
      item.classList.toggle("is-unread", !n.read);
      return item;
    }), "Nothing here yet."));
    return box;
  };

  const lasted = (seconds) => seconds == null ? "" : ` · ${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
  const history = () => list(calls.map((c) => {
    const state = { ringing: "Ringing", answered: "In progress", ended: "Answered", declined: "Declined", missed: c.outgoing ? "No answer" : "Missed" }[c.status];
    const again = data.friends.some((f) => f.id === c.other)
      ? [icon(c.kind === "video" ? CAMERA : PHONE, `Call ${c.name} again`, () => placeCall({ id: c.other, name: c.name }, c.kind))] : [];
    const item = row(`${c.outgoing ? "↗" : "↙"} ${c.name}`, `${c.outgoing ? "Outgoing" : "Incoming"} ${c.kind} · ${state}${lasted(c.seconds)} · ${when(c.at)}`, ...again);
    item.classList.toggle("is-unread", !c.outgoing && c.status === "missed");
    return item;
  }), "No calls yet.");

  const counts = () => {
    const set = (selector, n) => document.querySelectorAll(selector).forEach((el) => { el.textContent = n > 99 ? "99+" : n; el.hidden = !n; });
    set("[data-online-count]", data.online.length);
    set("[data-unread-count]", Object.values(data.unread).reduce((a, b) => a + b, 0));
  };

  function render() {
    counts();
    if (panel.hidden) return;
    const waiting = { friends: data.requests.length, alerts: Object.values(data.unread).reduce((a, b) => a + b, 0) };
    tabBar.replaceChildren(...TABS.map(([id, label]) => {
      const b = button(waiting[id] ? `${label} (${waiting[id]})` : label, () => open_tab(id), "btn btn-ghost");
      b.setAttribute("aria-pressed", String(tab === id));
      return b;
    }));
    if (tab === "friends" && chatWith) {
      const box = chat();
      if (body.firstChild !== box) { body.replaceChildren(box); input.focus(); }
      return;
    }
    chatBox = null;
    /* Leave an open game list alone while someone is choosing from it. */
    if (document.activeElement?.tagName === "SELECT" && body.contains(document.activeElement)) return;
    body.replaceChildren({ online, friends, alerts, calls: history }[tab]());
  }

  const handle = (msg) => {
    if (msg.type === "social") { data = msg.data; render(); if (picker.open) drawPicker(); }
    else if (msg.type === "notifications") { notices = msg.items; render(); }
    else if (msg.type === "calls") { calls = msg.items; render(); }
    else if (msg.type === "messages" && chatWith?.id === msg.with) { lines = msg.lines; drawLog(); }
    else if (msg.type === "message" && chatWith?.id === msg.with && !panel.hidden) {
      lines.push(msg.line);
      drawLog();
      if (msg.line.from === msg.with) send({ type: "messages", with: msg.with }); // marks it read
    } else if (msg.type === "notify") {
      const reading = msg.item.category === "chat" && chatWith?.id === msg.item.actor && !panel.hidden;
      if (!reading && !(msg.item.category === "call" && ringing)) {
        BQ.toast(msg.item.body);
        window.BQSfx?.chime();
      }
      if (!panel.hidden && tab === "alerts") send({ type: "notifications" });
    } else if (msg.type === "ring") ring(msg);
    else if (msg.type === "calling") {
      if (!outgoing) return send({ type: "callend", call: msg.call }); // cancelled already
      if (msg.status === "unavailable") return dropOutgoing(`${outgoing.name} is not online. They will see a missed call.`);
      outgoing.id = msg.call;
    } else if (msg.type === "call_state") callState(msg);
    else if (msg.type === "go") BQ.visit(`/play/${msg.match}`);
    else if (msg.type === "error") {
      BQ.toast(msg.message, "danger");
      if (outgoing && !outgoing.id) dropOutgoing();
    }
  };

  /* Names, and notices that start with one, are shown with a capital first letter. */
  const capital = (key, value) => (key === "name" || key === "body") && typeof value === "string"
    ? value.charAt(0).toUpperCase() + value.slice(1) : value;

  const connect = () => {
    socket = new WebSocket(`${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/ws`);
    socket.addEventListener("open", () => {
      delay = 1000;
      send({ type: "status", hidden: hidden() });
      send({ type: "social" });
      showStatus();
    });
    socket.addEventListener("message", (e) => handle(JSON.parse(e.data, capital)));
    socket.addEventListener("close", () => {
      dropOutgoing();
      stopRinging();
      showStatus();
      if (!closed) setTimeout(connect, (delay = Math.min(delay * 2, 15000)));
    });
  };

  document.addEventListener("click", (e) => {
    const opener = e.target.closest("[data-social]");
    if (!opener) return;
    if (!panel.hidden && tab === opener.dataset.social && !chatWith) return show(false);
    document.getElementById("sidebar")?.classList.remove("is-open");
    show(true, opener.dataset.social);
  });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && !dialog.open) show(false); });
  window.addEventListener("beforeunload", () => { closed = true; });
  connect();
})();
