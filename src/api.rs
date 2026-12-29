use crate::{db, AppState};
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

fn err<T>(code: StatusCode, msg: &str) -> Result<T, (StatusCode, String)> {
    Err((code, msg.to_string()))
}

fn ioerr(e: rusqlite::Error) -> (StatusCode, String) {
    eprintln!("db error: {e}");
    (StatusCode::INTERNAL_SERVER_ERROR, "Lỗi máy chủ".into())
}

#[derive(Serialize, Clone)]
struct BookJson {
    isbn: String,
    title: String,
    author: String,
    course: String,
    major: String,
    edition: String,
    cond: String,
    price: i64,
    stock: i64,
    rating: f64,
    rating_count: i64,
}

#[derive(Serialize)]
struct CellJson {
    id: String,
    status: String,
    open: bool,
    book: Option<BookJson>,
}

#[derive(Serialize)]
struct OrderItemJson {
    isbn: String,
    cell_id: String,
    book: Option<BookJson>,
}

#[derive(Serialize)]
struct OrderJson {
    id: String,
    status: String,
    created_at: i64,
    items: Vec<OrderItemJson>,
}

#[derive(Serialize)]
struct ReviewJson {
    isbn: String,
    username: String,
    rating: i64,
    text: String,
    created_at: i64,
}

#[derive(Serialize)]
struct NotificationJson {
    id: i64,
    kind: String,
    body: String,
    link: Option<String>,
    read: bool,
    created_at: i64,
}

#[derive(Serialize)]
struct SaleJson {
    id: i64,
    isbn: String,
    cell_id: String,
    created_at: i64,
    book: Option<BookJson>,
}

#[derive(Deserialize)]
struct Creds {
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct IsbnIn {
    isbn: String,
}

#[derive(Deserialize)]
struct OrdersIn {
    isbn: Option<String>,
    isbns: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct OrderIn {
    order_id: String,
}

#[derive(Deserialize)]
struct ReviewIn {
    isbn: String,
    rating: i64,
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
struct FollowIn {
    target: String,
}

#[derive(Deserialize)]
struct ReadIn {
    id: Option<i64>,
}

#[derive(Deserialize)]
struct IsbnQuery {
    isbn: String,
}

#[derive(Deserialize)]
struct CatalogQuery {
    #[serde(default)]
    q: String,
    #[serde(default)]
    major: String,
    #[serde(default)]
    page: Option<i64>,
    #[serde(default)]
    limit: Option<i64>,
}

fn user(headers: &HeaderMap, db: &Connection) -> Option<(i64, String)> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    let tok = raw
        .split(';')
        .filter_map(|p| p.trim().strip_prefix("sbc_session="))
        .next()?;
    let row = db
        .query_row(
            "SELECT s.user_id, s.expires_at, u.username FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.token=?1",
            [tok],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?)),
        )
        .ok()?;
    if row.1 < db::now() {
        let _ = db.execute("DELETE FROM sessions WHERE token=?1", [tok]);
        return None;
    }
    Some((row.0, row.2))
}

fn need_user(
    headers: &HeaderMap,
    db: &Connection,
) -> Result<(i64, String), (StatusCode, String)> {
    user(headers, db).ok_or((StatusCode::UNAUTHORIZED, "Vui lòng đăng nhập".into()))
}

fn book_row(r: &rusqlite::Row) -> rusqlite::Result<BookJson> {
    Ok(BookJson {
        isbn: r.get(0)?,
        title: r.get(1)?,
        author: r.get(2)?,
        course: r.get(3)?,
        major: r.get(4)?,
        edition: r.get(5)?,
        cond: r.get(6)?,
        price: r.get(7)?,
        stock: 0,
        rating: 0.0,
        rating_count: 0,
    })
}

const BOOK_COLS: &str = "isbn,title,author,course,major,edition,cond,price";
const KBOOK_COLS: &str = "k.isbn,k.title,k.author,k.course,k.major,k.edition,k.cond,k.price";

fn stock_of(db: &Connection, isbn: &str) -> i64 {
    db.query_row(
        "SELECT COUNT(*) FROM cells WHERE isbn=?1 AND order_id IS NULL",
        [isbn],
        |r| r.get(0),
    )
    .unwrap_or(0)
}

fn rating_of(db: &Connection, isbn: &str) -> (f64, i64) {
    db.query_row(
        "SELECT COALESCE(AVG(rating),0), COUNT(*) FROM reviews WHERE isbn=?1",
        [isbn],
        |r| Ok((r.get::<_, f64>(0)?, r.get::<_, i64>(1)?)),
    )
    .unwrap_or((0.0, 0))
}

fn enrich(db: &Connection, mut b: BookJson) -> BookJson {
    b.stock = stock_of(db, &b.isbn);
    let (avg, cnt) = rating_of(db, &b.isbn);
    b.rating = (avg * 10.0).round() / 10.0;
    b.rating_count = cnt;
    b
}

fn session_cookie(token: &str, max_age: i64) -> String {
    format!("sbc_session={token}; HttpOnly; Path=/; SameSite=Lax; Max-Age={max_age}")
}

fn login_response(uid: i64, name: &str, role: &str, token: &str) -> Response {
    (
        StatusCode::OK,
        [(header::SET_COOKIE, session_cookie(token, 604800))],
        Json(json!({"user": {"id": uid, "username": name, "role": role}})),
    )
        .into_response()
}

async fn register(
    State(s): State<Arc<AppState>>,
    Json(b): Json<Creds>,
) -> Result<Response, (StatusCode, String)> {
    let username = b.username.trim().to_string();
    if username.len() < 3 || b.password.len() < 6 {
        return err(StatusCode::BAD_REQUEST, "Tên ≥3 ký tự, mật khẩu ≥6 ký tự");
    }
    let db = s.db.lock().unwrap();
    let exists: bool = db
        .query_row(
            "SELECT COUNT(*)>0 FROM users WHERE username=?1",
            [&username],
            |r| r.get(0),
        )
        .map_err(ioerr)?;
    if exists {
        return err(StatusCode::CONFLICT, "Tên đăng nhập đã tồn tại");
    }
    let hash = db::hash_password(&b.password)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hash".into()))?;
    db.execute(
        "INSERT INTO users(username,pass_hash,created_at) VALUES(?1,?2,?3)",
        params![username, hash, db::now()],
    )
    .map_err(ioerr)?;
    let uid = db.last_insert_rowid();
    let tok = db::new_token();
    db.execute(
        "INSERT INTO sessions(token,user_id,expires_at) VALUES(?1,?2,?3)",
        params![tok, uid, db::now() + 604800],
    )
    .map_err(ioerr)?;
    Ok(login_response(uid, &username, "user", &tok))
}

