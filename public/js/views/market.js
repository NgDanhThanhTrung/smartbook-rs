import { S, hooks } from '../store.js';
import { api } from '../api.js';
import { $, toast, modal, closeModal, esc, vnd, fmtDate } from '../ui.js';

let items = [], deals = [], q = '', cond = '', pay = '', loading = false, loaded = false, showForm = false, errMsg = '';

const PAY = { bank: '🏦 Chuyển khoản', qr: '🔳 QR code' };
const CONDS = ['Mới 98%', 'Mới 95%', 'Còn mới', 'Cũ nhẹ', 'Cũ, có ghi chú'];
const DEAL_ST = {
  interested: ['Chờ thanh toán', 'warn'],
  paid: ['Đã chuyển khoản', 'paid'],
  done: ['Hoàn tất', 'done'],
  cancelled: ['Đã hủy', ''],
};

export function setMarketQ(v) { q = v; }
export function setMarketFilter(k, v) { if (k == 'cond') cond = v; else pay = v; }
export function toggleForm() { showForm = !showForm; hooks.render?.(); }

export async function loadMarket() {
  if (loading) return;
  loading = true; errMsg = '';
  paint(); paintDeals();
  try {
    const p = new URLSearchParams();
    if (q.trim()) p.set('q', q.trim());
    if (cond) p.set('cond', cond);
    if (pay) p.set('pay', pay);
    const [r, d] = await Promise.all([
      api('/listings' + (p.size ? '?' + p : '')),
      S.U ? api('/deals/mine').catch(() => ({ deals: [] })) : Promise.resolve({ deals: [] }),
    ]);
    items = r.listings || [];
    deals = d.deals || [];
    loaded = true;
  } catch (e) { errMsg = e.message; }
  loading = false;
  paint(); paintDeals();
}

function paint() {
  const el = $('#mktlist'); if (!el) return;
  el.innerHTML = loading && !items.length
    ? '<div class="skel"></div><div class="skel"></div><div class="skel"></div>'
    : errMsg
      ? `<div class="panel empty">${esc(errMsg)}</div>`
      : items.length
        ? `<div class="card-grid">${items.map(card).join('')}</div>`
        : `<div class="panel empty">Chưa có tin nào${q || cond || pay ? ' phù hợp' : ''}. Hãy là người đầu tiên đăng bán sách cũ!</div>`;
}

function card(l) {
  const st = l.status == 'open' ? '<span class="badge paid">Đang bán</span>' : '<span class="badge done">Đã bán</span>';
  const d = dealOf(l.id);
  const dealTag = d ? ` <span class="badge ${DEAL_ST[d.status][1] || ''}">${d.role == 'buy' ? 'Bạn mua' : 'Bạn bán'} · ${DEAL_ST[d.status][0]}</span>` : '';
  return `<div class="ch-card" data-mkt="${l.id}">
    <div class="num">${esc(l.author || 'Sách cũ')} · ${esc(l.cond || '—')}</div>
    <h3>${esc(l.title)}</h3>
    <p>${l.descr ? esc(l.descr.slice(0, 90)) + (l.descr.length > 90 ? '…' : '') : '<i class="muted">Không có mô tả</i>'}</p>
    <p style="margin-top:8px"><b style="color:var(--accent2);font-size:16px">${vnd(l.price)}</b> · ${PAY[l.pay_type] || ''} ${st}${dealTag}</p>
    <p class="muted" style="font-size:12px;margin-top:4px">👤 ${esc(l.username)} · ${fmtDate(l.created_at)}</p>
  </div>`;
}

const dealOf = lid => deals.find(d => d.listing_id == lid && d.status != 'cancelled');

