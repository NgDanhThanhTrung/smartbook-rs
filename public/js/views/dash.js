import { S } from '../store.js';
import { btn, esc, vnd } from '../ui.js';
import { cab } from '../cabinet.js';
import { orderRow } from './shared.js';

const IC = {
  box: '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 8l-9-5-9 5v8l9 5 9-5V8z"/><path d="M3 8l9 5 9-5M12 13v8"/></svg>',
  clock: '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 3"/></svg>',
  check: '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 6L9 17l-5-5"/></svg>',
  db: '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14c0 1.7 3.6 3 8 3s8-1.3 8-3V5"/><path d="M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/></svg>',
};
function statsOf(full, pending, paid, done, catalogTotal) {
  return [
    { ic: IC.box, bg: 'linear-gradient(135deg,#3b82f6,#6366f1)', n: full, l: 'Bản sách trong tủ' },
    { ic: IC.clock, bg: 'linear-gradient(135deg,#f59e0b,#f97316)', n: pending + paid, l: 'Đơn đang xử lý' },
    { ic: IC.check, bg: 'linear-gradient(135deg,#22c55e,#16a34a)', n: done, l: 'Đơn đã hoàn tất' },
    { ic: IC.db, bg: 'linear-gradient(135deg,#a855f7,#7c3aed)', n: catalogTotal ?? '–', l: 'Đầu sách trong hệ thống' },
  ];
}

export function vDash() {
  const full = S.cells.filter(c => c.status == 'full').length;
  const pending = S.orders.filter(o => o.status == 'pending').length;
  const paid = S.orders.filter(o => o.status == 'paid').length;
  const done = S.orders.filter(o => o.status == 'done').length;
  const stats = statsOf(full, pending, paid, done, (S.stats || {}).catalog_total);
  const recent = S.orders.slice(0, 4);
  const chips = [`${full} bản trong tủ`, `${pending} đơn chờ thanh toán`, `${paid} đơn chờ nhận`, `${done} đơn đã hoàn tất`];
  const st = S.stats || {};
  return `<div class="hero"><h1>Xin chào${S.U ? ', ' + esc(S.U.username) : ''} 👋</h1>
 <p>Smart Book Cabinet — nền tảng mô phỏng mua bán giáo trình cũ qua tủ thông minh: "Một cuốn sách cũ – Một hành trình tri thức mới."</p>
 <div class="hero-chips">${chips.map(c => `<span class="hero-chip">📚 ${c}</span>`).join('')}</div>
 <div class="row" style="margin-top:16px">${btn('go:tu', 'Trải nghiệm tủ thông minh')}${btn('go:mua', 'Khám phá sách', 'g')}${S.U ? '' : btn('go:tk', 'Đăng nhập', 'g')}</div></div>
 <div class="stats" style="margin-bottom:16px">
  ${stats.map(s => `<div class="panel stat"><span class="ic" style="background:${s.bg}">${s.ic}</span><span><span class="num">${s.n}</span><br><span class="lbl">${s.l}</span></span></div>`).join('')}
 </div>
 ${S.followBooks.length ? `<div class="panel"><h2>🎯 Sách trong ngành bạn theo dõi</h2><div class="card-grid">${S.followBooks.slice(0, 6).map(b => `<div class="ch-card" data-a="book:${b.isbn}"><div class="num">${esc(b.course)} · ${esc(b.major)}</div><h3>${esc(b.title)}</h3><p>${b.rating_count ? `★ ${b.rating} · ` : ''}Còn ${b.stock} bản · ${vnd(b.price)}</p></div>`).join('')}</div></div>` : ''}
 <div class="two">
  <div class="panel"><h2>🗄 Tủ sách hiện tại</h2>${cab('<p style="text-align:center;opacity:.8;margin-bottom:8px">Màn hình chờ</p>')}<p class="muted" style="font-size:13px;text-align:center">Xanh: có sách. Vàng: đặt trước. Xám: trống. Cửa bật ra: đang mở.</p></div>
  <div><div class="panel"><h2>⚡ Truy cập nhanh</h2><div class="row">${btn('go:tu', 'Tủ thông minh', 'g')}${btn('go:mua', 'Mua sách', 'g')}${btn('go:tk', 'Tài khoản', 'g')}${btn('go:qt', 'Quy trình', 'g')}</div></div>
  ${recent.length ? `<div class="panel"><h2>📋 Đơn gần đây</h2>${recent.map(orderRow).join('')}</div>` : ''}
  <div class="panel"><h2>📖 Smart Book Cabinet</h2><p class="muted" style="font-size:14px">Nền tảng mua bán giáo trình cũ ngay trong trường: đăng bán chỉ trong vài chạm, đặt nhiều cuốn một lúc, nhận sách tại tủ thông minh. Phù hợp sinh viên muốn tiết kiệm mà vẫn có giáo trình chất lượng.</p></div></div>
 </div>`;
}