async fn login(
    State(s): State<Arc<AppState>>,
    Json(b): Json<Creds>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let _ = db.execute("DELETE FROM sessions WHERE expires_at < ?1", [db::now()]);
    let row = db
        .query_row(
            "SELECT id,pass_hash,username,role,failed,locked_until FROM users WHERE username=?1",
            [b.username.trim()],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, i64>(5)?,
                ))
            },
        )
        .optional()
        .map_err(ioerr)?;
    let Some((uid, hash, name, role, failed, locked_until)) = row else {
        return err(StatusCode::UNAUTHORIZED, "Sai tên đăng nhập hoặc mật khẩu");
    };
    let now = db::now();
    if locked_until > now {
        return err(
            StatusCode::TOO_MANY_REQUESTS,
            "Sai quá nhiều lần — tài khoản tạm khóa 5 phút",
        );
    }
    if !db::verify_password(&b.password, &hash) {
        let f = failed + 1;
        if f >= 5 {
            db.execute(
                "UPDATE users SET failed=0, locked_until=?1 WHERE id=?2",
                params![now + 300, uid],
            )
            .map_err(ioerr)?;
            return err(
                StatusCode::TOO_MANY_REQUESTS,
                "Sai quá nhiều lần — tài khoản tạm khóa 5 phút",
            );
        }
        db.execute("UPDATE users SET failed=?1 WHERE id=?2", params![f, uid])
            .map_err(ioerr)?;
        return err(StatusCode::UNAUTHORIZED, "Sai tên đăng nhập hoặc mật khẩu");
    }
    db.execute("UPDATE users SET failed=0, locked_until=0 WHERE id=?1", [uid])
        .map_err(ioerr)?;
    let tok = db::new_token();
    db.execute(
        "INSERT INTO sessions(token,user_id,expires_at) VALUES(?1,?2,?3)",
        params![tok, uid, db::now() + 604800],
    )
    .map_err(ioerr)?;
    Ok(login_response(uid, &name, &role, &tok))
}

async fn logout(State(s): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let db = s.db.lock().unwrap();
    if let Some(raw) = headers.get(header::COOKIE).and_then(|v| v.to_str().ok()) {
        if let Some(tok) = raw
            .split(';')
            .filter_map(|p| p.trim().strip_prefix("sbc_session="))
            .next()
        {
            let _ = db.execute("DELETE FROM sessions WHERE token=?1", [tok]);
        }
    }
    (
        StatusCode::OK,
        [(header::SET_COOKIE, "sbc_session=; HttpOnly; Path=/; Max-Age=0")],
        Json(json!({"ok": true})),
    )
        .into_response()
}

async fn me(State(s): State<Arc<AppState>>, headers: HeaderMap) -> Json<serde_json::Value> {
    let db = s.db.lock().unwrap();
    match user(&headers, &db) {
        Some((id, username)) => {
            let role: String = db
                .query_row("SELECT role FROM users WHERE id=?1", [id], |r| r.get(0))
                .unwrap_or_else(|_| "user".into());
            Json(json!({"user": {"id": id, "username": username, "role": role}}))
        }
        None => Json(json!({"user": null})),
    }
}

fn need_admin(
    headers: &HeaderMap,
    db: &Connection,
) -> Result<(i64, String), (StatusCode, String)> {
    let (uid, name) = need_user(headers, db)?;
    let role: String = db
        .query_row("SELECT role FROM users WHERE id=?1", [uid], |r| r.get(0))
        .unwrap_or_default();
    if role != "admin" {
        return err(StatusCode::FORBIDDEN, "Cần quyền admin");
    }
    Ok((uid, name))
}

const CATALOG_WHERE: &str = "WHERE (?1='' OR title LIKE '%'||?1||'%' OR author LIKE '%'||?1||'%' OR course LIKE '%'||?1||'%' OR major LIKE '%'||?1||'%' OR isbn LIKE '%'||?1||'%')
       AND (?2='' OR major=?2)";

async fn catalog(
    State(s): State<Arc<AppState>>,
    Query(q): Query<CatalogQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let needle = q.q.trim().to_string();
    let major = q.major.trim().to_string();
    let page = q.page.unwrap_or(1).max(1);
    let limit = q.limit.unwrap_or(12).clamp(1, 50);
    let total: i64 = db
        .query_row(
            &format!("SELECT COUNT(*) FROM catalog {CATALOG_WHERE}"),
            params![needle, major],
            |r| r.get(0),
        )
        .map_err(ioerr)?;
    let pages = ((total + limit - 1) / limit).max(1);
    let offset = (page.min(pages) - 1) * limit;
    let mut st = db
        .prepare(&format!(
            "SELECT {BOOK_COLS} FROM catalog {CATALOG_WHERE} ORDER BY title LIMIT ?3 OFFSET ?4"
        ))
        .map_err(ioerr)?;
    let rows = st
        .query_map(params![needle, major, limit, offset], book_row)
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    let books: Vec<BookJson> = rows.into_iter().map(|b| enrich(&db, b)).collect();
    Ok(Json(json!({
        "books": books,
        "total": total,
        "page": page.min(pages),
        "pages": pages,
        "limit": limit,
    })))
}

async fn stats(State(s): State<Arc<AppState>>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let catalog_total: i64 = db
        .query_row("SELECT COUNT(*) FROM catalog", [], |r| r.get(0))
        .map_err(ioerr)?;
    let in_cabinet: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM cells WHERE isbn IS NOT NULL AND order_id IS NULL",
            [],
            |r| r.get(0),
        )
        .map_err(ioerr)?;
    let cells_total: i64 = db
        .query_row("SELECT COUNT(*) FROM cells", [], |r| r.get(0))
        .map_err(ioerr)?;
    let mut st = db
        .prepare("SELECT DISTINCT major FROM catalog ORDER BY major")
        .map_err(ioerr)?;
    let majors = st
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    let mut st = db
        .prepare("SELECT DISTINCT course FROM catalog ORDER BY course")
        .map_err(ioerr)?;
    let courses = st
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    Ok(Json(json!({
        "catalog_total": catalog_total,
        "in_cabinet": in_cabinet,
        "cells_total": cells_total,
        "majors": majors,
        "courses": courses,
    })))
}

fn book_by_isbn(db: &Connection, isbn: &str) -> Option<BookJson> {
    let b = db
        .query_row(
            &format!("SELECT {BOOK_COLS} FROM catalog WHERE isbn=?1"),
            [isbn],
            book_row,
        )
        .optional()
        .ok()??;
    Some(enrich(db, b))
}

