/* "No internet connection" screen. It covers the page while the device is offline. */
(() => {
  const screen = document.createElement("dialog");
  screen.className = "no-net";
  screen.setAttribute("aria-labelledby", "no-net-title");
  screen.innerHTML = `
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 8.5a15 15 0 0 1 20 0M5.5 12.5a10 10 0 0 1 13 0M9 16.200a5 5 0 0 1 6 0M12 20h.01M3 3l18 18"/></svg>
    <h2 id="no-net-title">No internet connection</h2>
    <p class="muted">Check your network. This screen closes on its own when you are back online.</p>
    <div class="row center wrap">
      <button class="btn btn-primary" type="button" data-retry>Try again</button>
      <a class="btn" href="/offline">Play offline</a>
    </div>
    <p class="small muted" role="status" data-result></p>`;
  document.body.append(screen);
  const result = screen.querySelector("[data-result]");
  let lost = false;

  const show = () => {
    lost = true;
    result.textContent = "";
    if (!screen.open) screen.showModal();
  };
  const hide = () => {
    lost = false;
    if (screen.open) screen.close();
  };

  /* Escape must not uncover a page that cannot work yet. */
  screen.addEventListener("cancel", (e) => e.preventDefault());
  screen.addEventListener("close", () => { if (lost) screen.showModal(); });
  screen.querySelector("[data-retry]").addEventListener("click", async () => {
    result.textContent = "Checking…";
    try {
      /* HEAD goes past the service worker's cache, so it only succeeds if the server answers. */
      const response = await fetch("/static/icons/logo.svg", { method: "HEAD", cache: "no-store" });
      if (!response.ok) throw new Error(String(response.status));
      hide();
    } catch {
      result.textContent = "Still not connected.";
    }
  });
  window.addEventListener("offline", show);
  window.addEventListener("online", hide);
  if (!navigator.onLine) show();

  /* Saves the offline games while there is still a connection, so "Play offline" opens. */
  navigator.serviceWorker?.register("/sw.js").catch(() => {});
})();
