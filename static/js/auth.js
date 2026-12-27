/* Pre-fill the visitor's timezone on sign up; the server validates it. */
(() => {
  const field = document.querySelector("[data-timezone]");
  if (field) field.value = Intl.DateTimeFormat().resolvedOptions().timeZone || "";
})();