function paintDeals() {
  const el = $('#mktdeals'); if (!el) return;
  if (!S.U) { el.innerHTML = ''; return; }
  const act = deals.filter(d => d.status != 'cancelled');
  el.innerHTML = act.length ? `<div class="panel"><h2>📦 Đơn chợ của tôi (${act.length})</h2>
    ${act.map(d => `<p class="ord" style="cursor:pointer" data-deal="${d.id}">
      <b>${esc(d.title)}</b> · ${vnd(d.price)} · ${PAY[d.pay_type] || ''}<br>
      <small>${d.role == 'buy' ? 'Bạn mua từ ' + esc(d.counterparty) : 'Bạn bán cho ' + esc(d.counterparty)} · <span class="badge ${DEAL_ST[d.status][1] || ''}">${DEAL_ST[d.status][0]}</span> · ${fmtDate(d.updated_at)}</small>
      ${d.status == 'paid' && d.pay_info ? `<br><small class="mono muted">${esc(d.pay_info)}</small>` : ''}
    </p>`).join('')}</div>` : '';
}

export function vMarket() {
  return `<div class="hero"><h1>Chợ sách cũ</h1><p>Mua bán giáo trình trực tiếp giữa sinh viên — đặt mua, chuyển khoản qua STK/QR, người bán xác nhận giao.</p></div>
  <div class="panel">
    <div class="row" style="margin:0">
      <input id="mktq" placeholder="Tìm theo tên sách, tác giả…" value="${esc(q)}" style="flex:1;min-width:200px" aria-label="Tìm tin đăng">
      <select id="mktcond" aria-label="Tình trạng"><option value="">Mọi tình trạng</option>${CONDS.map(c => `<option ${c == cond ? 'selected' : ''}>${c}</option>`).join('')}</select>
      <select id="mktpay" aria-label="Thanh toán"><option value="">Mọi thanh toán</option><option value="bank" ${pay == 'bank' ? 'selected' : ''}>🏦 Chuyển khoản</option><option value="qr" ${pay == 'qr' ? 'selected' : ''}>🔳 QR code</option></select>
      ${S.U ? `<button class="btn sm" data-a="mkt:form">${showForm ? '✕ Đóng form' : '＋ Đăng bán sách'}</button>` : '<span class="muted" style="font-size:13px"><a href="#/tk">Đăng nhập</a> để đăng bán</span>'}
    </div>
    ${showForm ? formHtml() : ''}
  </div>
  <div id="mktdeals"></div>
  <div id="mktlist"><div class="skel"></div></div>`;
}

function formHtml() {
  return `<div class="frm" id="mktform" style="max-width:none;margin-top:14px">
    <div class="row" style="margin:0">
      <input id="mf-title" placeholder="Tên sách *" style="flex:2;min-width:200px">
      <input id="mf-author" placeholder="Tác giả" style="flex:1;min-width:140px">
      <select id="mf-cond" aria-label="Tình trạng">${CONDS.map(c => `<option>${c}</option>`).join('')}</select>
      <input id="mf-price" type="number" min="1000" placeholder="Giá (VNĐ) *" style="width:140px">
    </div>
    <input id="mf-descr" placeholder="Mô tả ngắn: tình trạng, có lời giải không, lý do bán…" maxlength="500">
    <div class="row" style="margin:0">
      <select id="mf-paytype" aria-label="Hình thức nhận tiền">
        <option value="bank">🏦 Chuyển khoản ngân hàng (STK)</option>
        <option value="qr">🔳 QR code</option>
      </select>
      <input id="mf-payinfo" placeholder="Thông tin nhận tiền * — VD: MB Bank 0123456789 – NGUYEN VAN A / QR ngân hàng X" style="flex:1;min-width:240px">
      <input id="mf-contact" placeholder="Liên hệ (SĐT/Zalo) — không bắt buộc" style="flex:1;min-width:160px">
    </div>
    <div class="row" style="margin:0;justify-content:flex-end"><button class="btn sm" data-a="mkt:post">ĐĂNG TIN</button></div>
  </div>`;
}

export async function submitListing() {
  const v = id => { const e = document.getElementById(id); return e ? e.value.trim() : ''; };
  const body = {
    title: v('mf-title'), author: v('mf-author'), cond: v('mf-cond'),
    price: +v('mf-price') || 0, descr: v('mf-descr'),
    pay_type: v('mf-paytype'), pay_info: v('mf-payinfo'), contact: v('mf-contact'),
  };
  try {
    await api('/listings', 'POST', body);
    toast('Đã đăng tin bán sách!');
    showForm = false; q = cond = pay = ''; loaded = false;
    hooks.render?.();
  } catch (e) { toast(e.message); }
}

