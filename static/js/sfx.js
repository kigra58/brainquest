/* Game sounds, synthesised in the browser so they work offline and need no audio files.
   Every game has its own instrument and its own winning tune. */
(() => {
  /* A voice is a tone (wave, pitch, length, pitch bend) and, for physical pieces, a burst of noise.
     `tune` is the winning melody in semitones above the pitch. */
  const VOICES = {
    /* Board games: wood, stone and plastic pieces. */
    chess: { wave: "sine", pitch: 190, length: 0.09, bend: 0.55, noise: [900, 0.03], tune: [0, 7, 12, 19] },
    checkers: { wave: "triangle", pitch: 150, length: 0.07, bend: 0.7, noise: [1500, 0.025], twice: 0.06, tune: [0, 5, 9, 12, 17] },
    reversi: { wave: "sine", pitch: 420, length: 0.14, bend: 2.1, noise: [2600, 0.05], tune: [0, 4, 7, 11, 14] },
    gomoku: { wave: "square", pitch: 640, length: 0.035, bend: 0.8, noise: [4200, 0.02], tune: [0, 2, 4, 7, 9, 12] },
    four: { wave: "sine", pitch: 880, length: 0.22, bend: 0.25, tune: [0, 3, 7, 10, 15] },
    tictactoe: { wave: "sawtooth", pitch: 300, length: 0.06, bend: 1.4, noise: [3200, 0.09], tune: [7, 4, 0, 12] },
    dots: { wave: "triangle", pitch: 520, length: 0.1, bend: 1.8, tune: [0, 12, 7, 19, 24] },
    ludo: { wave: "triangle", pitch: 330, length: 0.08, bend: 1.5, noise: [2000, 0.02], tune: [0, 0, 7, 12, 7, 12] },
    /* Logic puzzles: bells and plucks. */
    "crown-grid": { wave: "sine", pitch: 988, length: 0.35, bend: 1, ring: 2.76, tune: [0, 4, 7, 12, 16] },
    "sol-luna": { wave: "sine", pitch: 523, length: 0.25, bend: 1, ring: 1.5, tune: [0, 7, 14, 12] },
    sixfold: { wave: "triangle", pitch: 392, length: 0.18, bend: 0.98, ring: 3, tune: [0, 2, 4, 5, 7, 12] },
    quiltwork: { wave: "sine", pitch: 240, length: 0.12, bend: 2.6, tune: [0, 9, 5, 14, 17] },
    trailline: { wave: "sine", pitch: 350, length: 0.16, bend: 1.33, tune: [0, 2, 5, 7, 10, 12, 17] },
    /* Word games: mallets, keys and strings. */
    "word-rungs": { wave: "sine", pitch: 587, length: 0.16, bend: 1, ring: 4, tune: [0, 2, 4, 7, 9, 14] },
    "letter-trail": { wave: "square", pitch: 1250, length: 0.025, bend: 0.5, noise: [5200, 0.015], tune: [-12, -8, -5, 0] },
    "common-thread": { wave: "sawtooth", pitch: 262, length: 0.3, bend: 1, ring: 2, tune: [0, 7, 12, 16, 19, 24] },
    /* Number game: arcade blips. */
    sumbreak: { wave: "square", pitch: 440, length: 0.07, bend: 2, tune: [0, 12, 0, 12, 19] },
  };
  const KEY = "bq-sound";
  const read = () => { try { return localStorage.getItem(KEY) !== "off"; } catch { return true; } };
  let on = typeof localStorage === "undefined" ? true : read();
  let audio, hiss;

  const context = () => {
    const Context = window.AudioContext || window.webkitAudioContext;
    if (!Context) return null;
    audio ||= new Context();
    if (audio.state === "suspended") audio.resume().catch(() => {});
    return audio;
  };

  const fade = (node, at, length, loudness) => {
    const gain = audio.createGain();
    gain.gain.setValueAtTime(loudness, at);
    gain.gain.exponentialRampToValueAtTime(0.0001, at + length);
    node.connect(gain).connect(audio.destination);
    node.start(at);
    node.stop(at + length + 0.02);
  };
  const tone = (voice, pitch, at, length = voice.length, loudness = 0.12, bend = voice.bend) => {
    const quiet = voice.wave === "square" || voice.wave === "sawtooth" ? 0.5 : 1;
    for (const [ratio, part] of voice.ring ? [[1, 1], [voice.ring, 0.25]] : [[1, 1]]) {
      const osc = audio.createOscillator();
      osc.type = voice.wave;
      osc.frequency.setValueAtTime(pitch * ratio, at);
      osc.frequency.exponentialRampToValueAtTime(pitch * ratio * bend, at + length);
      fade(osc, at, length, loudness * quiet * part);
    }
  };
  const noise = (pitch, at, length, loudness = 0.2) => {
    if (!hiss) {
      hiss = audio.createBuffer(1, audio.sampleRate, audio.sampleRate);
      const data = hiss.getChannelData(0);
      for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
    }
    const source = audio.createBufferSource(), filter = audio.createBiquadFilter();
    source.buffer = hiss;
    filter.type = "bandpass";
    filter.frequency.value = pitch;
    source.connect(filter);
    const gain = audio.createGain();
    gain.gain.setValueAtTime(loudness, at);
    gain.gain.exponentialRampToValueAtTime(0.0001, at + length);
    filter.connect(gain).connect(audio.destination);
    source.start(at, Math.random() * 0.5);
    source.stop(at + length + 0.02);
  };

  const step = (semitones) => 2 ** (semitones / 12);
  const knock = (voice, at, pitch = voice.pitch, loudness) => {
    tone(voice, pitch, at, voice.length, loudness);
    if (voice.noise) noise(voice.noise[0], at, voice.noise[1]);
  };
  const EVENTS = {
    select: (v, t) => tone(v, v.pitch * step(7), t, v.length * 0.6, 0.06),
    move: (v, t) => { knock(v, t); if (v.twice) knock(v, t + v.twice); },
    capture: (v, t) => { knock(v, t, v.pitch * step(-7), 0.16); noise(700, t + 0.04, 0.16, 0.25); knock(v, t + 0.11, v.pitch * step(-12)); },
    score: (v, t) => [0, 7, 12].forEach((n, i) => tone(v, v.pitch * step(n), t + i * 0.07, v.length)),
    check: (v, t) => [12, 11].forEach((n, i) => tone(v, v.pitch * step(n), t + i * 0.13, 0.12, 0.16, 1)),
    /* A die rattling in the hand, then landing. */
    roll: (v, t) => { for (let i = 0; i < 6; i++) noise(1800 + Math.random() * 2400, t + i * 0.055, 0.03, 0.22); knock(v, t + 0.36); },
    hint: (v, t) => [12, 19].forEach((n, i) => tone(v, v.pitch * step(n), t + i * 0.1, 0.2, 0.07, 1)),
    bad: (v, t) => [-5, -6].forEach((n, i) => tone(v, (v.pitch / 2) * step(n), t + i * 0.12, 0.16, 0.16, 0.85)),
    win: (v, t) => v.tune.forEach((n, i) => tone(v, v.pitch * step(n), t + i * 0.11, i === v.tune.length - 1 ? 0.5 : 0.16, 0.13, 1)),
    lose: (v, t) => [...v.tune].sort((a, b) => b - a).slice(0, 4).forEach((n, i) => tone(v, (v.pitch / 2) * step(n), t + i * 0.18, 0.28, 0.13, 0.94)),
  };

  const play = (game, event, delay = 0) => {
    const voice = VOICES[game];
    if (!on || !voice || !EVENTS[event] || !context()) return;
    EVENTS[event](voice, audio.currentTime + 0.01 + delay);
  };

  /* What just happened between two positions of a turn based game. `seat` is the viewer's. */
  const pieces = (s) => (s.board ? [...s.board].filter((p) => p !== ".").length : 0);
  const boxes = (s) => (s.boxes ? s.boxes.filter(Boolean).length : 0);
  const turnEvent = (before, state, seat) => {
    if (!before || JSON.stringify(before) === JSON.stringify(state)) return null;
    if (before.winner === null && state.winner !== null && state.winner !== undefined) {
      /* A Ludo win is celebrated for the whole table. */
      return state.tokens || state.winner === -1 || state.winner === seat || seat === undefined ? "win" : "lose";
    }
    if (state.tokens) {
      const home = state.tokens.length > 4 ? 82 : 56;
      if (state.note === "Captured a token!") return "capture";
      if (state.tokens.some((t, o) => t.some((p, i) => p === home && before.tokens[o]?.[i] !== home))) return "score";
      return /^(Rolled|Three)/.test(state.note) ? "roll" : "move";
    }
    if (pieces(state) < pieces(before)) return "capture";
    if (boxes(state) > boxes(before)) return "score";
    return state.check ? "check" : "move";
  };

  /* The ring of an incoming call, repeated until the returned function is called.
     Muting game sounds does not silence it. */
  const ringtone = () => {
    if (!context()) return () => {};
    const out = audio.createGain();
    out.connect(audio.destination);
    const burst = () => {
      /* Nothing is queued while the browser still blocks sound, so it cannot pile up. */
      if (audio.state !== "running") return;
      const now = audio.currentTime + 0.02;
      [0, 4, 7, 0, 4, 7].forEach((semitones, i) => {
        const at = now + i * 0.14 + (i > 2 ? 0.2 : 0);
        const osc = audio.createOscillator(), gain = audio.createGain();
        osc.frequency.value = 660 * step(semitones);
        gain.gain.setValueAtTime(0.0001, at);
        gain.gain.exponentialRampToValueAtTime(0.25, at + 0.02);
        gain.gain.exponentialRampToValueAtTime(0.0001, at + 0.28);
        osc.connect(gain).connect(out);
        osc.start(at);
        osc.stop(at + 0.3);
      });
    };
    burst();
    const timer = setInterval(burst, 2200);
    return () => { clearInterval(timer); out.disconnect(); };
  };

  /* What the caller hears while the other phone rings: a long two-tone purr, then a pause.
     Returns the function that stops it. */
  const ringback = () => {
    if (!context()) return () => {};
    const out = audio.createGain();
    out.connect(audio.destination);
    const purr = () => {
      if (audio.state !== "running") return;
      const now = audio.currentTime + 0.02;
      for (const pitch of [440, 480]) {
        const osc = audio.createOscillator(), gain = audio.createGain();
        osc.frequency.value = pitch;
        gain.gain.setValueAtTime(0.0001, now);
        gain.gain.exponentialRampToValueAtTime(0.1, now + 0.05);
        gain.gain.setValueAtTime(0.1, now + 1.5);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + 1.6);
        osc.connect(gain).connect(out);
        osc.start(now);
        osc.stop(now + 1.65);
      }
    };
    purr();
    const timer = setInterval(purr, 3500);
    return () => { clearInterval(timer); out.disconnect(); };
  };

  /* A soft two-note chime for a new notification. The mute button silences it. */
  const chime = () => {
    if (!on || !context() || audio.state !== "running") return;
    const bell = { wave: "sine", pitch: 880, length: 0.35, bend: 1, ring: 2 };
    const now = audio.currentTime + 0.01;
    tone(bell, 880, now, 0.18, 0.14);
    tone(bell, 1318.5, now + 0.12, 0.35, 0.14);
  };

  const api = { play, turnEvent, ringtone, ringback, chime, voices: VOICES };
  if (typeof module !== "undefined") {
    module.exports = api;
    return;
  }
  window.BQSfx = api;

  const label = () => document.querySelectorAll("[data-sound]").forEach((button) => {
    button.setAttribute("aria-pressed", String(!on));
    button.title = on ? "Mute game sounds" : "Turn game sounds on";
    button.setAttribute("aria-label", button.title);
  });
  document.addEventListener("click", (event) => {
    if (!event.target.closest("[data-sound]")) return;
    on = !on;
    try { localStorage.setItem(KEY, on ? "on" : "off"); } catch { /* storage blocked */ }
    label();
  });
  /* Browsers only allow sound after the player has touched the page. */
  document.addEventListener("pointerdown", () => context(), { once: true });
  label();
})();
