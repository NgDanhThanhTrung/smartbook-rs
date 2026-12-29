# Smart Book Cabinet — bản Rust

Full-stack rewrite của demo Smart Book Cabinet: backend Rust + Axum + SQLite, frontend SPA hash-router (không framework) theo bố cục sidebar + topbar.

## Chạy

```bash
cd D:\smartbook-rs
cargo run
# mở http://localhost:8080
```

Yêu cầu: Rust toolchain (windows-gnu) + MinGW gcc. Binary: `target\debug\smartbookcabinet.exe`.

## Tài khoản & phân quyền

- `POST /api/register` / `api/login` / `api/logout` — session cookie `sbc_session` (HttpOnly, 7 ngày)
- Mật khẩu hash **Argon2id**, session token random 32 bytes
- SELL / đặt hàng / thanh toán / nhận sách đều yêu cầu đăng nhập; đơn hàng gắn `user_id`, chỉ chủ đơn mới trả/hủy/nhận được

## Tính năng

- **Nhiều bản sao**: cùng một ISBN có thể nằm ở nhiều ngăn; catalog trả về `stock` = số bản còn trong tủ
- **Seed 24 đầu sách** các ngành (Toán, Lý, Hóa, CNTT, Kinh tế, Ngoại ngữ); 12 ngăn B01–B12 có sẵn hàng, B13–B14 trống để demo bán
- **Catalog phân trang & tìm kiếm server-side**: `GET /api/catalog?q=&major=&page=&limit=` → `{books,total,page,pages}`; `GET /api/stats` trả tổng số + danh sách ngành/môn cho bộ lọc
- **Rate-limit login**: sai 5 lần → khóa 5 phút (cột `failed`, `locked_until` trên `users`)
- **Giỏ hàng / đơn nhiều cuốn**: `POST /api/orders {isbns:[...]}` → 1 đơn gồm nhiều `order_items`, một mã QR mở tất cả ngăn cùng lúc 30 giây
- **Đánh giá sách**: `GET/POST /api/reviews?isbn=` — 1 user 1 review/sách (upsert), hiển thị sao + nhận xét trong modal chi tiết
- **Chợ sách cũ** (`#/market`): user đăng tin bán sách kèm hình thức nhận tiền — `pay_type=bank` (STK) hoặc `qr`; người mua tìm/lọc tin, xem STK/QR + liên hệ, bấm "Báo người bán" → notification cho seller; chủ tin đóng (đã bán) hoặc xóa
- **Theo dõi ngành/môn**: `GET/POST /api/follows` — target `major:X` / `course:Y`; dashboard & trang Mua sách hiện "sách trong ngành bạn"
- **Thông báo**: `GET /api/notifications`, `POST /api/notifications/read` — chuông 🔔 trên topbar; tự tạo khi có người bán sách thuộc ngành/môn bạn theo dõi
- **Lịch sử bán**: `GET /api/sales/mine` — mỗi lần SELL ghi vào bảng `sales`

## API

| Method | Path | Mô tả |
|---|---|---|
| GET | `/api/me` | user hiện tại |
| GET | `/api/catalog?q=&major=&page=&limit=` | danh mục sách phân trang + `stock`, `rating`, `rating_count` |
| GET | `/api/stats` | tổng sách, sách trong tủ, danh sách ngành/môn |
| GET | `/api/follows/books` | sách còn hàng thuộc ngành/môn đang follow |
| GET | `/api/cabinet` | 8 ngăn tủ + trạng thái |
| POST | `/api/sell` `{isbn}` | đăng bán vào ngăn trống đầu tiên (+ ghi sales, báo người follow) |
| POST | `/api/orders` `{isbns:[...]}` hoặc `{isbn}` | đặt hàng nhiều cuốn, giữ sách đến khi hủy hoặc nhận |
| POST | `/api/orders/{id}/pay` | thanh toán giả lập |
| POST | `/api/orders/{id}/cancel` | hủy đơn pending |
| GET | `/api/orders/mine` | đơn của tôi (kèm `items[]`) |
| POST | `/api/cabinet/open` `{order_id}` | mở mọi ngăn của đơn 30 giây (cần đơn paid) |
| POST | `/api/cabinet/collect` `{order_id}` | nhận sách, giải phóng các ngăn |
| GET/POST | `/api/reviews?isbn=` / `{isbn,rating,text}` | danh sách / gửi đánh giá |
| GET/POST | `/api/follows` | danh sách / toggle theo dõi `{target}` |
| GET | `/api/notifications` | thông báo + số chưa đọc |
| POST | `/api/notifications/read` `{id?}` | đánh dấu đã đọc (1 cái hoặc tất cả) |
| GET | `/api/sales/mine` | lịch sử sách đã bán |
| GET/POST | `/api/listings?q=` | chợ sách: danh sách tin / đăng tin `{title,price,pay_type,pay_info,...}` |
| POST | `/api/listings/{id}/interest` | báo người bán (tạo notification) |
| POST | `/api/listings/{id}/close` | chủ tin đánh dấu đã bán |
| POST | `/api/listings/{id}/delete` | chủ tin xóa tin |
| POST | `/api/reset` | reset demo (giữ tài khoản, reviews, follows) |

