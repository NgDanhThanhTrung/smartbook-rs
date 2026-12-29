import { S, bookByIsbn, rememberBooks } from '../store.js';
import { btn, esc, vnd, info, stars, fmtDate, modal, closeModal } from '../ui.js';
import { api } from '../api.js';
import { orderDetail, orderRow, bookCard } from './shared.js';

/* ---------- mua sách (phân trang server-side) ---------- */
export function vMua() {
  if (S.sel) {
    const o = S.orders.find(x => x.id == S.sel.id) || S.sel;
    return orderDetail(o);
  }
  const mine = S.orders.filter(o => o.status != 'cancelled');
  const sh = S.shop;
  const majors = (S.stats && S.stats.majors) || [];
  return `<div class="hero"><h1>Mua sách</h1><p>Sách giáo trình cũ trong tủ thông minh — chọn nhiều cuốn, thanh toán giả lập, nhận tại ngăn.</p>
 <div class="row" style="margin-top:14px">
  <input id="shopq" placeholder="Tìm theo tên sách, môn học, tác giả, ISBN…" value="${esc(S.shopQ)}" style="flex:1;min-width:220px" aria-label="Tìm sách">
  <select id="smajor" aria-label="Ngành"><option value="">Mọi ngành</option>${majors.map(m => `<option ${m == S.shopMajor ? 'selected' : ''}>${esc(m)}</option>`).join('')}</select>
  <span class="muted" style="font-size:13px" id="shopcount">${sh.total} đầu sách</span></div></div>
 ${S.followBooks.length ? `<div class="panel"><h2>🎯 Trong ngành bạn theo dõi</h2><div class="card-grid">${S.followBooks.map(b => `<div class="ch-card" data-a="book:${b.isbn}"><div class="num">${esc(b.course)} · ${esc(b.major)}</div><h3>${esc(b.title)}</h3><p>${b.rating_count ? `★ ${b.rating} · ` : ''}Còn ${b.stock} bản · ${vnd(b.price)}</p></div>`).join('')}</div></div>` : ''}
 <div id="shoplist">${sh.loading ? '<div class="skel"></div><div class="skel"></div>' : sh.books.map(bookCard).join('') || '<div class="panel empty">Tủ chưa có sách phù hợp. Hãy đăng bán sách tại <a href="#/tu">Tủ thông minh</a>.</div>'}</div>
 <div class="row" id="shoppager" style="justify-content:center"></div>
 ${mine.length ? `<div class="panel"><h2>Đơn của tôi</h2>${mine.map(orderRow).join('')}</div>` : ''}`;
}

/* ---------- chi tiết sách + đánh giá ---------- */
let reviewData = null;
export async function openBook(isbn) {
  S.bookModalIsbn = isbn;
  let b = bookByIsbn(isbn);
  if (!b) {
    try {
      const r = await api('/catalog?q=' + encodeURIComponent(isbn) + '&limit=5');
      b = (r.books || []).find(x => x.isbn == isbn) || (r.books || [])[0];
      if (b) rememberBooks([b]);
    } catch (e) { }
  }
  if (!b) return;
  modal(`<h3>${esc(b.title)}</h3><div>${info(b)}</div><div id="rev-box"><p class="muted">Đang tải đánh giá…</p></div>
 <div class="row" style="justify-content:flex-end"><button class="btn g" id="m-close">Đóng</button></div>`);
  document.getElementById('m-close').onclick = closeModal;
  try { reviewData = await api('/reviews?isbn=' + encodeURIComponent(isbn)); }
  catch (e) { reviewData = { avg: 0, count: 0, reviews: [] }; }
  paintReviews(b);
}

function starPicker() {
  return `<span id="star-pick">${[1, 2, 3, 4, 5].map(i => `<button class="star" data-star="${i}" style="font-size:22px;color:var(--amber)">★</button>`).join('')}</span>`;
}

let pickedStar = 0;
export const getPickedStar = () => pickedStar;

function paintReviews(b) {
  const box = document.getElementById('rev-box');
  if (!box || S.bookModalIsbn != b.isbn) return;
  const rd = reviewData || { avg: 0, count: 0, reviews: [] };
  box.innerHTML = `<h3 style="margin-top:14px">Đánh giá ${rd.count ? `<span class="stars">${stars(rd.avg)}</span> ${rd.avg} (${rd.count})` : ''}</h3>
 ${rd.reviews.length ? rd.reviews.map(r => `<div class="rev"><b>${esc(r.username)}</b> <span class="stars">${stars(r.rating)}</span> <small class="muted">${fmtDate(r.created_at)}</small><p style="font-size:13.5px;margin-top:4px">${esc(r.text) || '<i class="muted">Không có nhận xét</i>'}</p></div>`).join('') : '<p class="muted">Chưa có đánh giá nào.</p>'}
 ${S.U ? `<div class="rev-form"><div class="row" style="margin:8px 0">${starPicker()}<span id="star-val" class="muted" style="font-size:13px">Chọn số sao</span></div>
 <div class="row"><input id="rev-text" placeholder="Nhận xét của bạn (tối đa 1000 ký tự)…" style="flex:1;min-width:200px" maxlength="1000"><button class="btn sm" data-a="review:${b.isbn}">Gửi đánh giá</button></div></div>` : '<p class="muted" style="margin-top:10px"><a href="#/tk">Đăng nhập</a> để viết đánh giá.</p>'}`;
  pickedStar = 0;
  box.querySelectorAll('[data-star]').forEach((el, i) => el.onclick = () => {
    pickedStar = i + 1;
    document.getElementById('star-val').textContent = pickedStar + ' sao';
    box.querySelectorAll('[data-star]').forEach((s, j) => s.style.opacity = j < pickedStar ? 1 : .3);
  });
}