async fn cabinet(State(s): State<Arc<AppState>>) -> Result<Json<Vec<CellJson>>, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let mut st = db
        .prepare(&format!(
            "SELECT c.id, c.isbn, c.order_id, c.open_until, {KBOOK_COLS} \
             FROM cells c LEFT JOIN catalog k ON k.isbn=c.isbn \
             ORDER BY c.id"
        ))
        .map_err(ioerr)?;
    let rows = st
        .query_map([], |r| {
            let isbn: Option<String> = r.get(1)?;
            let order_id: Option<String> = r.get(2)?;
            let open_until: i64 = r.get(3)?;
            let book = match &isbn {
                Some(i) => book_by_isbn(&db, i),
                None => None,
            };
            let status = if isbn.is_none() {
                "empty"
            } else if order_id.is_some() {
                "res"
            } else {
                "full"
            };
            Ok(CellJson {
                id: r.get(0)?,
                status: status.to_string(),
                open: open_until > db::now(),
                book,
            })
        })
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    Ok(Json(rows))
}

fn notify_followers(db: &Connection, seller: i64, isbn: &str) {
    let Some(b) = book_by_isbn(db, isbn) else { return };
    let mut targets: Vec<(i64, String)> = Vec::new();
    for t in [format!("course:{}", b.course), format!("major:{}", b.major)] {
        let mut st = match db.prepare("SELECT user_id FROM follows WHERE target=?1") {
            Ok(s) => s,
            Err(_) => continue,
        };
        if let Ok(rows) = st.query_map([&t], |r| r.get::<_, i64>(0)) {
            for uid in rows.flatten() {
                if uid != seller && !targets.iter().any(|(u, _)| *u == uid) {
                    targets.push((uid, t.clone()));
                }
            }
        };
    }
    for (uid, _) in targets {
        let _ = db.execute(
            "INSERT INTO notifications(user_id,kind,body,link,created_at) VALUES(?1,'sale',?2,'#/mua',?3)",
            params![
                uid,
                format!("Sách \"{}\" ({}) vừa được đăng bán vào tủ", b.title, b.course),
                db::now()
            ],
        );
    }
}

async fn sell(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(b): Json<IsbnIn>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    let exists: bool = db
        .query_row(
            "SELECT COUNT(*)>0 FROM catalog WHERE isbn=?1",
            [&b.isbn],
            |r| r.get(0),
        )
        .map_err(ioerr)?;
    if !exists {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy mã ISBN này");
    }
    let cell: Option<String> = db
        .query_row(
            "SELECT id FROM cells WHERE isbn IS NULL ORDER BY id LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(ioerr)?;
    let Some(cell) = cell else {
        return err(StatusCode::CONFLICT, "Tủ đã đầy");
    };
    db.execute(
        "UPDATE cells SET isbn=?1, order_id=NULL, open_until=0 WHERE id=?2",
        params![b.isbn, cell],
    )
    .map_err(ioerr)?;
    let _ = db.execute(
        "INSERT INTO sales(isbn,cell_id,seller_id,created_at) VALUES(?1,?2,?3,?4)",
        params![b.isbn, cell, uid, db::now()],
    );
    notify_followers(&db, uid, &b.isbn);
    Ok(Json(json!({"ok": true, "cell": cell})).into_response())
}

// ---------- orders ----------

#[derive(Clone)]
struct OrderRow {
    id: String,
    user_id: i64,
    status: String,
    created_at: i64,
}

fn load_order(db: &Connection, id: &str) -> Option<OrderRow> {
    db.query_row(
        "SELECT id,user_id,status,created_at FROM orders WHERE id=?1",
        [id],
        |r| {
            Ok(OrderRow {
                id: r.get(0)?,
                user_id: r.get(1)?,
                status: r.get(2)?,
                created_at: r.get(3)?,
            })
        },
    )
    .optional()
    .ok()?
}

fn order_items(db: &Connection, order_id: &str) -> Vec<OrderItemJson> {
    let mut st = match db.prepare(
        "SELECT oi.isbn, oi.cell_id FROM order_items oi WHERE oi.order_id=?1 ORDER BY oi.cell_id",
    ) {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };
    st.query_map([order_id], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })
    .map(|rows| {
        rows.flatten()
            .map(|(isbn, cell_id)| OrderItemJson {
                book: book_by_isbn(db, &isbn),
                isbn,
                cell_id,
            })
            .collect()
    })
    .unwrap_or_default()
}

fn order_json_fallback_items(db: &Connection, o: &OrderRow) -> Vec<OrderItemJson> {
    // Đơn cũ tạo trước khi có order_items
    let items = order_items(db, &o.id);
    if !items.is_empty() {
        return items;
    }
    if let Ok((isbn, cell_id)) = db.query_row(
        "SELECT isbn,cell_id FROM orders WHERE id=?1",
        [&o.id],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
    ) {
        return vec![OrderItemJson {
            book: book_by_isbn(db, &isbn),
            isbn,
            cell_id,
        }];
    }
    Vec::new()
}

fn order_out(db: &Connection, o: &OrderRow) -> OrderJson {
    OrderJson {
        id: o.id.clone(),
        status: o.status.clone(),
        created_at: o.created_at,
        items: order_json_fallback_items(db, o),
    }
}

fn order_cells(db: &Connection, order_id: &str) -> Vec<String> {
    let mut st = match db.prepare("SELECT cell_id FROM order_items WHERE order_id=?1") {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };
    st.query_map([order_id], |r| r.get::<_, String>(0))
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default()
}

