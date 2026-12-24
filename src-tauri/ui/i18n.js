// Rust calls translate() with the texts of the current language (lang.rs).
let texts = {};
function translate(language, all) {
  texts = all;
  document.documentElement.lang = language;
  for (const element of document.querySelectorAll("[data-t]")) element.textContent = texts[element.dataset.t];
  for (const element of document.querySelectorAll("[data-label]")) element.ariaLabel = texts[element.dataset.label];
  for (const element of document.querySelectorAll("[data-title]")) element.title = element.ariaLabel = texts[element.dataset.title];
}
