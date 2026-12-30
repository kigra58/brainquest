/* Firecrackers for a win: rockets climb, burst into sparks and fall away. */
(() => {
  const COLOURS = ["#0891ff", "#ff6b00", "#7c3aed", "#e11d74", "#e6a400", "#12a150", "#e5202e"];
  const LAUNCHES = 12, GAP = 0.3, GRAVITY = 260;
  let stop = () => {};

  window.BQFireworks = () => {
    stop();
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return () => {};
    const canvas = document.createElement("canvas");
    canvas.className = "fireworks";
    canvas.setAttribute("aria-hidden", "true");
    document.body.append(canvas);
    /* The top layer keeps the sparks above an open dialog. */
    if (canvas.showPopover) {
      canvas.popover = "manual";
      canvas.showPopover();
    }
    const width = innerWidth, height = innerHeight, ratio = Math.min(devicePixelRatio || 1, 2);
    canvas.width = width * ratio;
    canvas.height = height * ratio;
    const pen = canvas.getContext("2d");
    pen.scale(ratio, ratio);
    pen.lineCap = "round";

    const pick = () => COLOURS[Math.floor(Math.random() * COLOURS.length)];
    const rockets = [], sparks = [];
    const launch = (i) => {
      const x = width * (i ? 0.12 + Math.random() * 0.76 : 0.5);
      const top = height * (0.14 + Math.random() * 0.3);
      rockets.push({ x, y: height, top, speed: (height - top) / 0.55, colour: pick() });
    };
    const explode = ({ x, y, colour }) => {
      const second = pick(), count = width < 600 ? 60 : 95;
      for (let i = 0; i < count; i++) {
        const angle = (i / count) * Math.PI * 2 + Math.random() * 0.2;
        const speed = (i % 3 ? 250 : 130) * (0.6 + Math.random() * 0.5);
        const life = 0.9 + Math.random() * 0.7;
        sparks.push({ x, y, vx: Math.cos(angle) * speed, vy: Math.sin(angle) * speed, life, left: life, colour: i % 3 ? colour : second });
      }
      sparks.push({ x, y, vx: 0, vy: 0, life: 0.18, left: 0.18, colour: "#fff", flash: true });
    };

    let frame, launched = 0, clock = 0, last = performance.now();
    const end = () => {
      cancelAnimationFrame(frame);
      canvas.remove();
    };
    const tick = (now) => {
      const step = Math.min((now - last) / 1000, 0.05);
      last = now;
      clock += step;
      while (launched < LAUNCHES && clock >= launched * GAP) launch(launched++);
      /* Fading what is already drawn, instead of clearing it, leaves a trail. */
      pen.globalCompositeOperation = "destination-out";
      pen.fillStyle = "rgba(0, 0, 0, .18)";
      pen.fillRect(0, 0, width, height);
      pen.globalCompositeOperation = "source-over";
      const line = (fromX, fromY, x, y, colour, thick) => {
        pen.strokeStyle = colour;
        pen.lineWidth = thick;
        pen.beginPath();
        pen.moveTo(fromX, fromY);
        pen.lineTo(x, y);
        pen.stroke();
      };
      for (let i = rockets.length - 1; i >= 0; i--) {
        const r = rockets[i], from = r.y;
        r.y -= r.speed * step;
        line(r.x, from, r.x, r.y, r.colour, 4);
        if (r.y <= r.top) {
          explode(r);
          rockets.splice(i, 1);
        }
      }
      for (let i = sparks.length - 1; i >= 0; i--) {
        const s = sparks[i], x = s.x, y = s.y;
        s.left -= step;
        if (s.left <= 0) { sparks.splice(i, 1); continue; }
        s.vx *= 1 - 1.6 * step;
        s.vy = s.vy * (1 - 1.6 * step) + GRAVITY * step;
        s.x += s.vx * step;
        s.y += s.vy * step;
        pen.globalAlpha = s.left / s.life;
        if (s.flash) {
          pen.fillStyle = s.colour;
          pen.beginPath();
          pen.arc(s.x, s.y, 22, 0, Math.PI * 2);
          pen.fill();
        } else line(x, y, s.x, s.y, s.colour, 3.5);
        pen.globalAlpha = 1;
      }
      if (launched < LAUNCHES || rockets.length || sparks.length) frame = requestAnimationFrame(tick);
      else end();
    };
    frame = requestAnimationFrame(tick);
    stop = end;
    window.BQ?.onLeave?.(end);
    return end;
  };
})();