async fn create_order(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(b): Json<OrdersIn>,
) -> Result<Response, (StatusCode, String)> {
    let mut isbns: Vec<String> = b.isbns.unwrap_or_default();
    if isbns.is_empty() {
        if let Some(i) = b.isbn {
            isbns.push(i);
        }
    }
    isbns.retain(|i| !i.trim().is_empty());
    if isbns.is_empty() {
        return err(StatusCode::BAD_REQUEST, "Chưa chọn sách nào");
    }
    if isbns.len() > 20 {
        return err(StatusCode::BAD_REQUEST, "Tối đa 20 cuốn mỗi đơn");
    }
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;

    // Đếm số lượng yêu cầu mỗi ISBN và kiểm tra tồn kho
    let mut want: Vec<(String, i64)> = Vec::new();
    for isbn in &isbns {
        if let Some(e) = want.iter_mut().find(|(i, _)| i == isbn) {
            e.1 += 1;
        } else {
            want.push((isbn.clone(), 1));
        }
    }
    let mut picked: Vec<(String, String)> = Vec::new(); // (isbn, cell_id)
    for (isbn, qty) in &want {
        let avail: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM cells WHERE isbn=?1 AND order_id IS NULL",
                [isbn],
                |r| r.get(0),
            )
            .map_err(ioerr)?;
        if avail < *qty {
            let title = book_by_isbn(&db, isbn)
                .map(|b| b.title)
                .unwrap_or_else(|| isbn.clone());
            return err(
                StatusCode::CONFLICT,
                &format!("\"{title}\" chỉ còn {avail} bản trong tủ"),
            );
        }
        let mut st = db
            .prepare(
                "SELECT id FROM cells WHERE isbn=?1 AND order_id IS NULL ORDER BY id LIMIT ?2",
            )
            .map_err(ioerr)?;
        let cells: Vec<String> = st
            .query_map(params![isbn, qty], |r| r.get(0))
            .map_err(ioerr)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(ioerr)?;
        for cell in cells {
            picked.push((isbn.clone(), cell));
        }
    }

    let n: i64 = db
        .query_row("SELECT COUNT(*) FROM orders", [], |r| r.get(0))
        .map_err(ioerr)?;
    let id = format!("SB{:04}", 1001 + n);
    let first = picked.first().cloned().unwrap();
    db.execute(
        "INSERT INTO orders(id,user_id,isbn,cell_id,status,created_at) VALUES(?1,?2,?3,?4,'pending',?5)",
        params![id, uid, first.0, first.1, db::now()],
    )
    .map_err(ioerr)?;
    for (isbn, cell) in &picked {
        db.execute(
            "INSERT INTO order_items(order_id,cell_id,isbn) VALUES(?1,?2,?3)",
            params![id, cell, isbn],
        )
        .map_err(ioerr)?;
        db.execute(
            "UPDATE cells SET order_id=?1 WHERE id=?2",
            params![id, cell],
        )
        .map_err(ioerr)?;
    }
    let o = load_order(&db, &id).unwrap();
    Ok(Json(order_out(&db, &o)).into_response())
}

async fn pay_order(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    let Some(o) = load_order(&db, &id) else {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy đơn");
    };
    if o.user_id != uid {
        return err(StatusCode::FORBIDDEN, "Không phải đơn của bạn");
    }
    if o.status != "pending" {
        return err(StatusCode::CONFLICT, "Đơn không ở trạng thái chờ thanh toán");
    }
    db.execute("UPDATE orders SET status='paid' WHERE id=?1", [&id])
        .map_err(ioerr)?;
    let o = load_order(&db, &id).unwrap();
    Ok(Json(order_out(&db, &o)).into_response())
}

async fn cancel_order(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    let Some(o) = load_order(&db, &id) else {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy đơn");
    };
    if o.user_id != uid {
        return err(StatusCode::FORBIDDEN, "Không phải đơn của bạn");
    }
    if o.status != "pending" {
        return err(StatusCode::CONFLICT, "Chỉ hủy được đơn chưa thanh toán");
    }
    db.execute("UPDATE orders SET status='cancelled' WHERE id=?1", [&id])
        .map_err(ioerr)?;
    for cell in order_cells(&db, &id) {
        db.execute(
            "UPDATE cells SET order_id=NULL WHERE order_id=?1 AND id=?2",
            params![id, cell],
        )
        .map_err(ioerr)?;
    }
    Ok(Json(json!({"ok": true})).into_response())
}

async fn my_orders(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    let mut st = db
        .prepare("SELECT id,user_id,status,created_at FROM orders WHERE user_id=?1 ORDER BY created_at DESC")
        .map_err(ioerr)?;
    let rows = st
        .query_map([uid], |r| {
            Ok(OrderRow {
                id: r.get(0)?,
                user_id: r.get(1)?,
                status: r.get(2)?,
                created_at: r.get(3)?,
            })
        })
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    Ok(Json(json!({"orders": rows.iter().map(|o| order_out(&db, o)).collect::<Vec<_>>()})).into_response())
}

async fn open_cell(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(b): Json<OrderIn>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    let Some(o) = load_order(&db, &b.order_id) else {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy đơn");
    };
    if o.user_id != uid {
        return err(StatusCode::FORBIDDEN, "Không phải đơn của bạn");
    }
    if o.status != "paid" {
        return err(StatusCode::CONFLICT, "Đơn chưa thanh toán hoặc đã hoàn tất");
    }
    let cells = order_cells(&db, &o.id);
    if cells.is_empty() {
        return err(StatusCode::CONFLICT, "Đơn không có sách");
    }
    let now = db::now();
    let open_until: i64 = db
        .query_row(
            "SELECT open_until FROM cells WHERE id=?1",
            [&cells[0]],
            |r| r.get(0),
        )
        .map_err(ioerr)?;
    if open_until > now {
        return err(StatusCode::CONFLICT, "Ngăn đang mở");
    }
    for cell in &cells {
        db.execute(
            "UPDATE cells SET open_until=?1 WHERE id=?2",
            params![now + 30, cell],
        )
        .map_err(ioerr)?;
    }
    Ok(Json(json!({"ok": true, "cells": cells, "seconds": 30})).into_response())
}

async fn collect(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(b): Json<OrderIn>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    let Some(o) = load_order(&db, &b.order_id) else {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy đơn");
    };
    if o.user_id != uid {
        return err(StatusCode::FORBIDDEN, "Không phải đơn của bạn");
    }
    if o.status != "paid" {
        return err(StatusCode::CONFLICT, "Đơn không hợp lệ");
    }
    let cells = order_cells(&db, &o.id);
    if cells.is_empty() {
        return err(StatusCode::CONFLICT, "Đơn không có sách");
    }
    let now = db::now();
    let mut st = db
        .prepare("SELECT open_until FROM cells WHERE id=?1")
        .map_err(ioerr)?;
    for cell in &cells {
        let open_until: i64 = st
            .query_row([cell], |r| r.get(0))
            .map_err(ioerr)?;
        if open_until <= now {
            return err(StatusCode::CONFLICT, "Hết thời gian mở ngăn");
        }
    }
    db.execute("UPDATE orders SET status='done' WHERE id=?1", [&o.id])
        .map_err(ioerr)?;
    for cell in &cells {
        db.execute(
            "UPDATE cells SET isbn=NULL, order_id=NULL, open_until=0 WHERE id=?1",
            [cell],
        )
        .map_err(ioerr)?;
    }
    Ok(Json(json!({"ok": true})).into_response())
}

// ---------- reviews ----------

