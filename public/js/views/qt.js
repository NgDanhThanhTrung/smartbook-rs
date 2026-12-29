import { btn } from '../ui.js';

export function vQt() {
  return `<div class="hero"><h1>Quy trình hoạt động</h1><p>Người bán gửi sách vào tủ → người mua chọn nhiều cuốn, đặt và thanh toán → nhận sách tại các ngăn bằng một mã QR.</p></div>
 <div class="panel"><h2>Người bán → Tủ → Ứng dụng → Người mua</h2><ol class="flow">${['Người bán: quét ISBN', 'Người bán: xác nhận thông tin và giá', 'Tủ: mở ngăn', 'Người bán: đặt sách', 'Ứng dụng: sách xuất hiện trong tủ', 'Người mua: chọn nhiều sách vào giỏ', 'Người mua: đặt hàng & thanh toán', 'Ứng dụng: cấp một mã QR cho cả đơn', 'Người mua: quét QR tại tủ', 'Tủ: mở tất cả ngăn 30 giây', 'Người mua: nhận sách'].map(x => `<li>${x}</li>`).join('')}</ol></div>`;
}

export function vGt() {
  return `<div class="hero"><h1>Giá trị sản phẩm</h1><p>"Một cuốn sách cũ – Một hành trình tri thức mới."</p></div>
 <div class="card-grid">${[['Tiết kiệm', 'Tiếp cận giáo trình với giá hợp lý, phù hợp sinh viên.'], ['Kết nối', 'Tạo cộng đồng chia sẻ, trao đổi tri thức trong trường.'], ['Tiện lợi', 'Mua bán và nhận sách nhanh chóng qua tủ thông minh.'], ['Bền vững', 'Kéo dài vòng đời sách, giảm lãng phí tài nguyên.']].map(([a, b]) => `<div class="panel" style="margin:0"><h2>${a}</h2><p class="muted" style="font-size:14px">${b}</p></div>`).join('')}</div>
 <div class="panel"><h2>🔒 An tâm khi sử dụng</h2><p class="muted">Mật khẩu được mã hóa an toàn, phiên đăng nhập bảo mật. Mỗi đơn hàng gắn với tài khoản của bạn — chỉ bạn mới xem, thanh toán và nhận sách của đơn đó. Giao dịch ở bản demo hoàn toàn giả lập, không trừ tiền thật.</p></div>`;
}
