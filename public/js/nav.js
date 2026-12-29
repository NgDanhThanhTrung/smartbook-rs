import { $ } from './ui.js';
import { S } from './store.js';

/* ---------- icon SVG ---------- */
const IC = {
  dash: '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="7" height="9" rx="1.5"/><rect x="14" y="3" width="7" height="5" rx="1.5"/><rect x="14" y="12" width="7" height="9" rx="1.5"/><rect x="3" y="16" width="7" height="5" rx="1.5"/></svg>',
  cab: '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="8" width="18" height="12" rx="2"/><path d="M3 8l2-4h14l2 4M9 8v12M15 8v12"/></svg>',
  shop: '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M6 2L3 6v14a2 2 0 002 2h14a2 2 0 002-2V6l-3-4z"/><path d="M3 6h18M16 10a4 4 0 01-8 0"/></svg>',
  market: '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20.6 13.4L11 3H4v7l9.6 10.4a2 2 0 002.8 0l4.2-4.2a2 2 0 000-2.8z"/><circle cx="7.5" cy="7.5" r="1.2"/></svg>',
  tk: '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="8" r="4"/><path d="M4 21c0-4 3.6-6 8-6s8 2 8 6"/></svg>',
  qt: '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 3"/></svg>',
  gt: '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><path d="M12 8h.01M11 12h1v4h1"/></svg>',
  admin: '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2l8 4v6c0 5-3.5 9-8 10-4.5-1-8-5-8-10V6l8-4z"/><path d="M9 12l2 2 4-4"/></svg>'
};
const NAV = [
  { id: 'dash', label: 'Tổng quan', icon: IC.dash },
  { id: 'tu', label: 'Tủ thông minh', icon: IC.cab },
  { id: 'mua', label: 'Mua sách', icon: IC.shop },
  { id: 'market', label: 'Chợ sách', icon: IC.market },
  { id: 'tk', label: 'Tài khoản', icon: IC.tk },
  { id: 'qt', label: 'Quy trình', icon: IC.qt },
  { id: 'gt', label: 'Giới thiệu', icon: IC.gt },
  { id: 'admin', label: 'Admin', icon: IC.admin, adminOnly: true },
];
const NAV_SECTIONS = [['Học tập', ['dash', 'tu', 'mua', 'market']], ['Tài khoản & khác', ['tk', 'qt', 'gt', 'admin']]];
export const NAV_BY_ID = Object.fromEntries(NAV.map(n => [n.id, n]));

/* ---------- sidebar / router ---------- */
export function renderNav(active) {
  let html = '';
  NAV_SECTIONS.forEach(([sec, ids]) => {
    html += `<div class="nav-sec">${sec}</div>`;
    html += NAV.filter(n => ids.includes(n.id) && (!n.adminOnly || S.U?.role == 'admin')).map(n => `<button class="nav-item ${n.id === active ? 'active' : ''}" data-nav="${n.id}" title="${n.label}">${n.icon}<span class="nav-label">${n.label}</span></button>`).join('');
  });
  $('#nav').innerHTML = html;
  document.querySelectorAll('[data-nav]').forEach(b => b.onclick = () => { location.hash = '#/' + b.dataset.nav; closeSidebar(); });
}
const sb = $('#sidebar');
$('#burger').onclick = () => sb.classList.toggle('open');
export function closeSidebar() { if (innerWidth <= 860) sb.classList.remove('open'); }

export function updateProg() {
  const total = S.orders.length, done = S.orders.filter(o => o.status == 'done').length;
  const pct = total ? Math.round(done / total * 100) : 0;
  $('#prog-pct').textContent = pct + '%';
  $('#prog-bar').style.width = pct + '%';
}