async fn list_reviews(
    State(s): State<Arc<AppState>>,
    Query(q): Query<IsbnQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (avg, cnt): (f64, i64) = db
        .query_row(
            "SELECT COALESCE(AVG(rating),0), COUNT(*) FROM reviews WHERE isbn=?1",
            [&q.isbn],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap_or((0.0, 0));
    let mut st = db
        .prepare(
            "SELECT r.isbn, u.username, r.rating, r.text, r.created_at
             FROM reviews r JOIN users u ON u.id=r.user_id
             WHERE r.isbn=?1 ORDER BY r.created_at DESC LIMIT 50",
        )
        .map_err(ioerr)?;
    let reviews = st
        .query_map([&q.isbn], |r| {
            Ok(ReviewJson {
                isbn: r.get(0)?,
                username: r.get(1)?,
                rating: r.get(2)?,
                text: r.get(3)?,
                created_at: r.get(4)?,
            })
        })
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    Ok(Json(json!({
        "avg": (avg * 10.0).round() / 10.0,
        "count": cnt,
        "reviews": reviews,
    })))
}

async fn add_review(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(b): Json<ReviewIn>,
) -> Result<Response, (StatusCode, String)> {
    if !(1..=5).contains(&b.rating) {
        return err(StatusCode::BAD_REQUEST, "Đánh giá từ 1 đến 5 sao");
    }
    if b.text.trim().chars().count() > 1000 {
        return err(StatusCode::BAD_REQUEST, "Nhận xét tối đa 1000 ký tự");
    }
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    let exists: bool = db
        .query_row(
            "SELECT COUNT(*)>0 FROM catalog WHERE isbn=?1",
            [&b.isbn],
            |r| r.get(0),
        )
        .map_err(ioerr)?;
    if !exists {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy sách");
    }
    db.execute(
        "INSERT INTO reviews(isbn,user_id,rating,text,created_at) VALUES(?1,?2,?3,?4,?5)
         ON CONFLICT(isbn,user_id) DO UPDATE SET rating=excluded.rating, text=excluded.text, created_at=excluded.created_at",
        params![b.isbn, uid, b.rating, b.text.trim(), db::now()],
    )
    .map_err(ioerr)?;
    Ok(Json(json!({"ok": true})).into_response())
}

// ---------- follows ----------

async fn list_follows(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let Some((uid, _)) = user(&headers, &db) else {
        return Ok(Json(json!({"follows": []})));
    };
    let mut st = db
        .prepare("SELECT target FROM follows WHERE user_id=?1")
        .map_err(ioerr)?;
    let follows = st
        .query_map([uid], |r| r.get::<_, String>(0))
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    Ok(Json(json!({"follows": follows})))
}

// Sách trong các ngành/môn user đang follow, còn hàng trong tủ
async fn followed_books(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let Some((uid, _)) = user(&headers, &db) else {
        return Ok(Json(json!({"books": []})));
    };
    let mut st = db
        .prepare("SELECT target FROM follows WHERE user_id=?1")
        .map_err(ioerr)?;
    let targets = st
        .query_map([uid], |r| r.get::<_, String>(0))
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    if targets.is_empty() {
        return Ok(Json(json!({"books": []})));
    }
    let majors: Vec<String> = targets
        .iter()
        .filter(|t| t.starts_with("major:"))
        .map(|t| t[6..].to_string())
        .collect();
    let courses: Vec<String> = targets
        .iter()
        .filter(|t| t.starts_with("course:"))
        .map(|t| t[7..].to_string())
        .collect();
    let mut st = db
        .prepare(&format!("SELECT {BOOK_COLS} FROM catalog"))
        .map_err(ioerr)?;
    let rows = st
        .query_map([], book_row)
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    let mut books: Vec<BookJson> = rows
        .into_iter()
        .filter(|b| majors.contains(&b.major) || courses.contains(&b.course))
        .map(|b| enrich(&db, b))
        .filter(|b| b.stock > 0)
        .collect();
    books.sort_by(|a, b| b.stock.cmp(&a.stock).then(a.title.cmp(&b.title)));
    books.truncate(12);
    Ok(Json(json!({"books": books})))
}

async fn toggle_follow(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(b): Json<FollowIn>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    if !b.target.starts_with("course:") && !b.target.starts_with("major:") {
        return err(StatusCode::BAD_REQUEST, "Target không hợp lệ");
    }
    let exists: bool = db
        .query_row(
            "SELECT COUNT(*)>0 FROM follows WHERE user_id=?1 AND target=?2",
            params![uid, b.target],
            |r| r.get(0),
        )
        .map_err(ioerr)?;
    if exists {
        db.execute(
            "DELETE FROM follows WHERE user_id=?1 AND target=?2",
            params![uid, b.target],
        )
        .map_err(ioerr)?;
    } else {
        db.execute(
            "INSERT INTO follows(user_id,target,created_at) VALUES(?1,?2,?3)",
            params![uid, b.target, db::now()],
        )
        .map_err(ioerr)?;
    }
    Ok(Json(json!({"ok": true})).into_response())
}

// ---------- notifications ----------

async fn list_notifications(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let Some((uid, _)) = user(&headers, &db) else {
        return Ok(Json(json!({"notifications": [], "unread": 0})));
    };
    let mut st = db
        .prepare(
            "SELECT id,kind,body,link,read,created_at FROM notifications
             WHERE user_id=?1 ORDER BY created_at DESC LIMIT 50",
        )
        .map_err(ioerr)?;
    let notes = st
        .query_map([uid], |r| {
            Ok(NotificationJson {
                id: r.get(0)?,
                kind: r.get(1)?,
                body: r.get(2)?,
                link: r.get(3)?,
                read: r.get::<_, i64>(4)? != 0,
                created_at: r.get(5)?,
            })
        })
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    let unread: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM notifications WHERE user_id=?1 AND read=0",
            [uid],
            |r| r.get(0),
        )
        .unwrap_or(0);
    Ok(Json(json!({"notifications": notes, "unread": unread})))
}

async fn read_notifications(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(b): Json<ReadIn>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    match b.id {
        Some(id) => {
            db.execute(
                "UPDATE notifications SET read=1 WHERE id=?1 AND user_id=?2",
                params![id, uid],
            )
            .map_err(ioerr)?;
        }
        None => {
            db.execute(
                "UPDATE notifications SET read=1 WHERE user_id=?1",
                [uid],
            )
            .map_err(ioerr)?;
        }
    }
    Ok(Json(json!({"ok": true})).into_response())
}

// ---------- sales (lịch sử bán) ----------

