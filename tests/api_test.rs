use axum::{
    body::Body,
    http::{header, Request, StatusCode},
};
use serde_json::{json, Value};
use smartbookcabinet::{create_app, db, AppState};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

fn test_app() -> axum::Router {
    let conn = db::init(":memory:").expect("init db");
    create_app(Arc::new(AppState {
        db: Mutex::new(conn),
    }))
}

async fn call(app: &axum::Router, req: Request<Body>) -> (StatusCode, Value, String) {
    let resp = app.clone().oneshot(req).await.expect("oneshot");
    let status = resp.status();
    let cookie = resp
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .expect("body");
    let text = String::from_utf8_lossy(&bytes).to_string();
    let json = serde_json::from_str(&text).unwrap_or(Value::Null);
    (status, json, cookie)
}

fn get(uri: &str) -> Request<Body> {
    Request::builder().uri(uri).body(Body::empty()).unwrap()
}

fn post_json(uri: &str, body: Value, cookie: &str) -> Request<Body> {
    let mut b = Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json");
    if !cookie.is_empty() {
        b = b.header(header::COOKIE, cookie);
    }
    b.body(Body::from(body.to_string())).unwrap()
}

async fn register(app: &axum::Router, name: &str) -> String {
    let (st, j, cookie) = call(
        app,
        post_json("/api/register", json!({"username": name, "password": "pass1234"}), ""),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "register failed: {j}");
    cookie.split(';').next().unwrap().to_string()
}

