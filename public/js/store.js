import { api } from './api.js';

export const S = {
  U: null,
  cells: [],
  orders: [],
  follows: [],
  followBooks: [],
  sales: [],
  notifs: [],
  stats: null,
  scr: { v: 'off' },
  sel: null,
  left: 0,
  timer: null,
  shopQ: '',
  shopMajor: '',
  shopPage: 1,
  shop: { books: [], total: 0, page: 1, pages: 1, loading: false },
  cart: [],
  bootedF: false,
  reviewData: null,
  bookModalIsbn: null,
  bellUnread: 0,
  catCache: new Map(), // isbn -> book (catalog/cells/followed/shop)
};

export const hooks = {};

export function rememberBooks(list) {
  for (const b of list || []) if (b && b.isbn) S.catCache.set(b.isbn, b);
}

export function bookByIsbn(isbn) {
  if (S.catCache.has(isbn)) return S.catCache.get(isbn);
  for (const c of S.cells) if (c.book && c.book.isbn === isbn) return c.book;
  return null;
}

export async function loadAll() {
  if (!S.bootedF) {
    document.getElementById('content').innerHTML =
      '<div class="skel"></div><div class="skel"></div><div class="skel"></div>';
    S.bootedF = true;
  }
  try {
    const [me, st, cab] = await Promise.all([api('/me'), api('/stats'), api('/cabinet')]);
    S.U = me.user;
    S.stats = st;
    S.cells = cab;
    rememberBooks(cab.map(c => c.book).filter(Boolean));
    if (S.U) {
      const [om, fo, fb, no, sa] = await Promise.all([
        api('/orders/mine'), api('/follows'), api('/follows/books'), api('/notifications'), api('/sales/mine'),
      ]);
      S.orders = om.orders;
      S.follows = fo.follows;
      S.followBooks = fb.books || [];
      rememberBooks(S.followBooks);
      S.notifs = no.notifications;
      S.bellUnread = no.unread;
      S.sales = sa.sales;
    } else {
      S.orders = []; S.follows = []; S.followBooks = []; S.notifs = []; S.sales = []; S.bellUnread = 0;
    }
  } catch (e) { hooks.toast?.(e.message); }
  hooks.render?.();
  hooks.paintBell?.();
  hooks.afterLoad?.();
}

export function reset() {
  S.scr = { v: 'off' }; S.sel = null; S.shopQ = ''; S.shopMajor = ''; S.shopPage = 1;
  S.cart = []; clearInterval(S.timer);
  S.shop = { books: [], total: 0, page: 1, pages: 1, loading: false };
  loadAll();
}
