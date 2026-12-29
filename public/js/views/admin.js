import { S } from '../store.js';
import { api } from '../api.js';
import { esc, fmtDate } from '../ui.js';

let data = null, loading = false, errMsg = '';

export async function loadAdmin() {
  if (loading) return;
  loading = true; errMsg = '';
  paint();
  try {
    const [ov, us, os] = await Promise.all([
      api('/admin/overview'), api('/admin/users'), api('/admin/orders'),
    ]);
    data = { ov, users: us.users, orders: os.orders };
  } catch (e) { errMsg = e.message; data = null; }
  loading = false;
  paint();
}

const IC = {
  users: '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="9" cy="8" r="4"/><path d="M2 21c0-4 3-6 7-6s7 2 7 6"/><circle cx="17" cy="9" r="3"/><path d="M22 20c0-3-2-5-5-5"/></svg>',
  cart: '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="9" cy="21" r="1"/><circle cx="20" cy="21" r="1"/><path d="M1 1h4l2.7 13.4a2 2 0 002 1.6h9.7a2 2 0 002-1.6L23 6H6"/></svg>',
  book: '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 19.5A2.5 2.5 0 016.5 17H20V3H6.5A2.5 2.5 0 004 5.5v14z"/><path d="M4 19.5A2.5 2.5 0 006.5 22H20v-5"/></svg>',
  shield: '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2l8 4v6c0 5-3.5 9-8 10-4.5-1-8-5-8-10V6l8-4z"/></svg>',
};

function statCard(ic, bg, n, l) {
  return `<div class="panel stat"><span class="ic" style="background:${bg}">${ic}</span><span><span class="num">${n}</span><br><span class="lbl">${l}</span></span></div>`;
}

function paint() {
  const el = document.getElementById('admin-body');
  if (!el) return;
  if (loading && !data) { el.innerHTML = '<div class="skel"></div><div class="skel"></div><div class="skel"></div>'; return; }
  if (!data) { el.innerHTML = `<div class="panel empty">${esc(errMsg || 'Không tải được dữ liệu admin.')} ${errMsg ? '' : ''}</div>`; return; }
  const { ov, users, orders } = data;
  el.innerHTML = `
  <div class="stats" style="margin-bottom:16px">
    ${statCard(IC.users, 'linear-gradient(135deg,#3b82f6,#6366f1)', ov.users, 'Người dùng (' + ov.admins + ' admin)')}
    ${statCard(IC.cart, 'linear-gradient(135deg,#f59e0b,#f97316)', ov.orders, 'Đơn hàng')}
    ${statCard(IC.book, 'linear-gradient(135deg,#22c55e,#16a34a)', ov.catalog, 'Đầu sách · ' + ov.in_cabinet + '/' + ov.cells + ' ngăn có sách')}
    ${statCard(IC.shield, 'linear-gradient(135deg,#a855f7,#7c3aed)', ov.sessions, 'Phiên đăng nhập')}
  </div>
  <div class="two">
    <div class="panel"><h2>Trạng thái đơn hàng</h2>
      <p class="muted" style="font-size:14px">Chờ thanh toán: <b>${ov.orders_pending}</b> · Đã trả: <b>${ov.orders_paid}</b> · Hoàn tất: <b>${ov.orders_done}</b> · Đã hủy: <b>${ov.orders_cancelled}</b></p>
      <p class="muted" style="font-size:14px;margin-top:6px">Đánh giá: <b>${ov.reviews}</b> · Giao dịch bán: <b>${ov.sales}</b></p>
    </div>
    <div class="panel"><h2>Người dùng (${users.length})</h2>
      <div style="max-height:300px;overflow:auto">
      ${users.map(u => `<p class="ord" style="display:flex;justify-content:space-between;align-items:center;gap:8px">
        <span><b>${esc(u.username)}</b> <small class="muted">#${u.id} · ${fmtDate(u.created_at)}</small>${u.locked ? ' <span class="badge warn">đang khóa</span>' : ''}</span>
        <span class="badge ${u.role == 'admin' ? 'paid' : ''}">${u.role == 'admin' ? 'ADMIN' : 'user'}</span></p>`).join('')}
      </div>
    </div>
  </div>
  <div class="panel"><h2>Đơn hàng gần đây (${orders.length})</h2>
    ${orders.length ? orders.map(o => `<p class="ord"><b>${esc(o.id)}</b> · ${esc(o.username || '?')} · ${o.items.length} cuốn · ${esc(o.items.map(i => i.book ? i.book.title : i.isbn).join(', ').slice(0, 80))}${o.items.map(i => i.book ? i.book.title : i.isbn).join(', ').length > 80 ? '…' : ''}<br><small>${o.status} · ${fmtDate(o.created_at)}</small></p>`).join('') : '<p class="muted">Chưa có đơn nào.</p>'}
  </div>`;
}

export function vAdmin() {
  if (S.U?.role != 'admin') {
    return `<div class="hero"><h1>Admin</h1><p>Khu vực dành riêng cho quản trị viên.</p></div><div class="panel empty">Bạn không có quyền truy cập — hãy đăng nhập bằng tài khoản admin.</div>`;
  }
  return `<div class="hero"><h1>Admin Dashboard</h1><p>Tổng quan hệ thống Smart Book Cabinet — người dùng, đơn hàng, tủ sách.</p></div><div id="admin-body"><div class="skel"></div></div>`;
}