#[tokio::test]
async fn catalog_is_paginated_and_searchable() {
    let app = test_app();
    let (st, j, _) = call(&app, get("/api/catalog?limit=5&page=1")).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(j["total"].as_i64().unwrap(), 24);
    assert_eq!(j["books"].as_array().unwrap().len(), 5);
    assert!(j["books"][0]["stock"].as_i64().unwrap() >= 0);

    let (st, j, _) = call(&app, get("/api/catalog?q=gi%E1%BA%A3i%20t%C3%ADch")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(j["total"].as_i64().unwrap() >= 2);

    let (st, j, _) = call(&app, get("/api/catalog?major=CNTT")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(j["total"].as_i64().unwrap() >= 5);
    for b in j["books"].as_array().unwrap() {
        assert_eq!(b["major"], "CNTT");
    }
}

#[tokio::test]
async fn stats_endpoint() {
    let app = test_app();
    let (st, j, _) = call(&app, get("/api/stats")).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(j["catalog_total"], 24);
    assert_eq!(j["in_cabinet"], 12); // 12 ô B01–B12 có sẵn hàng
    assert!(j["majors"].as_array().unwrap().len() >= 5);
}

#[tokio::test]
async fn sell_requires_login() {
    let app = test_app();
    let (st, _, _) = call(
        &app,
        post_json("/api/sell", json!({"isbn": "9786040001212"}), ""),
    )
    .await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn full_order_flow_multi_item() {
    let app = test_app();
    let cookie = register(&app, "buyer1").await;

    // đặt 2 cuốn: Giải tích 1 (stock 2) + 1 cuốn CNTT trong tủ
    let (st, o, _) = call(
        &app,
        post_json(
            "/api/orders",
            json!({"isbns": ["9786040000101", "9786040000101", "9786040000909"]}),
            &cookie,
        ),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "order failed: {o}");
    assert_eq!(o["items"].as_array().unwrap().len(), 3);
    let oid = o["id"].as_str().unwrap().to_string();
    assert_eq!(o["status"], "pending");

    // đặt quá tồn kho phải bị từ chối (Giải tích chỉ còn 0 bản khả dụng)
    let (st, _, _) = call(
        &app,
        post_json("/api/orders", json!({"isbns": ["9786040000101", "9786040000101", "9786040000101"]}), &cookie),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);

    // thanh toán → mở ngăn → nhận sách
    let (st, _, _) = call(&app, post_json(&format!("/api/orders/{oid}/pay"), json!({}), &cookie)).await;
    assert_eq!(st, StatusCode::OK);

    let (st, op, _) = call(&app, post_json("/api/cabinet/open", json!({"order_id": oid}), &cookie)).await;
    assert_eq!(st, StatusCode::OK, "open failed: {op}");
    assert_eq!(op["cells"].as_array().unwrap().len(), 3);

    let (st, _, _) = call(&app, post_json("/api/cabinet/collect", json!({"order_id": oid}), &cookie)).await;
    assert_eq!(st, StatusCode::OK);

    // đơn done và items đủ 3 cuốn
    let (st, mine, _) = call(
        &app,
        Request::builder()
            .uri("/api/orders/mine")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(mine["orders"][0]["status"], "done");
    assert_eq!(mine["orders"][0]["items"].as_array().unwrap().len(), 3);

    let (_, cat, _) = call(&app, get("/api/catalog?q=Gi%E1%BA%A3i%20t%C3%ADch")).await;
    let gt = cat["books"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["isbn"] == "9786040000101")
        .unwrap();
    assert_eq!(gt["stock"], 0); // 2 bản đã được người mua lấy khỏi tủ
}

#[tokio::test]
async fn order_of_other_user_forbidden() {
    let app = test_app();
    let c1 = register(&app, "userA").await;
    let c2 = register(&app, "userB").await;
    let (_, o, _) = call(&app, post_json("/api/orders", json!({"isbn": "9786040000303"}), &c1)).await;
    let oid = o["id"].as_str().unwrap();
    let (st, _, _) = call(&app, post_json(&format!("/api/orders/{oid}/pay"), json!({}), &c2)).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn reviews_crud() {
    let app = test_app();
    let cookie = register(&app, "reviewer").await;
    let isbn = "9786040000101";

    // chưa login không xem được? GET reviews public
    let (st, j, _) = call(&app, get(&format!("/api/reviews?isbn={isbn}"))).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(j["count"], 0);

    let (st, _, _) = call(
        &app,
        post_json("/api/reviews", json!({"isbn": isbn, "rating": 5, "text": "Sách hay"}), &cookie),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // upsert: cùng user sửa review
    let (st, _, _) = call(
        &app,
        post_json("/api/reviews", json!({"isbn": isbn, "rating": 4, "text": "Ổn"}), &cookie),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (_, j, _) = call(&app, get(&format!("/api/reviews?isbn={isbn}"))).await;
    assert_eq!(j["count"], 1);
    assert_eq!(j["reviews"][0]["rating"], 4);
    assert_eq!(j["avg"], 4.0);

    // rating ngoài khoảng bị từ chối
    let (st, _, _) = call(
        &app,
        post_json("/api/reviews", json!({"isbn": isbn, "rating": 9, "text": "x"}), &cookie),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn follows_and_notifications() {
    let app = test_app();
    let buyer = register(&app, "fanToan").await;
    let seller = register(&app, "seller1").await;

    // buyer follow ngành Toán
    let (st, _, _) = call(&app, post_json("/api/follows", json!({"target": "major:Toán"}), &buyer)).await;
    assert_eq!(st, StatusCode::OK);

    // seller đăng bán sách Toán (chưa có trong tủ) → buyer nhận notification
    let (st, sell, _) = call(&app, post_json("/api/sell", json!({"isbn": "9786040001313"}), &seller)).await;
    assert_eq!(st, StatusCode::OK, "sell failed: {sell}");

    let (_, nf, _) = call(
        &app,
        Request::builder()
            .uri("/api/notifications")
            .header(header::COOKIE, &buyer)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert!(nf["unread"].as_i64().unwrap() >= 1);
    assert!(nf["notifications"][0]["body"].as_str().unwrap().contains("Lý thuyết đồ thị"));

    // seller không tự nhận notif của mình
    let (_, nf2, _) = call(
        &app,
        Request::builder()
            .uri("/api/notifications")
            .header(header::COOKIE, &seller)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(nf2["unread"], 0);

    // follows/books trả sách Toán còn hàng
    let (_, fb, _) = call(
        &app,
        Request::builder()
            .uri("/api/follows/books")
            .header(header::COOKIE, &buyer)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert!(fb["books"].as_array().unwrap().iter().any(|b| b["isbn"] == "9786040001313"));
}

#[tokio::test]
async fn login_rate_limit() {
    let app = test_app();
    register(&app, "victim").await;
    // 4 lần sai → 401; lần thứ 5 → bị khóa (429)
    for i in 0..5 {
        let (st, _, _) = call(
            &app,
            post_json("/api/login", json!({"username": "victim", "password": "wrong"}), ""),
        )
        .await;
        assert_eq!(st, if i < 4 { StatusCode::UNAUTHORIZED } else { StatusCode::TOO_MANY_REQUESTS });
    }
    // kể cả mật khẩu đúng cũng bị chặn trong 5 phút
    let (st, _, _) = call(
        &app,
        post_json("/api/login", json!({"username": "victim", "password": "pass1234"}), ""),
    )
    .await;
    assert_eq!(st, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn sales_history() {
    let app = test_app();
    let cookie = register(&app, "sellerX").await;
    let (st, _, _) = call(&app, post_json("/api/sell", json!({"isbn": "9786040001212"}), &cookie)).await;
    assert_eq!(st, StatusCode::OK);
    let (_, sl, _) = call(
        &app,
        Request::builder()
            .uri("/api/sales/mine")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(sl["sales"].as_array().unwrap().len(), 1);
    assert_eq!(sl["sales"][0]["isbn"], "9786040001212");
}
