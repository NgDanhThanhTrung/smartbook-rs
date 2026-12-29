import { S, hooks, rememberBooks } from '../store.js';
import { api } from '../api.js';
import { btn, esc, vnd, info, ordSt, fmtDate, inCart, qr } from '../ui.js';

/* ---------- shop (server-side phân trang + tìm kiếm) ---------- */
export async function loadShop() {
  S.shop.loading = true;
  hooks.paintShop?.();
  try {
    const p = new URLSearchParams({ page: S.shopPage, limit: 12 });
    if (S.shopQ.trim()) p.set('q', S.shopQ.trim());
    if (S.shopMajor) p.set('major', S.shopMajor);
    const r = await api('/catalog?' + p);
    S.shop = { books: r.books, total: r.total, page: r.page, pages: r.pages, loading: false };
    rememberBooks(r.books);
  } catch (e) {
    S.shop.loading = false;
    hooks.toast?.(e.message);
  }
  hooks.paintShop?.();
}

export const shopList = () => S.shop.books;

export function bookCard(b) {
  const inC = inCart(b.isbn), full = inC >= b.stock;
  return `<div class="panel" style="margin-bottom:12px">${info(b)}<div class="row" style="justify-content:flex-end;margin-bottom:0">
  ${btn('book:' + b.isbn, 'Chi tiết', 'g sm')}
  ${S.U ? `<button class="btn sm ${inC ? 'g' : ''}" data-a="cart:${b.isbn}" ${full ? 'disabled' : ''}>${inC ? `✓ Giỏ (${inC}/${b.stock})` : '＋ Giỏ'}</button>` : btn('needlogin', 'Đăng nhập để mua', 'sm g')}</div></div>`;
}

export function orderRow(o) {
  const titles = o.items.map(i => i.book ? i.book.title : i.isbn).join(', ');
  return `<p class="ord"><b>Đơn ${o.id}</b> · ${o.items.length} cuốn · ${esc(titles.length > 60 ? titles.slice(0, 60) + '…' : titles)}<br><small>${ordSt(o)} · ${fmtDate(o.created_at)}</small> ${o.status == 'pending' ? btn('ocancel:' + o.id, 'Hủy', 'g sm') : ''} ${btn('view:' + o.id, 'Chi tiết', 'g sm')}</p>`;
}

export function orderDetail(o) {
  const items = o.items.map(i => `<div class="ord"><b>Ngăn ${i.cell_id}</b> · ${i.book ? esc(i.book.title) : i.isbn}${i.book ? ` <small class="muted">· ${vnd(i.book.price)}</small>` : ''}</div>`).join('');
  const total = o.items.reduce((a, i) => a + (i.book ? i.book.price : 0), 0);
  if (o.status == 'pending') return `<div class="panel"><h2>Đơn ${o.id} — chờ thanh toán</h2>${items}<p class="muted">Tổng: <b>${vnd(total)}</b> · Sách đang được giữ cho bạn.</p><div class="row">${btn('pay', 'THANH TOÁN NGAY')}${btn('unbuy', 'Hủy đơn', 'g')}</div><small class="muted">Giao dịch giả lập, không trừ tiền.</small></div>`;
  if (o.status == 'paid') return `<div class="panel" style="text-align:center"><h2>THANH TOÁN THÀNH CÔNG!</h2>${qr(o.id)}<div style="text-align:left;max-width:420px;margin:0 auto">${items}</div><p class="muted">Tổng <b>${vnd(total)}</b> · Đưa mã QR này trước máy quét tại <a href="#/tu">Tủ thông minh</a> — tất cả ngăn sẽ mở cùng lúc 30 giây.</p><div class="row" style="justify-content:center">${btn('scanqr', 'Mô phỏng quét tại tủ')} ${btn('more', 'Xem sách khác', 'g')}</div></div>`;
  return `<div class="panel"><h2>Đơn ${o.id}</h2>${items}<p>${ordSt(o)} · ${fmtDate(o.created_at)}</p>${btn('more', 'Quay lại', 'g')}</div>`;
}

