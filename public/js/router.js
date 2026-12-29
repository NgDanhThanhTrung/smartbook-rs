import { S, hooks } from './store.js';
import { $, btn, updateCartBar } from './ui.js';
import { paint, handle } from './cabinet.js';
import { renderNav, NAV_BY_ID, updateProg, closeSidebar } from './nav.js';
import { vDash } from './views/dash.js';
import { vTu } from './views/tu.js';
import { vMua } from './views/mua.js';
import { vTk } from './views/tk.js';
import { vQt, vGt } from './views/qt.js';
import { vAdmin, loadAdmin } from './views/admin.js';
import { vMarket, loadMarket, setMarketQ, setMarketFilter } from './views/market.js';
import { loadShop, bookCard } from './views/shared.js';

const VIEWS = { dash: vDash, tu: vTu, mua: vMua, tk: vTk, qt: vQt, gt: vGt, admin: vAdmin, market: vMarket };

function afterRender(page) {
  if (page == 'tu') {
    paint();
    const inp = $('#isbn');
    if (inp) inp.addEventListener('keydown', e => { if (e.key == 'Enter') { e.preventDefault(); handle('typed'); } });
  }
  if (page == 'mua') {
    paintShop();
    const q = $('#shopq');
    if (q) {
      let deb;
      q.addEventListener('input', () => { clearTimeout(deb); deb = setTimeout(() => { S.shopQ = q.value; S.shopPage = 1; loadShop(); }, 350); });
    }
    const mj = $('#smajor');
    if (mj) mj.addEventListener('change', () => { S.shopMajor = mj.value; S.shopPage = 1; loadShop(); });
    paintPager();
  }
  if (page == 'admin' && S.U?.role == 'admin') loadAdmin();
  if (page == 'market') {
    const mq = $('#mktq');
    if (mq) {
      let deb;
      mq.addEventListener('input', () => { clearTimeout(deb); deb = setTimeout(() => { setMarketQ(mq.value); loadMarket(); }, 350); });
    }
    const mc = $('#mktcond');
    if (mc) mc.addEventListener('change', () => { setMarketFilter('cond', mc.value); loadMarket(); });
    const mp = $('#mktpay');
    if (mp) mp.addEventListener('change', () => { setMarketFilter('pay', mp.value); loadMarket(); });
    loadMarket();
  }
}

/* ---------- shop paint (không re-render cả trang) ---------- */
export function paintShop() {
  const list = $('#shoplist'), cnt = $('#shopcount');
  if (!list) return;
  const sh = S.shop;
  list.innerHTML = sh.loading
    ? '<div class="skel"></div><div class="skel"></div>'
    : sh.books.map(bookCard).join('') || '<div class="panel empty">Tủ chưa có sách phù hợp. Hãy đăng bán sách tại <a href="#/tu">Tủ thông minh</a>.</div>';
  if (cnt) cnt.textContent = sh.total + ' đầu sách';
  paintPager();
  updateCartBar();
}
function paintPager() {
  const el = $('#shoppager'); if (!el) return;
  const sh = S.shop;
  if (sh.pages <= 1) { el.innerHTML = ''; return; }
  el.innerHTML = `${btn('page:' + (sh.page - 1), '‹ Trước', 'g sm')}
   <span class="muted" style="align-self:center;font-size:13px">Trang ${sh.page}/${sh.pages}</span>
   ${btn('page:' + (sh.page + 1), 'Sau ›', 'g sm')}`;
}

export function route() {
  closeSidebar();
  let h = location.hash.replace(/^#\/?/, '') || 'dash';
  const [page] = h.split('/');
  const p = NAV_BY_ID[page] ? page : 'dash';
  renderNav(p);
  updateProg();
  updateCartBar();
  window.scrollTo(0, 0);
  $('#content').innerHTML = VIEWS[p]();
  afterRender(p);
  if (p == 'mua' && !S.shop.books.length && !S.shop.loading) loadShop();
}
export function render() { route(); }
window.addEventListener('hashchange', route);

/* hooks cho store.js */
hooks.render = render;
hooks.paintShop = paintShop;
hooks.afterLoad = () => {
  // refresh danh sách shop khi dữ liệu thay đổi (đặt/hủy/nhận hàng)
  const h = location.hash;
  if (h.includes('mua') && !S.sel && !S.shop.loading) loadShop();
};
