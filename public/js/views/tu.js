import { cab, screen } from '../cabinet.js';

export function vTu() {
  return `<div class="hero"><h1>Tủ thông minh</h1><p>Mô phỏng màn hình tủ sách và máy quét QR/ISBN ngay tại chỗ.</p></div>
 <div class="two"><div>${cab(screen())}</div><div class="panel"><h2>Thử theo thứ tự</h2><p>1. SELL để gửi <b>Kinh tế học vi mô</b> (ISBN 9786040000202) vào ngăn trống.<br>2. Sang <a href="#/mua">Mua sách</a> để đặt và thanh toán — có thể chọn nhiều cuốn.<br>3. Quay lại đây, chọn RECEIVE để nhận sách.</p><p class="muted" style="font-size:14px">Xanh: có sách. Vàng: đặt trước. Xám: trống. Cửa bật ra: đang mở. Một đơn có thể mở nhiều ngăn cùng lúc.</p></div></div>`;
}
