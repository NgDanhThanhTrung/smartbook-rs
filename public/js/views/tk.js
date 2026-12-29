import { S } from '../store.js';
import { btn, esc, vnd, fmtDate } from '../ui.js';

export function vTk() {
  if (!S.U) return `<div class="hero"><h1>Tài khoản</h1><p>Đăng nhập để mua, bán và nhận sách tại tủ thông minh.</p></div>
 <div class="two"><div class="panel"><h2>Đăng nhập</h2><div class="frm"><input id="lu" placeholder="Tên đăng nhập" autocomplete="username"><input id="lp" type="password" placeholder="Mật khẩu" autocomplete="current-password">${btn('login', 'ĐĂNG NHẬP')}</div></div>
 <div class="panel"><h2>Tạo tài khoản</h2><div class="frm"><input id="ru" placeholder="Tên đăng nhập (≥3 ký tự)" autocomplete="username"><input id="rp" type="password" placeholder="Mật khẩu (≥6 ký tự)" autocomplete="new-password">${btn('register', 'ĐĂNG KÝ')}</div><small class="muted">Mật khẩu được bảo vệ an toàn. Nhập sai 5 lần liên tiếp tài khoản sẽ tạm khóa 5 phút.</small></div></div>`;
  const st = { pending: 'Chờ thanh toán', paid: 'Đã thanh toán · chờ nhận', done: 'Đã nhận sách', cancelled: 'Đã hủy' };
  const majors = (S.stats && S.stats.majors) || [];
  const courses = (S.stats && S.stats.courses) || [];
  const followBtn = t => S.follows.includes(t) ? btn('unfollow:' + t, '✓ Đang theo dõi', 'g sm') : btn('follow:' + t, '＋ Theo dõi', 'sm g');
  return `<div class="hero"><h1>Xin chào, ${esc(S.U.username)} 👋</h1><p>Tài khoản #${S.U.id} — quản lý đơn hàng, ngành theo dõi và lịch sử mua bán.</p><div class="row" style="margin-top:12px">${btn('logout', 'ĐĂNG XUẤT', 'g')}</div></div>
 <div class="panel"><h2>🎯 Ngành & môn theo dõi</h2><p class="muted" style="font-size:13px;margin-bottom:8px">Sách mới trong ngành/môn bạn theo dõi sẽ hiện trên Tổng quan và trang Mua sách, kèm thông báo khi có người bán.</p>
 <h3 style="font-size:14px">Ngành</h3><div class="row">${majors.map(m => `<span class="fchip">${esc(m)} ${followBtn('major:' + m)}</span>`).join('')}</div>
 <h3 style="font-size:14px;margin-top:10px">Môn học</h3><div class="row">${courses.map(c => `<span class="fchip">${esc(c)} ${followBtn('course:' + c)}</span>`).join('')}</div></div>
 <div class="panel"><h2>Lịch sử đơn mua</h2>${S.orders.length ? S.orders.map(o => `<p class="ord"><b>${o.id}</b> · ${o.items.length} cuốn · ${esc(o.items.map(i => i.book ? i.book.title : i.isbn).join(', '))}<br><small>${st[o.status] || o.status} · ${fmtDate(o.created_at)}</small></p>`).join('') : '<p class="muted">Chưa có đơn nào.</p>'}</div>
 <div class="panel"><h2>📤 Đã bán</h2>${S.sales.length ? S.sales.map(s2 => `<p class="ord"><b>${s2.book ? esc(s2.book.title) : s2.isbn}</b> · Ngăn ${s2.cell_id} · ${s2.book ? vnd(s2.book.price) : ''}<br><small>${fmtDate(s2.created_at)}</small></p>`).join('') : '<p class="muted">Bạn chưa đăng bán sách nào. Vào <a href="#/tu">Tủ thông minh</a> để gửi sách.</p>'}</div>`;
}