async fn my_sales(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    let mut st = db
        .prepare("SELECT id,isbn,cell_id,created_at FROM sales WHERE seller_id=?1 ORDER BY created_at DESC")
        .map_err(ioerr)?;
    let rows = st
        .query_map([uid], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    let sales: Vec<SaleJson> = rows
        .into_iter()
        .map(|(id, isbn, cell_id, created_at)| SaleJson {
            book: book_by_isbn(&db, &isbn),
            id,
            isbn,
            cell_id,
            created_at,
        })
        .collect();
    Ok(Json(json!({"sales": sales})).into_response())
}

// ---------- admin ----------

async fn admin_overview(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    need_admin(&headers, &db)?;
    let count = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap_or(0);
    let sessions_sql = format!("SELECT COUNT(*) FROM sessions WHERE expires_at > {}", db::now());
    Ok(Json(json!({
        "users": count("SELECT COUNT(*) FROM users"),
        "admins": count("SELECT COUNT(*) FROM users WHERE role='admin'"),
        "orders": count("SELECT COUNT(*) FROM orders"),
        "orders_pending": count("SELECT COUNT(*) FROM orders WHERE status='pending'"),
        "orders_paid": count("SELECT COUNT(*) FROM orders WHERE status='paid'"),
        "orders_done": count("SELECT COUNT(*) FROM orders WHERE status='done'"),
        "orders_cancelled": count("SELECT COUNT(*) FROM orders WHERE status='cancelled'"),
        "catalog": count("SELECT COUNT(*) FROM catalog"),
        "in_cabinet": count("SELECT COUNT(*) FROM cells WHERE isbn IS NOT NULL AND order_id IS NULL"),
        "cells": count("SELECT COUNT(*) FROM cells"),
        "reviews": count("SELECT COUNT(*) FROM reviews"),
        "sales": count("SELECT COUNT(*) FROM sales"),
        "sessions": db.query_row(&sessions_sql, [], |r| r.get::<_, i64>(0)).unwrap_or(0),
    })))
}

async fn admin_users(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    need_admin(&headers, &db)?;
    let mut st = db
        .prepare("SELECT id,username,role,created_at,failed,locked_until FROM users ORDER BY id")
        .map_err(ioerr)?;
    let users = st
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "username": r.get::<_, String>(1)?,
                "role": r.get::<_, String>(2)?,
                "created_at": r.get::<_, i64>(3)?,
                "failed": r.get::<_, i64>(4)?,
                "locked": r.get::<_, i64>(5)? > db::now(),
            }))
        })
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    Ok(Json(json!({"users": users})))
}

async fn admin_orders(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    need_admin(&headers, &db)?;
    let mut st = db
        .prepare(
            "SELECT o.id,o.user_id,o.status,o.created_at,u.username FROM orders o
             JOIN users u ON u.id=o.user_id ORDER BY o.created_at DESC LIMIT 300",
        )
        .map_err(ioerr)?;
    let rows = st
        .query_map([], |r| {
            Ok((
                OrderRow {
                    id: r.get(0)?,
                    user_id: r.get(1)?,
                    status: r.get(2)?,
                    created_at: r.get(3)?,
                },
                r.get::<_, String>(4)?,
            ))
        })
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    let orders: Vec<serde_json::Value> = rows
        .iter()
        .map(|(o, uname)| {
            let mut v = serde_json::to_value(order_out(&db, o)).unwrap_or(json!({}));
            v["username"] = json!(uname);
            v
        })
        .collect();
    Ok(Json(json!({"orders": orders})))
}

// ---------- chợ sách (listings) ----------

#[derive(Serialize)]
struct ListingJson {
    id: i64,
    username: String,
    title: String,
    author: String,
    cond: String,
    price: i64,
    descr: String,
    pay_type: String,
    pay_info: String,
    contact: String,
    status: String,
    created_at: i64,
    mine: bool,
}

#[derive(Deserialize)]
struct ListingIn {
    title: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    cond: String,
    price: i64,
    #[serde(default)]
    descr: String,
    pay_type: String,
    pay_info: String,
    #[serde(default)]
    contact: String,
}

fn listing_row(r: &rusqlite::Row, my_id: Option<i64>) -> rusqlite::Result<ListingJson> {
    let uid: i64 = r.get(1)?;
    Ok(ListingJson {
        id: r.get(0)?,
        username: r.get(9)?,
        title: r.get(2)?,
        author: r.get(3)?,
        cond: r.get(4)?,
        price: r.get(5)?,
        descr: r.get(6)?,
        pay_type: r.get(7)?,
        pay_info: r.get(8)?,
        contact: r.get(10)?,
        status: r.get(11)?,
        created_at: r.get(12)?,
        mine: my_id == Some(uid),
    })
}

const LISTING_COLS: &str =
    "l.id,l.user_id,l.title,l.author,l.cond,l.price,l.descr,l.pay_type,l.pay_info,u.username,l.contact,l.status,l.created_at";
const LISTING_FROM: &str = "FROM listings l JOIN users u ON u.id=l.user_id";

#[derive(Deserialize)]
struct ListingQuery {
    #[serde(default)]
    q: String,
    #[serde(default)]
    cond: String,
    #[serde(default)]
    pay: String,
}

async fn list_listings(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ListingQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let my_id = user(&headers, &db).map(|(i, _)| i);
    let needle = q.q.trim().to_string();
    let cond = q.cond.trim().to_string();
    let pay = q.pay.trim().to_string();
    let mut st = db
        .prepare(&format!(
            "SELECT {LISTING_COLS} {LISTING_FROM}
             WHERE (?1='' OR l.title LIKE '%'||?1||'%' OR l.author LIKE '%'||?1||'%')
               AND (?2='' OR l.cond=?2) AND (?3='' OR l.pay_type=?3)
             ORDER BY l.created_at DESC LIMIT 200"
        ))
        .map_err(ioerr)?;
    let rows = st
        .query_map(params![needle, cond, pay], |r| listing_row(r, my_id))
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    Ok(Json(json!({"listings": rows})))
}

