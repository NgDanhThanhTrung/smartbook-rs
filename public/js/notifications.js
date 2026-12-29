import { api } from './api.js';
import { S } from './store.js';
import { $, esc } from './ui.js';

/* ---------- thông báo ---------- */
export function paintBell() {
  const b = $('#bell-badge');
  b.textContent = S.bellUnread > 0 ? S.bellUnread : '';
  b.style.display = S.bellUnread > 0 ? 'grid' : 'none';
}
async function toggleNotifs() {
  const p = $('#notif-panel');
  if (p.classList.contains('show')) { p.classList.remove('show'); return; }
  try {
    const r = await api('/notifications');
    S.notifs = r.notifications; S.bellUnread = r.unread; paintBell();
  } catch (e) { }
  p.innerHTML = S.notifs.length
    ? S.notifs.map(n => `<a class="ntf ${n.read ? '' : 'unread'}" href="${n.link || '#/dash'}" data-ntf="${n.id}">${esc(n.body)}<small>${new Date(n.created_at * 1000).toLocaleString('vi-VN')}</small></a>`).join('')
    : '<div class="sr-empty">Chưa có thông báo</div>';
  p.classList.add('show');
}
$('#bell-btn').onclick = e => { e.stopPropagation(); toggleNotifs(); };
document.addEventListener('click', e => { if (!e.target.closest('#notif-wrap')) $('#notif-panel').classList.remove('show'); });
document.addEventListener('click', async e => {
  const t = e.target.closest('[data-ntf]'); if (!t) return;
  try { await api('/notifications/read', 'POST', { id: +t.dataset.ntf }); } catch (_) { }
  S.notifs.forEach(n => { if (n.id == +t.dataset.ntf) n.read = true; });
  S.bellUnread = Math.max(0, S.notifs.filter(n => !n.read).length); paintBell();
  $('#notif-panel').classList.remove('show');
});
