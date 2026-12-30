/* Runs before first paint so a collapsed sidebar does not flash open. */
try {
  if (localStorage.getItem("bq-sidebar") === "collapsed") document.documentElement.dataset.sidebar = "collapsed";
} catch { /* storage blocked */ }
/* "auto" follows the device, so CSS only ever sees "light" or "dark". */
window.bqTheme = (choice) => {
  const system = matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  document.documentElement.dataset.theme = choice === "auto" ? system : choice;
};
try { bqTheme(localStorage.getItem("bq-look") || "dark"); } catch { bqTheme("dark"); }
/* The colour theme is separate from light and dark, so every theme has both. */
window.bqPalette = (name) => { document.documentElement.dataset.palette = name; };
try { bqPalette(localStorage.getItem("bq-palette") || "azure"); } catch { bqPalette("azure"); }
/* Boards are drawn in 3D unless the player chose flat. Set before first paint, like the theme. */
(() => {
  const root = document.documentElement;
  const show = (view) => {
    root.dataset.view = view;
    document.querySelector("[data-view-toggle]")?.setAttribute("aria-pressed", String(view === "3d"));
  };
  let view = "3d";
  try { if (localStorage.getItem("bq-view") === "2d") view = "2d"; } catch { /* storage blocked */ }
  show(view);
  /* The button is not in the page yet when this first runs. */
  document.addEventListener("DOMContentLoaded", () => show(root.dataset.view));
  document.addEventListener("click", (e) => {
    if (!e.target.closest("[data-view-toggle]")) return;
    const next = root.dataset.view === "3d" ? "2d" : "3d";
    try { localStorage.setItem("bq-view", next); } catch { /* storage blocked */ }
    show(next);
  });
})();
