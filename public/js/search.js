import { api } from './api.js';
import { S, rememberBooks, bookByIsbn } from './store.js';
import { $, toast, esc, vnd, coverColor } from './ui.js';

/* ---------- search — server-side ---------- */
const sIn = $('#search-input'), sRes = $('#search-results');
let sDeb;
async function doSearch() {
  const q = sIn.value.trim();
  if (!q) { sRes.classList.remove('show'); sRes.innerHTML = ''; return; }
  clearTimeout(sDeb);
  sDeb = setTimeout(async () => {
    try {
      const r = await api('/catalog?q=' + encodeURIComponent(q) + '&limit=8');
      const books = r.books || [];
      rememberBooks(books);
      sRes.innerHTML = books.length
        ? books.map(b => `<button class="sr-item" data-sr="${esc(b.isbn)}"><div class="cover" style="background:${coverColor(b.isbn)}">${esc(b.title)}</div><span><b>${esc(b.title)}</b><small>${esc(b.author)} · ${esc(b.course)} · còn ${b.stock} bản · ${vnd(b.price)}</small></span></button>`).join('')
        : '<div class="sr-empty">Không tìm thấy sách phù hợp</div>';
      sRes.classList.add('show');
    } catch (e) { }
  }, 250);
}
sIn.addEventListener('input', doSearch);
sIn.addEventListener('focus', doSearch);
document.addEventListener('click', e => { if (!e.target.closest('#search-wrap')) sRes.classList.remove('show'); });
sRes.addEventListener('click', e => {
  const t = e.target.closest('[data-sr]'); if (!t) return;
  sRes.classList.remove('show'); sIn.value = '';
  const isbn = t.dataset.sr;
  const b = bookByIsbn(isbn);
  if (b && b.stock > 0) { S.shopQ = b.title; S.shopPage = 1; S.shopMajor = ''; location.hash = '#/mua'; }
  else { toast('Sách này tạm hết trong tủ — hãy đăng bán tại Tủ thông minh'); location.hash = '#/tu'; }
});