## Admin

- Biến môi trường `SMARTBOOK_ADMINS="user1:pass1,user2:pass2"` — mỗi cặp `username:password` tạo/nâng quyền `role='admin'` khi khởi động (user đã tồn tại chỉ được gán role admin, mật khẩu giữ nguyên). Hỗ trợ nhiều admin.
- Đăng nhập admin → sidebar hiện mục **Admin** (`#/admin`): tổng quan hệ thống, danh sách user, đơn hàng gần đây.
- API (yêu cầu role=admin, còn lại 403): `GET /api/admin/overview`, `/api/admin/users`, `/api/admin/orders`.

## Database

SQLite file `smartbook.db` (tự tạo, WAL mode, tự migrate khi mở). Bảng: `users`, `sessions`, `catalog`, `cells`, `orders`, `order_items`, `reviews`, `follows`, `notifications`, `sales`, `listings`.

Lưu ý seed: mỗi lần khởi động, các ngăn B01–B12 đang trống sẽ được nạp lại sách mẫu — demo luôn có hàng; sách người dùng tự bán vào ngăn khác không bị ảnh hưởng.

## Test

```bash
cargo test
```

`tests/api_test.rs` — integration test 9 case qua `tower::ServiceExt::oneshot` + SQLite `:memory:`: phân trang catalog, stats, auth sell, luồng đơn nhiều cuốn (đặt→trả→mở→nhận), phân quyền đơn, reviews upsert, follow→notification, rate-limit login, lịch sử bán.

## Deploy lên Render

Repo đã có sẵn `Dockerfile` + `render.yaml` (blueprint). Cách deploy:

1. Push code lên GitHub.
2. Render Dashboard → **New → Blueprint** → chọn repo → Render tự đọc `render.yaml`.
3. Nhập `SMARTBOOK_ADMINS` (format `user:pass,...`) vào env var khi được hỏi.
4. Service listen `0.0.0.0:$PORT` (Render tự cấp PORT). Plan `free` = 512MB RAM, đủ cho app này (~50MB thực tế).

Lưu ý: Render free/starter dùng **ephemeral disk** — `smartbook.db` sẽ reset mỗi lần redeploy/restart. Demo vẫn chạy được (tự seed lại); muốn giữ dữ liệu thật thì gắn **Persistent Disk** (trả phí) hoặc chuyển DB sang Turso/Postgres.

## Cấu trúc

- `src/main.rs` — khởi động Axum, serve `public/`
- `src/db.rs` — schema, migrate, seed, hash Argon2, token
- `src/api.rs` — toàn bộ REST handlers
- `public/` — frontend ES modules: `index.html` (khung), `js/app.js` (bootstrap + hooks), `js/store.js` (state + loadAll), `js/router.js` (hash-router + paint shop/pager), `js/nav.js` (sidebar + theme nav), `js/actions.js` (dispatch `data-a`), `js/notifications.js` (chuông), `js/search.js` (tìm kiếm topbar), `js/theme.js`, `js/api.js`, `js/ui.js` (helpers/giỏ hàng), `js/cabinet.js` (tủ sách), `js/views/` (dash, tu, mua, tk, qt, gt, shared)