export async function openListing(id) {
  const l = items.find(x => x.id == id); if (!l) return;
  const mine = l.mine;
  const d = dealOf(l.id);
  modal(`<h3>${esc(l.title)}</h3>
   <p class="muted" style="font-size:13px">${esc(l.author || '')} ${l.cond ? '· ' + esc(l.cond) : ''} · ${esc(l.username)} · ${fmtDate(l.created_at)}</p>
   <p style="font-size:20px;font-weight:800;color:var(--accent2)">${vnd(l.price)}</p>
   ${l.descr ? `<p style="font-size:14px">${esc(l.descr)}</p>` : ''}
   <div class="panel" style="margin:10px 0;background:var(--card2)">
     <b>${PAY[l.pay_type] || 'Thanh toán'}</b>
     <p class="mono" style="font-size:13.5px;margin-top:6px;word-break:break-all">${esc(l.pay_info)}</p>
     ${l.contact ? `<p class="muted" style="font-size:13px;margin-top:6px">Liên hệ: ${esc(l.contact)}</p>` : ''}
     <p class="muted" style="font-size:12px;margin-top:8px">Chuyển khoản/QR xong bấm "Đã chuyển khoản" — người bán xác nhận giao là hoàn tất. Giao dịch demo, không trừ tiền thật.</p>
   </div>
   ${d ? dealBox(d) : ''}
   <div class="row" style="justify-content:flex-end">
     ${!mine && !d && l.status == 'open' && S.U ? `<button class="btn sm" data-mktdeal="${l.id}">TÔI MUỐN MUA</button>` : ''}
     ${!mine && !d && l.status == 'open' && !S.U ? '<a class="btn sm" href="#/tk" style="text-decoration:none">Đăng nhập để mua</a>' : ''}
     ${mine ? `${l.status == 'open' ? `<button class="btn sm" data-mktclose="${l.id}">ĐÃ BÁN — đóng tin</button>` : ''}
          <button class="btn g sm" data-mktdel="${l.id}">Xóa tin</button>` : ''}
     <button class="btn g" id="m-close">Đóng</button>
   </div>`);
  document.getElementById('m-close').onclick = closeModal;
  const dl = document.querySelector('[data-mktdeal]'); if (dl) dl.onclick = () => listingAction('deal', l.id);
  const ic = document.querySelector('[data-mktint]'); if (ic) ic.onclick = () => listingAction('interest', l.id);
  const cl = document.querySelector('[data-mktclose]'); if (cl) cl.onclick = () => listingAction('close', l.id);
  const de = document.querySelector('[data-mktdel]'); if (de) de.onclick = () => listingAction('delete', l.id);
}

function dealBox(d) {
  const [label, cls] = DEAL_ST[d.status] || [d.status, ''];
  let btns = '';
  if (d.status == 'interested' && d.role == 'buy')
    btns = `<button class="btn sm" data-dealact="pay:${d.id}">ĐÃ CHUYỂN KHOẢN</button><button class="btn g sm" data-dealact="cancel:${d.id}">Hủy</button>`;
  else if (d.status == 'paid' && d.role == 'sell')
    btns = `<button class="btn sm" data-dealact="done:${d.id}">XÁC NHẬN ĐÃ GIAO — HOÀN TẤT</button><button class="btn g sm" data-dealact="cancel:${d.id}">Hủy</button>`;
  else if (d.status == 'paid' && d.role == 'buy')
    btns = `<span class="muted" style="font-size:13px">Chờ người bán xác nhận giao hàng…</span><button class="btn g sm" data-dealact="cancel:${d.id}">Hủy đơn</button>`;
  else if (d.status == 'interested' && d.role == 'sell')
    btns = `<span class="muted" style="font-size:13px">Người mua chưa báo chuyển khoản.</span><button class="btn g sm" data-dealact="cancel:${d.id}">Hủy</button>`;
  else if (d.status == 'done')
    btns = '<span class="muted" style="font-size:13px">Giao dịch đã hoàn tất.</span>';
  return `<div class="panel" style="margin:10px 0;background:var(--accent-soft);border-color:var(--accent)">
    <b>Đơn của bạn</b> · ${esc(d.counterparty)} · <span class="badge ${cls}">${label}</span>
    <div class="row" style="margin:8px 0 0">${btns}</div></div>`;
}

