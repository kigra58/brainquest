/* Voice and video calls: audio flows directly between players, the server only introduces them. */
window.BQCall = ({ send, matchId, ice, players, me }) => {
  const $ = (s) => document.querySelector(s);
  const peers = new Map();
  let stream = null;
  const signal = (to, data) => send({ type: "signal", match: matchId, to, data });
  const others = () => players().filter((p) => p.id !== me());
  const tiles = $("[data-videos]");
  const status = () => {
    $("[data-call-status]").textContent = !stream ? "Not in a call" : peers.size ? `In a call with ${peers.size}` : "Waiting for others to join the call";
  };
  const tile = (id, label, media, muted) => {
    let box = tiles.querySelector(`[data-peer="${id}"]`);
    if (!box) {
      box = document.createElement("figure");
      box.dataset.peer = id;
      const video = Object.assign(document.createElement("video"), { autoplay: true, playsInline: true, muted });
      box.append(video, Object.assign(document.createElement("figcaption"), { textContent: label }));
      tiles.append(box);
    }
    box.querySelector("video").srcObject = media;
  };
  const drop = (id) => {
    peers.get(id)?.pc.close();
    peers.delete(id);
    tiles.querySelector(`[data-peer="${id}"]`)?.remove();
    status();
  };
  const connect = (id, name) => {
    drop(id);
    const pc = new RTCPeerConnection({ iceServers: ice });
    const peer = { pc, queued: [] };
    peers.set(id, peer);
    stream.getTracks().forEach((t) => pc.addTrack(t, stream));
    pc.onicecandidate = (e) => e.candidate && signal(id, { candidate: e.candidate });
    pc.ontrack = (e) => tile(id, name, e.streams[0], false);
    pc.onconnectionstatechange = () => { if (["failed", "closed"].includes(pc.connectionState)) drop(id); };
    status();
    return peer;
  };
  const flush = async (peer) => { for (const c of peer.queued.splice(0)) await peer.pc.addIceCandidate(c); };

  const receive = async (from, name, data) => {
    if (data.kind === "join") {
      if (!stream) return BQ.toast(`${name} started a call. Press Join call to answer.`);
      const peer = connect(from, name);
      await peer.pc.setLocalDescription(await peer.pc.createOffer());
      signal(from, { description: peer.pc.localDescription });
    } else if (data.kind === "leave") drop(from);
    else if (!stream) return;
    else if (data.description?.type === "offer") {
      const peer = connect(from, name);
      await peer.pc.setRemoteDescription(data.description);
      await flush(peer);
      await peer.pc.setLocalDescription(await peer.pc.createAnswer());
      signal(from, { description: peer.pc.localDescription });
    } else if (data.description?.type === "answer") {
      const peer = peers.get(from);
      if (peer) { await peer.pc.setRemoteDescription(data.description); await flush(peer); }
    } else if (data.candidate) {
      const peer = peers.get(from);
      if (!peer) return;
      if (peer.pc.remoteDescription) await peer.pc.addIceCandidate(data.candidate);
      else peer.queued.push(data.candidate);
    }
  };

  const buttons = () => {
    $("[data-call-join]").hidden = !!stream;
    for (const s of ["[data-call-leave]", "[data-call-mute]"]) $(s).hidden = !stream;
    $("[data-call-camera]").disabled = !!stream;
    status();
  };
  const leave = () => {
    others().forEach((p) => stream && signal(p.id, { kind: "leave" }));
    [...peers.keys()].forEach(drop);
    stream?.getTracks().forEach((t) => t.stop());
    stream = null;
    tiles.replaceChildren();
    buttons();
  };
  $("[data-call-join]").addEventListener("click", async () => {
    if (!navigator.mediaDevices) return BQ.toast("Calls need HTTPS (or localhost).", "danger");
    try {
      stream = await navigator.mediaDevices.getUserMedia({ audio: true, video: $("[data-call-camera]").checked });
    } catch {
      return BQ.toast("The microphone or camera could not be used. Check the browser permission.", "danger");
    }
    tile("me", "You", stream, true);
    buttons();
    others().forEach((p) => signal(p.id, { kind: "join" }));
  });
  $("[data-call-leave]").addEventListener("click", leave);
  $("[data-call-mute]").addEventListener("click", (e) => {
    const track = stream.getAudioTracks()[0];
    track.enabled = !track.enabled;
    e.currentTarget.textContent = track.enabled ? "Mute" : "Unmute";
  });
  window.addEventListener("beforeunload", () => stream && leave(), { signal: BQ.signal });
  /* Leaving the page ends the call; its elements are already gone, so only the media is touched. */
  BQ.onLeave(() => {
    if (!stream) return;
    others().forEach((p) => signal(p.id, { kind: "leave" }));
    peers.forEach(({ pc }) => { pc.onconnectionstatechange = null; pc.close(); });
    peers.clear();
    stream.getTracks().forEach((t) => t.stop());
    stream = null;
  });
  buttons();
  return { receive: (f, n, d) => receive(f, n, d).catch(() => BQ.toast("The call could not connect.", "danger")), count: () => peers.size };
};
