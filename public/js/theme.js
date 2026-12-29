import { $ } from './ui.js';

/* ---------- theme ---------- */
function applyTheme() {
  const t = localStorage.getItem('sbc_theme') || (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
  document.documentElement.dataset.theme = t;
  $('#theme-btn').textContent = t === 'dark' ? '☀️' : '🌙';
}
$('#theme-btn').onclick = () => {
  const t = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark';
  localStorage.setItem('sbc_theme', t); applyTheme();
};
applyTheme();
