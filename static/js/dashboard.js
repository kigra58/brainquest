/* Grow the weekly chart bars in after load. */
document.querySelectorAll(".bar-track span").forEach((bar) => {
  const height = bar.style.height;
  bar.style.height = "0";
  requestAnimationFrame(() => requestAnimationFrame(() => { bar.style.height = height; }));
});
