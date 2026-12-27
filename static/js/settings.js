/* Progressive extras: the forms work without this script. */
(() => {
  window.BQ.syncTheme();
  const reveal = document.querySelector("[data-reveal]");
  const confirm = document.querySelector("[data-confirm]");
  const next = document.querySelector('input[name="new_password"]');
  const inputs = [...reveal.form.querySelectorAll('input[type="password"]')];
  reveal.addEventListener("change", () => {
    inputs.forEach((input) => { input.type = reveal.checked ? "text" : "password"; });
  });
  const match = () => confirm.setCustomValidity(confirm.value === next.value ? "" : "The new passwords do not match");
  confirm.addEventListener("input", match);
  next.addEventListener("input", match);

  const detect = document.querySelector("[data-detect]");
  const select = document.querySelector('select[name="timezone"]');
  const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  if (detect && [...select.options].some((o) => o.value === zone) && select.value !== zone) {
    detect.hidden = false;
    detect.addEventListener("click", () => { select.value = zone; detect.hidden = true; });
  }
})();
