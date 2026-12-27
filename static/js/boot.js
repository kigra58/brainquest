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
