import { api } from './api.js';
import { S, loadAll, hooks } from './store.js';
import { $, btn, nút, info, needLogin, fullBooks, esc, vnd } from './ui.js';

export const cellView = (c, i) => `<div class="cell ${c.status == 'full' ? 'full' : c.status == 'res' ? 'res' : ''} ${c.open ? 'open' : ''}" id="${c.id}" style="animation-delay:${i * 45}ms">${c.book ? '📘' : 'Ngăn trống'}<div class="door"><b>${c.id} ${c.status == 'res' ? '🔒' : ''}</b><small>${c.open ? 'Đang mở' : c.status == 'res' ? 'Đã đặt trước' : c.book ? 'Có sách' : 'Trống'}</small></div></div>`;

export const cab = scrHtml => `<div class="cab"><div class="scr" id="scr" role="status" aria-live="polite">${scrHtml}</div><div class="scan"><span>Máy quét QR / ISBN</span><div class="laser"></div></div><div class="grid">${S.cells.map(cellView).join('')}</div><p style="font-size:12px;text-align:center;margin:8px 0 0;opacity:.75">Hướng dẫn: chạm màn hình, chọn thao tác, làm theo từng bước.</p></div>`;

export function screen() {
  const v = S.scr.v, c = btn('cancel', 'CANCEL: hủy', 'g');
  if (v == 'off') return `<p>Màn hình chờ</p>${btn('menu', 'Chạm để bắt đầu')}`;
  if (v == 'menu') return `<b>Bạn muốn làm gì?</b>` + nút(btn('sell', 'SELL · Gửi bán'), btn('recv', 'RECEIVE · Nhận sách'), btn('find', 'FIND · Tìm sách'), c);
  if (v == 'isbn') return `Quét mã ISBN ở mặt sau sách${nút(btn('scan', 'Quét mô phỏng'))}<input id="isbn" placeholder="Hoặc nhập: 9786040000202">${nút(btn('typed', 'Tra mã'), btn('menu', 'Quay lại', 'g'), c)}<small>${S.scr.err || ''}</small>`;
  if (v == 'confirm') return `<div style="text-align:left">${info(S.scr.b)}</div>${nút(btn('agree', 'ĐỒNG Ý VÀ GỬI BÁN'), btn('sell', 'Quay lại', 'g'), c)}`;
  if (v == 'put') return `<b>Ngăn ${S.scr.cell} đã mở.</b><br>Vui lòng đặt sách vào ngăn và đóng cửa tủ.${nút(btn('placed', 'Tôi đã đặt sách, đóng cửa'), c)}`;
  if (v == 'qr') {
    const pend = S.orders.filter(o => o.status == 'paid');
    return pend.map(o => `<div class="row" style="justify-content:center;flex-wrap:wrap">${btn('q:' + o.id, 'Đưa QR ' + o.id + ' vào máy quét')}<small>Đã thanh toán · ${o.items.length} cuốn</small></div>`).join('') + (pend.length ? '' : 'Chưa có đơn đã thanh toán nào.') + nút(btn('bad', 'Thử QR không hợp lệ', 'g'), btn('menu', 'Quay lại', 'g'), c) + `<small>${S.scr.err || ''}</small>`;
  }
  if (v == 'take') return `<b>${S.scr.cells && S.scr.cells.length > 1 ? S.scr.cells.length + ' NGĂN' : 'NGĂN ' + S.scr.cell} ĐÃ MỞ!</b><h1 id="cd">00:${String(S.left).padStart(2, '0')}</h1>Vui lòng lấy sách trong vòng 30 giây.${nút(btn('took', 'Đã lấy sách, đóng ngăn'))}`;
  if (v == 'late') return `<b>Hết thời gian.</b><br>Ngăn đã khóa lại. Quét lại QR để mở.${nút(btn('recv', 'Xác thực và mở lại'), c)}`;
  if (v == 'find') {
    const a = fullBooks();
    return a.map(c => `<p style="text-align:left"><b>${c.id} · ${esc(c.book.title)}</b><br>${esc(c.book.course)} · ${esc(c.book.cond)} · ${vnd(c.book.price)}<br>${esc(c.book.author)}, ISBN ${esc(c.book.isbn)}</p>`).join('') + (a.length ? '' : 'Tủ chưa có sách để bán.') + nút(btn('menu', 'Quay lại', 'g'));
  }
  return `<h2>${S.scr.msg || ''}</h2>${nút(btn('menu', 'Về menu'))}`;
}

export function paint() { const e = $('#scr'); if (e) e.innerHTML = screen(); }

// tra catalog theo ISBN — catalog giờ phân trang nên query server
async function findBook(isbn) {
  try {
    const r = await api('/catalog?q=' + encodeURIComponent(isbn) + '&limit=5');
    const books = r.books || [];
    return books.find(b => b.isbn === isbn) || books[0] || null;
  } catch { return null; }
}

export async function handle(a) {
  if (a == 'menu' || a == 'find') { S.scr = { v: a }; return; }
  if (a == 'recv') { if (needLogin()) return; S.scr = { v: 'qr' }; return; }
  if (a == 'sell') { if (needLogin()) return; S.scr = { v: 'isbn' }; return; }
  if (a == 'cancel') { if (S.scr.v == 'put') { S.scr = { v: 'done', msg: 'Sách đã được đăng bán, không thể hủy.' } } else S.scr = { v: 'done', msg: 'Đã hủy thao tác' }; return; }
  if (a == 'scan' || a == 'typed') {
    const k = a == 'scan' ? '9786040000202' : ($('#isbn') ? $('#isbn').value.trim() : '');
    const b = await findBook(k);
    S.scr = b ? { v: 'confirm', b } : { v: 'isbn', err: 'Không tìm thấy mã này trong dữ liệu. Thử 9786040000202.' };
    return;
  }
  if (a == 'agree') { const r = await api('/sell', 'POST', { isbn: S.scr.b.isbn }); S.scr = { v: 'put', cell: r.cell, b: S.scr.b }; await loadAll(); return; }
  if (a == 'placed') { S.scr = { v: 'done', msg: 'ĐĂNG BÁN THÀNH CÔNG!' }; return; }
  if (a == 'bad') { S.scr = { v: 'qr', err: 'Mã QR không hợp lệ. Vui lòng quét lại.' }; return; }
  if (a.startsWith('q:')) {
    const id = a.slice(2);
    const r = await api('/cabinet/open', 'POST', { order_id: id });
    S.scr = { v: 'take', cells: r.cells, oid: id };
    S.left = 30; clearInterval(S.timer); S.timer = setInterval(tick, 1000);
    return;
  }
  if (a == 'took') {
    await api('/cabinet/collect', 'POST', { order_id: S.scr.oid });
    clearInterval(S.timer);
    S.scr = { v: 'done', msg: 'NHẬN SÁCH THÀNH CÔNG!<br><small>Cảm ơn bạn đã sử dụng Smart Book Cabinet.</small>' };
    await loadAll(); return;
  }
}

export function tick() {
  if (--S.left <= 0) { clearInterval(S.timer); S.scr = { v: 'late' }; hooks.render?.(); return; }
  const e = $('#cd'); if (e) e.textContent = '00:' + String(S.left).padStart(2, '0');
}