async fn create_listing(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(b): Json<ListingIn>,
) -> Result<Response, (StatusCode, String)> {
    let title = b.title.trim().to_string();
    if title.len() < 3 || title.len() > 200 {
        return err(StatusCode::BAD_REQUEST, "Tên sách 3–200 ký tự");
    }
    if !(1000..=100_000_000).contains(&b.price) {
        return err(StatusCode::BAD_REQUEST, "Giá từ 1.000đ đến 100.000.000đ");
    }
    if !["bank", "qr"].contains(&b.pay_type.as_str()) {
        return err(StatusCode::BAD_REQUEST, "Hình thức thanh toán không hợp lệ");
    }
    let pay_info = b.pay_info.trim();
    if pay_info.is_empty() || pay_info.len() > 500 {
        return err(StatusCode::BAD_REQUEST, "Cần thông tin nhận tiền (STK hoặc ghi chú QR), tối đa 500 ký tự");
    }
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    db.execute(
        "INSERT INTO listings(user_id,title,author,cond,price,descr,pay_type,pay_info,contact,created_at)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![
            uid, title,
            b.author.trim(), b.cond.trim(), b.price, b.descr.trim(),
            b.pay_type, pay_info, b.contact.trim(), db::now()
        ],
    )
    .map_err(ioerr)?;
    Ok(Json(json!({"ok": true, "id": db.last_insert_rowid()})).into_response())
}

fn load_listing(db: &Connection, id: i64) -> Option<(i64, String)> {
    // (user_id, status)
    db.query_row("SELECT user_id,status FROM listings WHERE id=?1", [id], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    })
    .optional()
    .ok()?
}

async fn listing_interest(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, name) = need_user(&headers, &db)?;
    let Some((owner, status)) = load_listing(&db, id) else {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy tin đăng");
    };
    if status != "open" {
        return err(StatusCode::CONFLICT, "Tin đã đóng");
    }
    if owner == uid {
        return err(StatusCode::BAD_REQUEST, "Không thể quan tâm tin của chính mình");
    }
    let title: String = db
        .query_row("SELECT title FROM listings WHERE id=?1", [id], |r| r.get(0))
        .map_err(ioerr)?;
    let body = format!("{} quan tâm sách \"{}\" bạn đang bán", name, title);
    // chống spam: đã báo rồi thì bỏ qua
    let dup: bool = db
        .query_row(
            "SELECT COUNT(*)>0 FROM notifications WHERE user_id=?1 AND kind='interest' AND body=?2",
            params![owner, body],
            |r| r.get(0),
        )
        .unwrap_or(false);
    if !dup {
        let _ = db.execute(
            "INSERT INTO notifications(user_id,kind,body,link,created_at) VALUES(?1,'interest',?2,'#/market',?3)",
            params![owner, body, db::now()],
        );
    }
    Ok(Json(json!({"ok": true})).into_response())
}

async fn listing_close(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    let Some((owner, status)) = load_listing(&db, id) else {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy tin đăng");
    };
    if owner != uid {
        return err(StatusCode::FORBIDDEN, "Chỉ chủ tin mới đóng được");
    }
    if status != "open" {
        return err(StatusCode::CONFLICT, "Tin đã đóng trước đó");
    }
    db.execute("UPDATE listings SET status='sold' WHERE id=?1", [id])
        .map_err(ioerr)?;
    Ok(Json(json!({"ok": true})).into_response())
}

async fn listing_delete(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    let Some((owner, _)) = load_listing(&db, id) else {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy tin đăng");
    };
    if owner != uid {
        return err(StatusCode::FORBIDDEN, "Chỉ chủ tin mới xóa được");
    }
    db.execute("DELETE FROM listings WHERE id=?1", [id])
        .map_err(ioerr)?;
    Ok(Json(json!({"ok": true})).into_response())
}

// ---------- deals (giao dịch chợ sách) ----------

#[derive(Serialize)]
struct DealJson {
    id: i64,
    listing_id: i64,
    title: String,
    price: i64,
    pay_type: String,
    pay_info: String,
    status: String,
    role: String, // 'buy' | 'sell'
    counterparty: String,
    created_at: i64,
    updated_at: i64,
}

const DEAL_COLS: &str = "d.id,d.listing_id,l.title,l.price,l.pay_type,l.pay_info,d.status,d.buyer_id,d.seller_id,d.created_at,d.updated_at";
const DEAL_FROM: &str = "FROM deals d JOIN listings l ON l.id=d.listing_id";

async fn my_deals(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, _) = need_user(&headers, &db)?;
    let mut st = db
        .prepare(&format!(
            "SELECT {DEAL_COLS}, bu.username, su.username {DEAL_FROM}
             JOIN users bu ON bu.id=d.buyer_id JOIN users su ON su.id=d.seller_id
             WHERE d.buyer_id=?1 OR d.seller_id=?1
             ORDER BY d.updated_at DESC LIMIT 100"
        ))
        .map_err(ioerr)?;
    let rows = st
        .query_map([uid], |r| {
            let buyer: i64 = r.get(7)?;
            let is_buy = buyer == uid;
            Ok(DealJson {
                id: r.get(0)?,
                listing_id: r.get(1)?,
                title: r.get(2)?,
                price: r.get(3)?,
                pay_type: r.get(4)?,
                pay_info: r.get(5)?,
                status: r.get(6)?,
                role: if is_buy { "buy" } else { "sell" }.into(),
                counterparty: r.get(if is_buy { 12 } else { 11 })?,
                created_at: r.get(9)?,
                updated_at: r.get(10)?,
            })
        })
        .map_err(ioerr)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(ioerr)?;
    Ok(Json(json!({"deals": rows})).into_response())
}

fn deal_notify(db: &Connection, to: i64, body: String) {
    let _ = db.execute(
        "INSERT INTO notifications(user_id,kind,body,link,created_at) VALUES(?1,'deal',?2,'#/market',?3)",
        params![to, body, db::now()],
    );
}

// buyer tạo deal mua tin
async fn create_deal(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, name) = need_user(&headers, &db)?;
    let row = db
        .query_row(
            "SELECT user_id,status,title FROM listings WHERE id=?1",
            [id],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
        )
        .optional()
        .map_err(ioerr)?;
    let Some((owner, status, title)) = row else {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy tin đăng");
    };
    if status != "open" {
        return err(StatusCode::CONFLICT, "Tin đã đóng");
    }
    if owner == uid {
        return err(StatusCode::BAD_REQUEST, "Không thể mua tin của chính mình");
    }
    let existing: Option<(i64, String)> = db
        .query_row(
            "SELECT id,status FROM deals WHERE listing_id=?1 AND buyer_id=?2",
            params![id, uid],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(ioerr)?;
    let now = db::now();
    if let Some((deal_id, st)) = existing {
        if st != "cancelled" {
            return err(StatusCode::CONFLICT, "Bạn đã đặt mua tin này rồi");
        }
        // đơn cũ đã hủy → mở lại
        db.execute(
            "UPDATE deals SET status='interested', updated_at=?2 WHERE id=?1",
            params![deal_id, now],
        )
        .map_err(ioerr)?;
    } else {
        db.execute(
            "INSERT INTO deals(listing_id,buyer_id,seller_id,status,created_at,updated_at) VALUES(?1,?2,?3,'interested',?4,?4)",
            params![id, uid, owner, now],
        )
        .map_err(ioerr)?;
    }
    deal_notify(&db, owner, format!("{} muốn mua sách \"{}\" của bạn — kiểm tra đơn chợ", name, title));
    Ok(Json(json!({"ok": true})).into_response())
}

