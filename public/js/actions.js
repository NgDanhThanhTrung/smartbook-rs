import { api } from './api.js';
import { S, loadAll, reset } from './store.js';
import { $, toast, modal, closeModal, addToCart, inCart, updateCartBar } from './ui.js';
import { paint, handle, tick } from './cabinet.js';
import { render } from './router.js';
import { openBook, getPickedStar } from './views/mua.js';
import { submitListing, toggleForm as mktToggleForm } from './views/market.js';
import { loadShop } from './views/shared.js';

/* ---------- actions ---------- */
async function dispatch(a) {
  if (a == 'login' || a == 'register') {
    const un = $(a == 'login' ? '#lu' : '#ru').value.trim(), pw = $(a == 'login' ? '#lp' : '#rp').value;
    try {
      const r = await api('/' + a, 'POST', { username: un, password: pw });
      S.U = r.user; toast('Chào ' + S.U.username); await loadAll(); location.hash = '#/dash';
    } catch (err) { toast(err.message); }
    return;
  }
  if (a == 'logout') {
    try { await api('/logout', 'POST'); } catch (e) { }
    S.U = null; S.orders = []; S.sel = null; S.scr = { v: 'off' }; S.follows = []; S.followBooks = []; S.sales = []; S.cart = [];
    toast('Đã đăng xuất'); location.hash = '#/tk'; return;
  }
  if (a == 'pay') {
    try {
      await api('/orders/' + S.sel.id + '/pay', 'POST');
      S.sel.status = 'paid';
      const i = S.orders.findIndex(o => o.id == S.sel.id);
      if (i >= 0) S.orders[i] = S.sel; else S.orders.unshift(S.sel);
      render();
    } catch (err) { toast(err.message); }
    return;
  }
  if (a == 'unbuy') {
    try { await api('/orders/' + S.sel.id + '/cancel', 'POST'); S.sel = null; await loadAll(); render(); }
    catch (err) { toast(err.message); }
    return;
  }
  if (a == 'more') { S.sel = null; S.cart = []; updateCartBar(); render(); return; }
  if (a == 'scanqr') {
    const id = S.sel.id; S.sel = null; clearInterval(S.timer);
    location.hash = '#/tu'; S.scr = { v: 'qr' }; paint();
    const o = S.orders.find(x => x.id == id && x.status == 'paid');
    if (o) {
      try {
        const r = await api('/cabinet/open', 'POST', { order_id: id });
        S.scr = { v: 'take', cells: r.cells, oid: id };
        S.left = 30; clearInterval(S.timer); S.timer = setInterval(tick, 1000);
        render();
      } catch (err) { toast(err.message); }
    }
    return;
  }
  if (a == 'needlogin') { location.hash = '#/tk'; return; }
  if (a == 'checkout') {
    if (!S.cart.length) return;
    const isbns = [...S.cart];
    try {
      S.sel = await api('/orders', 'POST', { isbns });
      S.cart = []; updateCartBar(); render();
      toast('Đã đặt đơn ' + S.sel.id + ' (' + isbns.length + ' cuốn)');
    } catch (err) { toast(err.message); }
    return;
  }
  if (a.startsWith('cart:')) {
    const isbn = a.slice(5);
    if (inCart(isbn)) {
      S.cart.splice(S.cart.indexOf(isbn), 1); toast('Đã bỏ 1 cuốn khỏi giỏ');
    } else addToCart(isbn);
    render(); return;
  }
  if (a.startsWith('follow:') || a.startsWith('unfollow:')) {
    const full = a.slice(a.indexOf(':') + 1);
    try {
      await api('/follows', 'POST', { target: full });
      const i = S.follows.indexOf(full);
      if (i >= 0) S.follows.splice(i, 1); else S.follows.push(full);
      render();
    } catch (err) { toast(err.message); }
    return;
  }
  if (a.startsWith('book:')) { openBook(a.slice(5)); return; }
  if (a.startsWith('review:')) {
    const isbn = a.slice(7);
    const txt = $('#rev-text') ? $('#rev-text').value : '';
    const picked = getPickedStar();
    if (!picked) { toast('Hãy chọn số sao'); return; }
    try {
      await api('/reviews', 'POST', { isbn, rating: picked, text: txt });
      toast('Cảm ơn đánh giá!');
      await openBook(isbn); // mở lại modal để thấy review mới
    } catch (err) { toast(err.message); }
    return;
  }
  if (a.startsWith('ocancel:')) {
    try { await api('/orders/' + a.slice(8) + '/cancel', 'POST'); await loadAll(); render(); }
    catch (err) { toast(err.message); }
    return;
  }
  if (a.startsWith('view:')) {
    const id = a.slice(5);
    const o = S.orders.find(x => x.id == id);
    if (o) { S.sel = o; render(); }
    return;
  }
  if (a.startsWith('page:')) {
    const pg = +a.slice(5);
    if (pg >= 1 && pg <= S.shop.pages && pg != S.shop.page) {
      S.shopPage = pg; loadShop();
    }
    return;
  }
  if (a == 'mkt:form') { if (!S.U) { toast('Đăng nhập để đăng bán'); return; } mktToggleForm(); return; }
  if (a == 'mkt:post') { submitListing(); return; }
  if (a.startsWith('go:')) { location.hash = '#/' + a.slice(3); return; }
  try { await handle(a); } catch (err) { toast(err.message); render(); }
}

/* ---------- global listeners ---------- */
document.addEventListener('click', async e => {
  const t = e.target.closest('[data-a]'); if (!t) return;
  const a = t.dataset.a;
  if (a == 'reset') {
    if (!S.U) { toast('Đăng nhập để reset dữ liệu demo'); return; }
    modal(`<h3>Reset dữ liệu demo?</h3><p>Toàn bộ đơn hàng, giỏ hàng, thông báo và trạng thái tủ sẽ được khôi phục về ban đầu (tài khoản, đánh giá và theo dõi được giữ lại).</p><div class="row"><button class="btn g" id="m-cancel">Hủy</button><button class="btn" id="m-ok">Reset</button></div>`);
    $('#m-cancel').onclick = closeModal;
    $('#m-ok').onclick = async () => {
      closeModal();
      try { await api('/reset', 'POST'); toast('Đã reset demo'); } catch (err) { toast(err.message); }
      reset();
    };
    return;
  }
  if (a.startsWith('go:')) { location.hash = '#/' + a.slice(3); return; }
  t.disabled = true;
  try { await dispatch(a); } finally { t.disabled = false; }
});
