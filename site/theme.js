// Runs before the page is drawn, so a saved choice never flashes the wrong colours.
(() => {
  const root = document.documentElement;
  try { if (localStorage.getItem('dot-theme') === 'dark') root.dataset.theme = 'dark'; } catch { /* storage is off */ }
  addEventListener('DOMContentLoaded', () => {
    const b = document.querySelector('#theme');
    const label = () => { b.textContent = root.dataset.theme === 'dark' ? 'Light' : 'Dark'; b.setAttribute('aria-label', `Switch to ${b.textContent.toLowerCase()} colours`); };
    b.onclick = () => {
      root.dataset.theme = root.dataset.theme === 'dark' ? 'light' : 'dark'; label();
      dispatchEvent(new Event('themechange'));
      try { localStorage.setItem('dot-theme', root.dataset.theme); } catch { /* storage is off: the choice lasts for this visit */ }
    };
    label();
  });
})();
