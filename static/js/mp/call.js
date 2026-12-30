/* Voice and video calls: audio flows directly between players, the server only introduces them.
   A call outlives the table page. It has its own socket, and while the player is elsewhere in the
   app the videos sit in a small dock in the corner. */
window.BQCall = (() => {
  const svg = (body, extra = "") => `<svg class="call-icon ${extra}" viewBox="0 0 24 24" aria-hidden="true">${body}</svg>`;
  const EXPAND = svg('<path d="M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5"/>', "v-expand") + svg('<path d="M9 4v5H4M20 9h-5V4M15 20v-5h5M4 15h5v5"/>', "v-shrink");
  const make = (tag, props) => Object.assign(document.createElement(tag), props);
  const label = (button, text) => { button.title = text; button.setAttribute("aria-label", text); };

  const tiles = make("div", { className: "videos" });
  let call = null; // the running call
  let page = null; // the table page on screen, if any
  let dock = null;
  let joining = false;

  const mine = () => !!call && page?.matchId === call.matchId;

  const tile = (id, name, media, muted) => {
    let box = tiles.querySelector(`[data-peer="${id}"]`);
    if (!box) {
      box = make("figure", {});
      box.dataset.peer = id;
      const video = make("video", { autoplay: true, playsInline: true, muted });
      const size = make("button", { type: "button", className: "video-size", innerHTML: EXPAND });
      label(size, "Expand video");
      size.addEventListener("click", () => {
        if (box.matches("[popover]")) return box.hidePopover();
        box.popover = "auto"; // the top layer, so no card or sidebar can clip it
        box.showPopover();
        label(size, "Restore video size");
      });
      /* Also runs when Escape or a click outside closes it. */
      box.addEventListener("toggle", (e) => {
        if (e.newState !== "closed") return;
        box.removeAttribute("popover");
        label(size, "Expand video");
        video.play().catch(() => {});
      });
      box.append(video, make("figcaption", { textContent: name }), size);
      tiles.append(box);
    }
    box.querySelector("video").srcObject = media;
    box.querySelector(".video-size").hidden = !media.getVideoTracks().length;
  };

  const makeDock = () => {
    const box = make("aside", { className: "call-dock card stack", hidden: true });
    box.setAttribute("aria-label", "Call in progress");
    box.innerHTML = `<div class="row between"><a class="btn btn-ghost" data-back>Back to game</a><div class="row">
      <button class="btn call-btn" type="button" data-mute aria-pressed="false">${svg('<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3M8 21h8"/>', "mic-on")}${svg('<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3M8 21h8M3 3l18 18"/>', "mic-off")}</button>
      <button class="btn btn-danger call-btn" type="button" data-end aria-label="Leave call" title="Leave call">${svg('<path d="M3 15.5c-.6-.6-.6-3 1-4.3C6.2 9.4 9 8.5 12 8.5s5.8.9 8 2.7c1.6 1.3 1.6 3.7 1 4.3l-1.5 1.5-4-1.5v-2.8a12 12 0 0 0-7 0v2.8l-4 1.5z"/>')}</button>
    </div></div>`;
    box.querySelector("[data-mute]").addEventListener("click", () => toggleMute());
    box.querySelector("[data-end]").addEventListener("click", () => end());
    document.body.append(box);
    return box;
  };

  /* Puts the videos and controls wherever the player is now. */
  const paint = () => {
    const here = mine();
    const muted = !!call && !call.stream.getAudioTracks()[0].enabled;
    const home = here ? page.slot : call ? (dock ||= makeDock()) : null;
    if (home && tiles.parentNode !== home) {
      home.append(tiles);
      tiles.querySelectorAll("video").forEach((v) => v.play().catch(() => {})); // moving can pause them
    }
    if (dock) {
      dock.hidden = !call || here;
      if (call) {
        dock.querySelector("[data-back]").href = `/play/${call.matchId}`;
        const mute = dock.querySelector("[data-mute]");
        mute.setAttribute("aria-pressed", muted);
        label(mute, muted ? "Unmute" : "Mute");
      }
    }
    if (!page) return;
    const $ = (s) => page.root.querySelector(s);
    $("[data-call-status]").textContent = !here ? "Not in a call" : call.peers.size ? `${call.peers.size + 1} of ${Math.max(call.players.length, call.peers.size + 1)} players in the call` : "Waiting for others to join the call";
    $("[data-call-join]").hidden = here;
    for (const s of ["[data-call-leave]", "[data-call-mute]"]) $(s).hidden = !here;
    $("[data-call-mute]").setAttribute("aria-pressed", here && muted);
    label($("[data-call-mute]"), here && muted ? "Unmute" : "Mute");
    $("[data-call-camera]").disabled = here;
  };

  const toggleMute = () => {
    const track = call.stream.getAudioTracks()[0];
    track.enabled = !track.enabled;
    paint();
  };

  const signal = (to, data) => call?.send({ type: "signal", match: call.matchId, to, data });

  const drop = (id) => {
    call.peers.get(id)?.pc.close();
    call.peers.delete(id);
    tiles.querySelector(`[data-peer="${id}"]`)?.remove();
    paint();
  };

  const connect = (id, name) => {
    drop(id);
    const current = call;
    const pc = new RTCPeerConnection({ iceServers: current.ice });
    const peer = { pc, queued: [] };
    current.peers.set(id, peer);
    current.stream.getTracks().forEach((t) => pc.addTrack(t, current.stream));
    pc.onicecandidate = (e) => e.candidate && signal(id, { candidate: e.candidate });
    pc.ontrack = (e) => tile(id, name, e.streams[0], false);
    pc.onconnectionstatechange = () => { if (call === current && ["failed", "closed"].includes(pc.connectionState)) drop(id); };
    paint();
    return peer;
  };

  /* A candidate left over from a replaced connection is refused, which is harmless. */
  const addCandidate = (peer, candidate) => peer.pc.addIceCandidate(candidate).catch(() => {});
  const flush = async (peer) => { for (const c of peer.queued.splice(0)) await addCandidate(peer, c); };

  const receive = async (from, name, data) => {
    if (data.kind === "join") {
      const current = call, peer = connect(from, name);
      peer.offering = true;
      try {
        await peer.pc.setLocalDescription(await peer.pc.createOffer());
      } catch (error) {
        if (current.peers.get(from) === peer) throw error;
        return; // replaced while the offer was being made
      }
      signal(from, { description: peer.pc.localDescription });
    } else if (data.kind === "leave") drop(from);
    else if (data.description?.type === "offer") {
      /* Both pressed Join at once, so both are offering. The lower player id keeps its offer. */
      if (call.peers.get(from)?.offering && call.me < from) return;
      const peer = connect(from, name);
      await peer.pc.setRemoteDescription(data.description);
      await flush(peer);
      await peer.pc.setLocalDescription(await peer.pc.createAnswer());
      signal(from, { description: peer.pc.localDescription });
    } else if (data.description?.type === "answer") {
      const peer = call.peers.get(from);
      if (peer) { peer.offering = false; await peer.pc.setRemoteDescription(data.description); await flush(peer); }
    } else if (data.candidate) {
      const peer = call.peers.get(from);
      if (!peer) return;
      if (peer.pc.remoteDescription) await addCandidate(peer, data.candidate);
      else peer.queued.push(data.candidate);
    }
  };

  const end = () => {
    if (!call) return;
    const done = call;
    done.players.forEach((p) => p.id !== done.me && signal(p.id, { kind: "leave" }));
    call = null;
    clearTimeout(done.retry);
    done.socket.close();
    done.peers.forEach(({ pc }) => { pc.onconnectionstatechange = null; pc.close(); });
    done.stream.getTracks().forEach((t) => t.stop());
    tiles.replaceChildren();
    tiles.remove();
    paint();
  };

  /* The call listens on its own socket, so changing page does not cut it off from the table. */
  const open = (current) => {
    const socket = current.socket = new WebSocket(`${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/ws`);
    socket.addEventListener("open", () => current.send({ type: "watch", match: current.matchId }));
    socket.addEventListener("message", (e) => {
      if (call !== current) return;
      const msg = JSON.parse(e.data);
      if (msg.type === "match") {
        current.players = msg.data.players;
        current.me = msg.data.yourId;
        if (!current.announced) {
          current.announced = true;
          current.players.forEach((p) => p.id !== current.me && signal(p.id, { kind: "join" }));
        }
      } else if (msg.type === "signal") receive(msg.from, msg.name, msg.data).catch(() => BQ.toast("The call could not connect.", "danger"));
      else if (msg.type === "gone") end();
    });
    socket.addEventListener("close", () => { if (call === current) current.retry = setTimeout(() => open(current), 2000); });
  };

  const start = async ({ matchId, ice, root }) => {
    if (joining) return;
    if (!navigator.mediaDevices) return BQ.toast("Calls need HTTPS (or localhost).", "danger");
    joining = true;
    let stream;
    try {
      stream = await navigator.mediaDevices.getUserMedia({ audio: true, video: root.querySelector("[data-call-camera]").checked && { width: { ideal: 480 }, height: { ideal: 360 }, frameRate: { ideal: 24 } } });
    } catch {
      return BQ.toast("The microphone or camera could not be used. Check the browser permission.", "danger");
    } finally {
      joining = false;
    }
    end(); // a call at another table
    call = { matchId, ice, stream, peers: new Map(), players: [], me: null, announced: false };
    call.send = (message) => { if (call && call.socket.readyState === WebSocket.OPEN) call.socket.send(JSON.stringify(message)); };
    tile("me", "You", stream, true);
    open(call);
    paint();
  };

  window.addEventListener("beforeunload", () => end());

  return {
    /* Called by the table page each time it is shown. */
    attach({ matchId, ice, root }) {
      const here = page = { matchId, ice, root, slot: root.querySelector("[data-videos]") };
      root.querySelector("[data-call-join]").addEventListener("click", () => start(here));
      root.querySelector("[data-call-leave]").addEventListener("click", end);
      root.querySelector("[data-call-mute]").addEventListener("click", toggleMute);
      paint();
      BQ.onLeave(() => { if (page === here) page = null; paint(); });
    },
    /* The page socket also hears call setup; it only matters before this player has joined. */
    heard(name, data) {
      if (!mine() && data.kind === "join") BQ.toast(`${name} joined the call. Press Join call to talk.`);
    },
  };
})();
