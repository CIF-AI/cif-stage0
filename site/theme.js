// Runs before the page is drawn, so a saved choice never flashes the wrong colours.
try { if (localStorage.getItem('dot-theme') === 'dark') document.documentElement.dataset.theme = 'dark'; } catch { /* storage is off */ }