async function refreshBell() {
  try { const r = await api('/notifications'); S.bellUnread = r.unread; S.notifs = r.notifications; } catch (e) { }
  hooks.paintBell?.();
}

async function dealAction(act, id) {
  const path = { pay: '/pay', done: '/done', cancel: '/cancel' }[act];
  const msg = { pay: 'Đã báo chuyển khoản cho người bán', done: 'Giao dịch hoàn tất — tin đã đóng', cancel: 'Đã hủy đơn' }[act];
  try {
    await api('/deals/' + id + path, 'POST');
    toast(msg); closeModal(); loaded = false; loadMarket(); refreshBell();
  } catch (e) { toast(e.message); }
}

async function listingAction(kind, id) {
  const path = { interest: '/interest', close: '/close', delete: '/delete', deal: '/deal' }[kind];
  const msg = { interest: 'Đã báo người bán!', close: 'Đã đánh dấu đã bán', delete: 'Đã xóa tin', deal: 'Đã đặt mua — chờ thanh toán' }[kind];
  try {
    await api('/listings/' + id + path, 'POST');
    toast(msg); closeModal(); loaded = false; loadMarket(); refreshBell();
  } catch (e) { toast(e.message); }
}

/* click ủy quyền */
document.addEventListener('click', e => {
  const t = e.target.closest('[data-mkt]'); if (t) { openListing(+t.dataset.mkt); return; }
  const dd = e.target.closest('[data-deal]'); if (dd) { openDeal(+dd.dataset.deal); return; }
  const da = e.target.closest('[data-dealact]'); if (da) {
    const [act, id] = da.dataset.dealact.split(':'); dealAction(act, +id);
  }
});

async function openDeal(id) {
  const d = deals.find(x => x.id == id); if (!d) return;
  const [label, cls] = DEAL_ST[d.status] || [d.status, ''];
  modal(`<h3>${esc(d.title)}</h3>
   <p class="muted" style="font-size:13px">${d.role == 'buy' ? 'Bạn mua từ ' : 'Bạn bán cho '}${esc(d.counterparty)} · ${vnd(d.price)} · ${PAY[d.pay_type] || ''}</p>
   <p><span class="badge ${cls}">${label}</span> <small class="muted">cập nhật ${fmtDate(d.updated_at)}</small></p>
   ${d.pay_info ? `<div class="panel" style="margin:10px 0;background:var(--card2)"><b>${PAY[d.pay_type]}</b><p class="mono" style="font-size:13.5px;margin-top:6px;word-break:break-all">${esc(d.pay_info)}</p></div>` : ''}
   ${d.status == 'interested' && d.role == 'buy' ? '<p class="muted" style="font-size:13px">Chuyển khoản theo thông tin trên rồi bấm "Đã chuyển khoản".</p>' : ''}
   <div class="row" style="justify-content:flex-end">
     ${d.status == 'interested' && d.role == 'buy' ? `<button class="btn sm" data-dealact="pay:${d.id}">ĐÃ CHUYỂN KHOẢN</button>` : ''}
     ${d.status == 'paid' && d.role == 'sell' ? `<button class="btn sm" data-dealact="done:${d.id}">XÁC NHẬN ĐÃ GIAO — HOÀN TẤT</button>` : ''}
     ${['interested', 'paid'].includes(d.status) ? `<button class="btn g sm" data-dealact="cancel:${d.id}">Hủy đơn</button>` : ''}
     <button class="btn g" id="m-close">Đóng</button>
   </div>`);
  document.getElementById('m-close').onclick = closeModal;
  // nút data-dealact do listener ủy quyền ở trên xử lý
}