fn load_deal(db: &Connection, id: i64) -> Option<(i64, i64, i64, String)> {
    // (listing_id, buyer_id, seller_id, status)
    db.query_row(
        "SELECT listing_id,buyer_id,seller_id,status FROM deals WHERE id=?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )
    .optional()
    .ok()?
}

// buyer báo đã chuyển khoản
async fn deal_pay(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, name) = need_user(&headers, &db)?;
    let Some((_, buyer, seller, status)) = load_deal(&db, id) else {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy đơn");
    };
    if buyer != uid {
        return err(StatusCode::FORBIDDEN, "Chỉ người mua mới báo thanh toán được");
    }
    if status != "interested" {
        return err(StatusCode::CONFLICT, "Đơn không ở trạng thái chờ thanh toán");
    }
    db.execute("UPDATE deals SET status='paid', updated_at=?2 WHERE id=?1", params![id, db::now()])
        .map_err(ioerr)?;
    deal_notify(&db, seller, format!("{} báo đã chuyển khoản cho đơn của bạn", name));
    Ok(Json(json!({"ok": true})).into_response())
}

// seller xác nhận đã giao → hoàn tất, đóng tin
async fn deal_done(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, name) = need_user(&headers, &db)?;
    let Some((listing_id, buyer, seller, status)) = load_deal(&db, id) else {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy đơn");
    };
    if seller != uid {
        return err(StatusCode::FORBIDDEN, "Chỉ người bán mới xác nhận giao hàng được");
    }
    if status != "paid" {
        return err(StatusCode::CONFLICT, "Đơn chưa thanh toán");
    }
    let now = db::now();
    db.execute("UPDATE deals SET status='done', updated_at=?2 WHERE id=?1", params![id, now])
        .map_err(ioerr)?;
    db.execute("UPDATE listings SET status='sold' WHERE id=?1 AND status='open'", [listing_id])
        .map_err(ioerr)?;
    deal_notify(&db, buyer, format!("{} đã giao sách — giao dịch hoàn tất", name));
    Ok(Json(json!({"ok": true})).into_response())
}

// hai bên đều hủy được (khi chưa done)
async fn deal_cancel(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    let (uid, name) = need_user(&headers, &db)?;
    let Some((_, buyer, seller, status)) = load_deal(&db, id) else {
        return err(StatusCode::NOT_FOUND, "Không tìm thấy đơn");
    };
    if buyer != uid && seller != uid {
        return err(StatusCode::FORBIDDEN, "Không phải đơn của bạn");
    }
    if status == "done" || status == "cancelled" {
        return err(StatusCode::CONFLICT, "Đơn đã kết thúc");
    }
    db.execute("UPDATE deals SET status='cancelled', updated_at=?2 WHERE id=?1", params![id, db::now()])
        .map_err(ioerr)?;
    let other = if buyer == uid { seller } else { buyer };
    deal_notify(&db, other, format!("{} đã hủy một đơn chợ", name));
    Ok(Json(json!({"ok": true})).into_response())
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/register", post(register))
        .route("/api/login", post(login))
        .route("/api/logout", post(logout))
        .route("/api/me", get(me))
        .route("/api/catalog", get(catalog))
        .route("/api/stats", get(stats))
        .route("/api/cabinet", get(cabinet))
        .route("/api/sell", post(sell))
        .route("/api/orders", post(create_order))
        .route("/api/orders/mine", get(my_orders))
        .route("/api/orders/{id}/pay", post(pay_order))
        .route("/api/orders/{id}/cancel", post(cancel_order))
        .route("/api/cabinet/open", post(open_cell))
        .route("/api/cabinet/collect", post(collect))
        .route("/api/reviews", get(list_reviews).post(add_review))
        .route("/api/follows", get(list_follows).post(toggle_follow))
        .route("/api/follows/books", get(followed_books))
        .route("/api/notifications", get(list_notifications))
        .route("/api/notifications/read", post(read_notifications))
        .route("/api/sales/mine", get(my_sales))
        .route("/api/reset", post(reset_demo))
        .route("/api/admin/overview", get(admin_overview))
        .route("/api/admin/users", get(admin_users))
        .route("/api/admin/orders", get(admin_orders))
        .route("/api/listings", get(list_listings).post(create_listing))
        .route("/api/listings/{id}/interest", post(listing_interest))
        .route("/api/listings/{id}/close", post(listing_close))
        .route("/api/listings/{id}/delete", post(listing_delete))
        .route("/api/listings/{id}/deal", post(create_deal))
        .route("/api/deals/mine", get(my_deals))
        .route("/api/deals/{id}/pay", post(deal_pay))
        .route("/api/deals/{id}/done", post(deal_done))
        .route("/api/deals/{id}/cancel", post(deal_cancel))
}

async fn reset_demo(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, String)> {
    let db = s.db.lock().unwrap();
    need_user(&headers, &db)?;
    let _ = db.execute_batch(
        "DELETE FROM order_items;
         DELETE FROM orders;
         DELETE FROM sales;
         DELETE FROM notifications;
         DELETE FROM cells;
         INSERT INTO cells(id) VALUES('B01'),('B02'),('B03'),('B04'),('B05'),('B06'),('B07'),('B08'),('B09'),('B10'),('B11'),('B12'),('B13'),('B14');
         UPDATE cells SET isbn='9786040000101' WHERE id='B01';
         UPDATE cells SET isbn='9786040000303' WHERE id='B02';
         UPDATE cells SET isbn='9786040000101' WHERE id='B03';
         UPDATE cells SET isbn='9786040000202' WHERE id='B04';
         UPDATE cells SET isbn='9786040000404' WHERE id='B05';
         UPDATE cells SET isbn='9786040000505' WHERE id='B06';
         UPDATE cells SET isbn='9786040000606' WHERE id='B07';
         UPDATE cells SET isbn='9786040000707' WHERE id='B08';
         UPDATE cells SET isbn='9786040000808' WHERE id='B09';
         UPDATE cells SET isbn='9786040000909' WHERE id='B10';
         UPDATE cells SET isbn='9786040001010' WHERE id='B11';
         UPDATE cells SET isbn='9786040001111' WHERE id='B12';",
    );
    Ok(Json(json!({"ok": true})).into_response())
}
