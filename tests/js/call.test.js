// Run with: node tests/js/call.test.js
// Six copies of the call script talk through a pretend server and pretend peer connections.
const assert = require("assert");
const fs = require("fs");
const vm = require("vm");
const source = fs.readFileSync(`${__dirname}/../../static/js/mp/call.js`, "utf8");
const later = (run) => setTimeout(run, Math.random() * 5);
const wait = (ms) => new Promise((done) => setTimeout(done, ms));

async function table(size, together) {
  const sockets = new Map(), pcs = [], toasts = [];
  let next = 0;
  const players = Array.from({ length: size }, (_, i) => ({ id: i + 1, name: `p${i + 1}` }));

  const element = () => {
    const found = new Map(), on = {};
    return {
      dataset: {}, checked: false, on,
      append() {}, remove() {}, replaceChildren() {}, setAttribute() {}, matches: () => false,
      addEventListener: (type, run) => { on[type] = run; },
      querySelector: (s) => (s.startsWith("[data-peer") ? null : found.get(s) || found.set(s, element()).get(s)),
      querySelectorAll: () => [],
    };
  };

  const client = (me) => {
    class Socket {
      static OPEN = 1;
      /* Each connection has its own delay, so messages from one player stay in order as on a real socket. */
      constructor() { this.readyState = 1; this.on = {}; this.delay = 1 + Math.floor(Math.random() * 8); later(() => this.on.open()); }
      addEventListener(type, run) { this.on[type] = run; }
      send(text) {
        const message = JSON.parse(text);
        setTimeout(() => {
          if (message.type === "watch") {
            sockets.set(me.id, this); // signals arrive only once the server knows who is watching
            this.deliver({ type: "match", data: { players, yourId: me.id } });
          } else sockets.get(message.to)?.deliver({ type: "signal", from: me.id, name: me.name, data: message.data });
        }, this.delay);
      }
      deliver(message) { setTimeout(() => this.on.message({ data: JSON.stringify(message) }), this.delay); }
      close() {}
    }
    class PeerConnection {
      constructor() { this.owner = me.id; this.closed = false; this.remoteDescription = null; this.localDescription = null; this.state = "stable"; pcs.push(this); }
      addTrack() {}
      close() { this.closed = true; }
      check() { if (this.closed) throw new Error("closed"); }
      async createOffer() { await wait(1); this.check(); return { type: "offer", id: ++next }; }
      async createAnswer() { this.check(); return { type: "answer", id: ++next }; }
      async setLocalDescription(description) {
        this.check();
        this.localDescription = description;
        this.state = description.type === "offer" ? "have-local-offer" : "stable";
        later(() => this.closed || this.onicecandidate({ candidate: { of: description.id } }));
      }
      async setRemoteDescription(description) {
        this.check();
        if ((description.type === "answer") !== (this.state === "have-local-offer")) throw new Error("wrong state");
        this.remoteDescription = description;
        this.state = description.type === "offer" ? "have-remote-offer" : "stable";
      }
      async addIceCandidate(candidate) { if (candidate.of !== this.remoteDescription.id) throw new Error("stale"); }
    }
    const track = { enabled: true, stop() {} };
    const stream = { getTracks: () => [track], getAudioTracks: () => [track], getVideoTracks: () => [] };
    const context = {
      window: { addEventListener() {} },
      document: { createElement: element, body: element() },
      location: { protocol: "http:", host: "test" },
      navigator: { mediaDevices: { getUserMedia: async () => stream } },
      WebSocket: Socket, RTCPeerConnection: PeerConnection,
      BQ: { toast: (text) => toasts.push(text), onLeave() {} },
      setTimeout, clearTimeout,
    };
    vm.runInNewContext(source, context);
    const root = element();
    context.window.BQCall.attach({ matchId: "m", ice: [], root });
    return {
      join: () => root.querySelector("[data-call-join]").on.click(),
      status: () => root.querySelector("[data-call-status]").textContent,
    };
  };

  const clients = players.map(client);
  for (const c of clients) {
    c.join();
    if (!together) await wait(60);
  }
  await wait(600);

  const live = pcs.filter((pc) => !pc.closed);
  for (const { id } of players) assert.strictEqual(live.filter((pc) => pc.owner === id).length, size - 1, `player ${id} connections`);
  for (const pc of live) {
    const other = live.filter((p) => p.localDescription?.id === pc.remoteDescription?.id);
    assert.strictEqual(other.length, 1, "a connection has no other end");
    assert.strictEqual(other[0].remoteDescription.id, pc.localDescription.id, "the two ends disagree");
  }
  for (const c of clients) assert.strictEqual(c.status(), `${size} of ${size} players in the call`);
  assert.deepStrictEqual(toasts, []);
}

(async () => {
  for (const size of [2, 3, 4, 5, 6]) {
    await table(size, false);
    for (let n = 0; n < 5; n++) await table(size, true);
  }
  console.log("calls: all checks passed");
})();
