import { S, bookByIsbn } from './store.js';

export const $ = s => document.querySelector(s);
export const vnd = n => n.toLocaleString('vi-VN') + ' VNĐ';
const COVERS = ['#1f8a55', '#2b6cb0', '#b7791f', '#6b46c1', '#c53030', '#2f855a', '#dd6b20', '#2c5282'];
export const coverColor = i => COVERS[[...i].reduce((a, c) => a + c.charCodeAt(0), 0) % COVERS.length];
export const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
export const fmtDate = ts => new Date(ts * 1000).toLocaleString('vi-VN');
export const stars = r => '★'.repeat(Math.round(r)) + '☆'.repeat(5 - Math.round(r));

export function toast(m) {
  const t = $('#toast'); t.textContent = m; t.classList.add('show');
  clearTimeout(t._x); t._x = setTimeout(() => t.classList.remove('show'), 2600);
}
export function modal(html) { $('#modal-box').innerHTML = html; $('#modal-bg').classList.add('show'); }
export function closeModal() { $('#modal-bg').classList.remove('show'); S.bookModalIsbn = null; }
$('#modal-bg').addEventListener('click', e => { if (e.target.id == 'modal-bg') closeModal(); });

export const bookOf = o => o.book || (o.isbn ? bookByIsbn(o.isbn) : null);

export const info = (b, x = '') => `<div class="item"><div class="cover" style="background:${coverColor(b.isbn)}">${esc(b.title)}</div><div style="min-width:0"><b>${esc(b.title)}</b> ${b.rating_count ? `<span class="stars">${stars(b.rating)}</span> <small class="muted">${b.rating} (${b.rating_count})</small>` : ''}<br><small>${esc(b.author)}, ${esc(b.edition)}<br>ISBN ${esc(b.isbn)}<br>${esc(b.course)} · ${esc(b.major)} · ${esc(b.cond)}</small><br><b>${vnd(b.price)}</b> · <span class="badge ${b.stock > 1 ? 'ok' : ''}">Còn ${b.stock || 0} bản</span> ${x}</div></div>`;
export const btn = (a, t, c = '') => `<button class="btn ${c}" data-a="${a}">${t}</button>`;
export const nút = (...x) => `<div class="row" style="justify-content:center">${x.join('')}</div>`;
export const needLogin = () => { if (!S.U) { toast('Vui lòng đăng nhập để thực hiện'); location.hash = '#/tk'; return true } return false };
export const ordSt = o => o.status == 'paid' ? '<span class="badge paid">Đã thanh toán</span>' : o.status == 'done' ? '<span class="badge done">Đã nhận</span>' : '<span class="badge warn">Chưa thanh toán</span>';
export const fullBooks = () => S.cells.filter(c => c.status == 'full' && c.book);
export const stockCells = isbn => S.cells.filter(c => c.status == 'full' && c.book && c.book.isbn == isbn).length;
export const fmtItems = o => o.items.map(i => i.book ? i.book.title : i.isbn).join(', ');

/* ---------- giỏ hàng ---------- */
export const inCart = isbn => S.cart.filter(i => i == isbn).length;
export function cartBooks() {
  const m = new Map();
  S.cart.forEach(i => m.set(i, (m.get(i) || 0) + 1));
  return [...m.entries()].map(([isbn, q]) => ({ b: bookByIsbn(isbn), q }));
}
export const cartTotal = () => cartBooks().reduce((a, x) => a + (x.b ? x.b.price : 0) * x.q, 0);
export function updateCartBar() {
  const bar = $('#cartbar'); if (!bar) return;
  const n = S.cart.length;
  bar.hidden = !n || !S.U;
  if (n) bar.innerHTML = `🛒 <b>${n}</b> cuốn · ${vnd(cartTotal())} ${btn('checkout', 'ĐẶT HÀNG', 'sm')}`;
}
export function addToCart(isbn) {
  if (!S.U) { needLogin(); return; }
  const avail = stockCells(isbn);
  if (inCart(isbn) >= avail) { toast('Đã đủ số bản trong tủ'); return; }
  S.cart.push(isbn); updateCartBar(); toast('Đã thêm vào giỏ');
}

/* ---------- QR mô phỏng ---------- */
export function qr(s) {
  let h = 0, r = '';
  for (const c of s) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  for (let y = 0; y < 21; y++) for (let x = 0; x < 21; x++) {
    h = (h * 1103515245 + 12345) >>> 0;
    const f = [[0, 0], [14, 0], [0, 14]].find(([a, b]) => x >= a && x < a + 7 && y >= b && y < b + 7);
    const on = f ? Math.max(Math.abs(x - f[0] - 3), Math.abs(y - f[1] - 3)) != 2 : (h >>> 16) & 1;
    if (on) r += `M${x} ${y}h1v1h-1z`;
  }
  return `<svg class="qr" viewBox="0 0 21 21" role="img" aria-label="Mã QR mô phỏng"><path d="${r}"/></svg>`;
}
