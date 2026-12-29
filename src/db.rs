use argon2::{
    password_hash::{PasswordHash, SaltString},
    Argon2, PasswordHasher, PasswordVerifier,
};
use rusqlite::Connection;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

fn table_exists(c: &Connection, name: &str) -> rusqlite::Result<bool> {
    c.query_row(
        "SELECT COUNT(*)>0 FROM sqlite_master WHERE type='table' AND name=?1",
        [name],
        |r| r.get(0),
    )
}

fn has_column(c: &Connection, table: &str, col: &str) -> rusqlite::Result<bool> {
    let mut st = c.prepare(&format!("PRAGMA table_info({table})"))?;
    let cols = st
        .query_map([], |r| r.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(cols.iter().any(|x| x == col))
}

pub fn init(path: &str) -> rusqlite::Result<Connection> {
    let c = Connection::open(path)?;
    c.execute_batch(
        "PRAGMA journal_mode=WAL;
         CREATE TABLE IF NOT EXISTS users(
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           username TEXT NOT NULL UNIQUE,
           pass_hash TEXT NOT NULL,
           role TEXT NOT NULL DEFAULT 'user',
           created_at INTEGER NOT NULL,
           failed INTEGER NOT NULL DEFAULT 0,
           locked_until INTEGER NOT NULL DEFAULT 0);
         CREATE TABLE IF NOT EXISTS sessions(
           token TEXT PRIMARY KEY,
           user_id INTEGER NOT NULL,
           expires_at INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS catalog(
           isbn TEXT PRIMARY KEY,
           title TEXT NOT NULL,
           author TEXT NOT NULL,
           course TEXT NOT NULL,
           major TEXT NOT NULL,
           edition TEXT NOT NULL,
           cond TEXT NOT NULL,
           price INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS cells(
           id TEXT PRIMARY KEY,
           isbn TEXT,
           order_id TEXT,
           open_until INTEGER NOT NULL DEFAULT 0);
         CREATE TABLE IF NOT EXISTS orders(
           id TEXT PRIMARY KEY,
           user_id INTEGER NOT NULL,
           isbn TEXT NOT NULL,
           cell_id TEXT NOT NULL,
           status TEXT NOT NULL,
           created_at INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS order_items(
           order_id TEXT NOT NULL,
           cell_id TEXT NOT NULL,
           isbn TEXT NOT NULL,
           PRIMARY KEY(order_id, cell_id));
         CREATE TABLE IF NOT EXISTS reviews(
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           isbn TEXT NOT NULL,
           user_id INTEGER NOT NULL,
           rating INTEGER NOT NULL,
           text TEXT NOT NULL DEFAULT '',
           created_at INTEGER NOT NULL,
           UNIQUE(isbn, user_id));
         CREATE TABLE IF NOT EXISTS follows(
           user_id INTEGER NOT NULL,
           target TEXT NOT NULL,
           created_at INTEGER NOT NULL,
           PRIMARY KEY(user_id, target));
         CREATE TABLE IF NOT EXISTS notifications(
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           user_id INTEGER NOT NULL,
           kind TEXT NOT NULL,
           body TEXT NOT NULL,
           link TEXT,
           read INTEGER NOT NULL DEFAULT 0,
           created_at INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS sales(
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           isbn TEXT NOT NULL,
           cell_id TEXT NOT NULL,
           seller_id INTEGER NOT NULL,
           created_at INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS listings(
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           user_id INTEGER NOT NULL,
           title TEXT NOT NULL,
           author TEXT NOT NULL DEFAULT '',
           cond TEXT NOT NULL DEFAULT '',
           price INTEGER NOT NULL,
           descr TEXT NOT NULL DEFAULT '',
           pay_type TEXT NOT NULL DEFAULT 'bank',
           pay_info TEXT NOT NULL DEFAULT '',
           contact TEXT NOT NULL DEFAULT '',
           status TEXT NOT NULL DEFAULT 'open',
           created_at INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS deals(
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           listing_id INTEGER NOT NULL,
           buyer_id INTEGER NOT NULL,
           seller_id INTEGER NOT NULL,
           status TEXT NOT NULL DEFAULT 'interested',
           created_at INTEGER NOT NULL,
           updated_at INTEGER NOT NULL,
           UNIQUE(listing_id, buyer_id));",
    )?;
    migrate(&c)?;
    seed(&c)?;
    seed_admins(&c)?;
    Ok(c)
}

// Admin tạo từ môi trường: SMARTBOOK_ADMINS="user1:pass1,user2:pass2"
// User đã tồn tại → nâng role=admin; chưa có → tạo mới với role=admin.
fn seed_admins(c: &Connection) -> rusqlite::Result<()> {
    let Some(list) = std::env::var("SMARTBOOK_ADMINS").ok() else { return Ok(()) };
    for pair in list.split(',') {
        let pair = pair.trim();
        if pair.is_empty() { continue; }
        let Some((name, pass)) = pair.split_once(':') else { continue; };
        let name = name.trim();
        let pass = pass.trim();
        if name.len() < 3 || pass.len() < 4 { continue; }
        let exists: bool = c
            .query_row(
                "SELECT COUNT(*)>0 FROM users WHERE username=?1",
                [name],
                |r| r.get(0),
            )
            .unwrap_or(false);
        if exists {
            c.execute("UPDATE users SET role='admin' WHERE username=?1", [name])?;
        } else if let Ok(hash) = hash_password(pass) {
            c.execute(
                "INSERT INTO users(username,pass_hash,role,created_at) VALUES(?1,?2,'admin',?3)",
                rusqlite::params![name, hash, now()],
            )?;
        }
    }
    Ok(())
}

fn migrate(c: &Connection) -> rusqlite::Result<()> {
    // users.failed / locked_until cho rate-limit login (DB cũ)
    if !has_column(c, "users", "failed")? {
        c.execute("ALTER TABLE users ADD COLUMN failed INTEGER NOT NULL DEFAULT 0", [])?;
    }
    if !has_column(c, "users", "locked_until")? {
        c.execute("ALTER TABLE users ADD COLUMN locked_until INTEGER NOT NULL DEFAULT 0", [])?;
    }
    if !has_column(c, "users", "role")? {
        c.execute("ALTER TABLE users ADD COLUMN role TEXT NOT NULL DEFAULT 'user'", [])?;
    }
    // Backfill order_items cho các đơn cũ (1 đơn = 1 sách)
    if table_exists(c, "order_items")? {
        c.execute(
            "INSERT OR IGNORE INTO order_items(order_id,cell_id,isbn)
             SELECT id,cell_id,isbn FROM orders",
            [],
        )?;
    }
    Ok(())
}

// (isbn, title, author, course, major, edition, cond, price)
const BOOKS: &[(&str, &str, &str, &str, &str, &str, &str, i64)] = &[
    ("9786040000101","Giải tích 1","Nguyễn Văn A (mẫu)","MAT101","Toán","Tái bản lần 3","Còn mới",55000),
    ("9786040000202","Kinh tế học vi mô","Nhóm tác giả mẫu","KET202","Kinh tế","Tái bản lần 7","Cũ nhẹ",45000),
    ("9786040000303","Nhập môn lập trình","Trần Thị B (mẫu)","INT103","CNTT","Lần 2","Cũ, có ghi chú",38000),
    ("9786040000404","Toán cao cấp","Lê Văn C","MAT201","Toán","Lần 4","Còn mới",62000),
    ("9786040000505","Vật lý đại cương 1","Phạm Thị D","PHY101","Lý","Tái bản lần 2","Còn mới",58000),
    ("9786040000606","Cấu trúc dữ liệu & giải thuật","Hoàng Văn E","INT201","CNTT","Lần 3","Cũ nhẹ",48000),
    ("9786040000707","Kinh tế lượng","Đỗ Thị F","KET301","Kinh tế","Tái bản lần 1","Mới 90%",66000),
    ("9786040000808","Giải tích nâng cao","Vũ Văn G","MAT301","Toán","Lần 2","Cũ",52000),
    ("9786040000909","Điện tử số","Bùi Thị H","INT302","CNTT","Lần 1","Còn mới",54000),
    ("9786040001010","Hóa đại cương","Ngô Văn I","CHM101","Hóa","Tái bản lần 5","Cũ nhẹ",47000),
    ("9786040001111","Thống kê ứng dụng","Đặng Thị K","KET302","Kinh tế","Lần 2","Còn mới",56000),
    ("9786040001212","Vật lý đại cương 2","Trịnh Văn L","PHY102","Lý","Tái bản lần 1","Cũ",50000),
    ("9786040001313","Lý thuyết đồ thị","Lý Thị M","MAT302","Toán","Lần 1","Còn mới",59000),
    ("9786040001414","Cơ sở dữ liệu","Phan Văn N","INT303","CNTT","Tái bản lần 4","Cũ nhẹ",51000),
    ("9786040001515","Kinh tế vĩ mô","Tô Thị O","KET201","Kinh tế","Tái bản lần 6","Cũ",43000),
    ("9786040001616","Quang học","Hà Văn P","PHY201","Lý","Lần 3","Còn mới",57000),
    ("9786040001717","Tiếng Anh thương mại","Mai Thị Q","ENG101","Ngoại ngữ","Tái bản lần 2","Còn mới",40000),
    ("9786040001818","Hữu cơ hóa","Lâm Văn R","CHM201","Hóa","Tái bản lần 3","Cũ nhẹ",46000),
    ("9786040001919","Xác suất thống kê","Tạ Thị S","MAT401","Toán","Lần 2","Còn mới",61000),
    ("9786040002020","Mạng máy tính","Chung Văn T","INT304","CNTT","Tái bản lần 2","Cũ",49000),
    ("9786040002121","Vi tích phân","Đinh Thị U","MAT102","Toán","Tái bản lần 4","Cũ nhẹ",53000),
    ("9786040002222","Nhiệt động lực học","Vương Văn V","PHY301","Lý","Lần 1","Còn mới",58000),
    ("9786040002323","Marketing căn bản","Bạch Thị W","KET401","Kinh tế","Tái bản lần 2","Mới 95%",45000),
    ("9786040002424","Hệ điều hành","Nguyệt Văn X","INT305","CNTT","Tái bản lần 5","Cũ",47000),
];

// Sách có sẵn trong tủ khi seed: (cell, isbn). B13-B14 để trống cho demo bán.
const SHELF: &[(&str, &str)] = &[
    ("B01","9786040000101"), // Giải tích 1 – bản 1
    ("B02","9786040000303"), // Nhập môn lập trình
    ("B03","9786040000101"), // Giải tích 1 – bản 2 (stock=2)
    ("B04","9786040000202"), // Kinh tế học vi mô
    ("B05","9786040000404"), // Toán cao cấp
    ("B06","9786040000505"), // Vật lý đại cương 1
    ("B07","9786040000606"), // Cấu trúc dữ liệu & giải thuật
    ("B08","9786040000707"), // Kinh tế lượng
    ("B09","9786040000808"), // Giải tích nâng cao
    ("B10","9786040000909"), // Điện tử số
    ("B11","9786040001010"), // Hóa đại cương
    ("B12","9786040001111"), // Thống kê ứng dụng
];

fn seed(c: &Connection) -> rusqlite::Result<()> {
    {
        let mut st = c.prepare(
            "INSERT OR IGNORE INTO catalog(isbn,title,author,course,major,edition,cond,price)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        )?;
        for b in BOOKS {
            st.execute(rusqlite::params![b.0, b.1, b.2, b.3, b.4, b.5, b.6, b.7])?;
        }
    }
    for i in 1..=14 {
        c.execute("INSERT OR IGNORE INTO cells(id) VALUES(?1)", [format!("B{i:02}")])?;
    }
    // Nạp sách mẫu vào ngăn — chỉ điền ngăn đang trống, không đè dữ liệu người dùng.
    // Mỗi lần app restart, ngăn B01-B12 trống sẽ được bổ sung lại (demo luôn có hàng).
    for &(cell, isbn) in SHELF {
        c.execute(
            "UPDATE cells SET isbn=?1, order_id=NULL, open_until=0
             WHERE id=?2 AND isbn IS NULL",
            rusqlite::params![isbn, cell],
        )?;
    }
    Ok(())
}

pub fn hash_password(pw: &str) -> Result<String, argon2::password_hash::Error> {
    let bytes: [u8; 16] = rand::random();
    let salt = SaltString::encode_b64(&bytes)?;
    Ok(Argon2::default()
        .hash_password(pw.as_bytes(), &salt)?
        .to_string())
}

pub fn verify_password(pw: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|h| Argon2::default().verify_password(pw.as_bytes(), &h).is_ok())
        .unwrap_or(false)
}

pub fn new_token() -> String {
    let b: [u8; 32] = rand::random();
    b.iter().map(|x| format!("{x:02x}")).collect()
}
