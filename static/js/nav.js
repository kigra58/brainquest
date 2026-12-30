/* Page changes without a reload: Datastar fetches the new <main>, this file runs what the page needs. */
(() => {
  const PAGES = /^\/((dashboard|games|daily-challenge|progress|achievements|leaderboard|profile|settings|play|login|register|forgot-password)(\/[^/]*)?)?$/;
  const libraries = new Map();
  let cleanups = [], waiting = [], controller = new AbortController();
  let current = null, visit = 0, popping = false, pending = null, active = 0;
  const here = () => location.pathname + location.search;
  let shown = here();

  /* What a page script started, it stops here when the page is replaced. */
  window.BQ.onLeave = (fn) => cleanups.push(fn);
  window.BQ.ready = (fn) => waiting.push(fn);
  Object.defineProperty(window.BQ, "signal", { get: () => controller.signal });
  window.BQ.visit = (url) => {
    const link = Object.assign(document.createElement("a"), { href: url });
    document.body.append(link);
    link.click();
    link.remove();
  };

  const leave = () => {
    controller.abort();
    controller = new AbortController();
    cleanups.reverse().forEach((fn) => { try { fn(); } catch (error) { console.error(error); } });
    cleanups = [];
    waiting = [];
  };

  const load = (src) => new Promise((resolve, reject) => {
    const script = Object.assign(document.createElement("script"), { src, async: false });
    script.onload = () => { script.remove(); resolve(); };
    script.onerror = () => { script.remove(); libraries.delete(src); reject(new Error(src)); };
    document.head.append(script);
  });

  const markActive = () => {
    document.querySelectorAll("#sidebar a.nav-link").forEach((link) => {
      /* A game table has its own address under /play, and belongs to "Play with friends". */
      const path = link.getAttribute("href").replace(/^\/play\/friends$/, "/play");
      link.classList.toggle("is-active", location.pathname === path || location.pathname.startsWith(`${path}/`));
    });
    const play = document.querySelector("#sidebar .nav-group");
    if (play && /^\/play(\/|$)/.test(location.pathname)) play.open = true;
    document.getElementById("sidebar")?.classList.remove("is-open");
    document.querySelector("[data-menu]")?.setAttribute("aria-expanded", "false");
  };

  const arrived = async () => {
    const main = document.getElementById("main");
    if (!main || main === current) return;
    const first = !current;
    const mine = ++visit;
    current = main;
    pending = null;
    if (!first) {
      leave();
      if (main.dataset.title) document.title = main.dataset.title;
      const path = main.dataset.path;
      if (path && path !== here()) history[popping ? "replaceState" : "pushState"]({}, "", path);
      shown = here();
      markActive();
      window.scrollTo(0, 0);
    }
    /* The top bar outlives page changes, so a page heading is moved in and cleared on each visit. */
    document.querySelector("[data-topbar-title]")?.replaceChildren(...(main.querySelector("[data-page-head]")?.children ?? []));
    window.BQMotion?.(main);
    try {
      /* data-lib defines something and loads once; data-run sets up this page and runs every visit. */
      for (const tag of main.querySelectorAll("template[data-lib], template[data-run]")) {
        const { lib, run } = tag.dataset;
        if (lib && !libraries.has(lib)) libraries.set(lib, load(lib));
        await (lib ? libraries.get(lib) : load(run));
        if (mine !== visit) return;
      }
      waiting.splice(0).forEach((fn) => fn());
    } catch {
      window.BQ.toast("Part of this page did not load. Reload and try again.", "danger");
    }
  };

  window.BQNav = {
    url: "",
    options: { openWhenHidden: true, retry: "never" },
    arrived,
    /* True when a click should be handled here instead of by the browser. */
    link(evt) {
      if (evt.defaultPrevented || evt.button || evt.metaKey || evt.ctrlKey || evt.shiftKey || evt.altKey) return false;
      const link = evt.target.closest("a[href]");
      if (!link || link.target || link.hasAttribute("download")) return false;
      const url = new URL(link.href, location.href);
      if (url.origin !== location.origin || !PAGES.test(url.pathname)) return false;
      if (url.hash && url.pathname === location.pathname) return false;
      evt.preventDefault();
      popping = false;
      this.url = pending = url.pathname + url.search;
      return true;
    },
    /* Back and forward buttons. Jumps within a page are left alone. */
    back() {
      if (here() === shown) return false;
      popping = true;
      this.url = pending = here();
      return true;
    },
  };

  /* Anything that could not be swapped in (an error page, a lost connection) gets a normal load. */
  document.addEventListener("datastar-fetch", ({ detail }) => {
    if (detail.type === "started") active++;
    else if (detail.type === "error") location.assign(window.BQNav.url);
    else if (detail.type === "finished" && --active === 0 && pending) location.assign(pending);
  });

  arrived();
})();
