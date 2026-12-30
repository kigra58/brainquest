/* Shared behaviour: theme, mobile menu, toasts and the JSON client. */
(() => {
  const root = document.documentElement;
  const themes = ["dark", "light", "auto"];
  const read = () => { try { return localStorage.getItem("bq-look") || "dark"; } catch { return "dark"; } };
  const apply = (theme) => {
    bqTheme(theme);
    const button = document.querySelector("[data-theme-toggle]");
    if (button) {
      button.dataset.choice = theme;
      button.title = `Theme: ${theme}`;
      button.setAttribute("aria-label", button.title);
    }
    const radio = document.querySelector(`input[name="theme"][value="${theme}"]`);
    if (radio) radio.checked = true;
  };
  const choose = (theme) => {
    try { localStorage.setItem("bq-look", theme); } catch { /* storage blocked */ }
    apply(theme);
  };
  /* The colour theme. An unknown stored name falls back to the default. */
  const palettes = ["azure", "rose", "magenta", "cyan"];
  const readPalette = () => {
    try { const name = localStorage.getItem("bq-palette"); return palettes.includes(name) ? name : "azure"; } catch { return "azure"; }
  };
  const applyPalette = (name) => {
    bqPalette(name);
    const radio = document.querySelector(`input[name="palette"][value="${name}"]`);
    if (radio) radio.checked = true;
  };
  document.addEventListener("change", (e) => {
    if (!e.target.matches('input[name="palette"]')) return;
    try { localStorage.setItem("bq-palette", e.target.value); } catch { /* storage blocked */ }
    applyPalette(e.target.value);
  });
  /* A change made in another tab shows up here too. */
  addEventListener("storage", (e) => { if (e.key === "bq-palette") applyPalette(readPalette()); });

  apply(read());
  applyPalette(readPalette());
  matchMedia("(prefers-color-scheme: light)").addEventListener("change", () => apply(read()));
  document.querySelector("[data-theme-toggle]")?.addEventListener("click", () => {
    choose(themes[(themes.indexOf(read()) + 1) % themes.length]);
  });
  /* The settings page offers the same choice as radio cards. */
  document.addEventListener("change", (e) => {
    if (e.target.matches('input[name="theme"]')) choose(e.target.value);
  });

  const collapse = document.querySelector("[data-collapse]");
  const showSidebar = () => {
    const collapsed = root.dataset.sidebar === "collapsed";
    const label = collapsed ? "Expand sidebar" : "Collapse sidebar";
    collapse.setAttribute("aria-expanded", String(!collapsed));
    collapse.setAttribute("aria-label", label);
    collapse.title = label;
  };
  if (collapse) {
    showSidebar();
    collapse.addEventListener("click", () => {
      const collapsed = root.dataset.sidebar !== "collapsed";
      if (collapsed) root.dataset.sidebar = "collapsed"; else delete root.dataset.sidebar;
      try { localStorage.setItem("bq-sidebar", collapsed ? "collapsed" : "open"); } catch { /* storage blocked */ }
      showSidebar();
    });
  }

  const menu = document.querySelector("[data-menu]");
  menu?.addEventListener("click", () => {
    const open = document.getElementById("sidebar").classList.toggle("is-open");
    menu.setAttribute("aria-expanded", String(open));
  });
  /* The phone menu also closes on a tap outside it or on Escape. */
  const closeMenu = () => {
    document.getElementById("sidebar")?.classList.remove("is-open");
    menu?.setAttribute("aria-expanded", "false");
  };
  /* While the menu is open, a tap outside only closes it and does not press what lies behind. */
  document.addEventListener("click", (e) => {
    if (!document.querySelector("#sidebar.is-open") || e.target.closest("#sidebar, [data-menu]")) return;
    e.preventDefault();
    e.stopPropagation();
    closeMenu();
  }, true);
  document.addEventListener("keydown", (e) => { if (e.key === "Escape") closeMenu(); });

  const toast = (message, kind = "info") => {
    const el = document.createElement("div");
    el.className = `toast toast-${kind}`;
    el.textContent = message;
    document.getElementById("toasts").append(el);
    setTimeout(() => el.remove(), 4500);
  };

  const api = async (url, body, extra = {}) => {
    let response;
    try {
      response = await fetch(url, {
        method: body ? "POST" : "GET",
        headers: {
          "content-type": "application/json",
          "x-csrf-token": document.querySelector('meta[name="csrf-token"]').content,
        },
        body: body ? JSON.stringify(body) : undefined,
        credentials: "same-origin",
        ...extra,
      });
    } catch {
      throw new Error("Network problem. Check your connection and try again.");
    }
    const json = await response.json().catch(() => null);
    if (!json?.ok) {
      const error = new Error(json?.error?.message || "Request failed. Reload the page and try again.");
      error.status = response.status;
      throw error;
    }
    return json.data;
  };

  window.BQ = { api, toast, syncTheme: () => { apply(read()); applyPalette(readPalette()); }, renderers: {}, register(slug, factory) { this.renderers[slug] = factory; } };
})();
