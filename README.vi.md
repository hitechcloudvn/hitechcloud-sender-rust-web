# HiTechCloud Sender cho axum và actix-web

[English](README.md)

Gói tích hợp framework web Rust cho [HiTechCloud Sender](https://developers.hitechcloud.vn/sdk): extractor xác minh webhook cho axum 0.8 và actix-web 4, cùng client [SDK HiTechCloud Sender](https://github.com/hitechcloudvn/hitechcloud-sender-sdk) dùng chung, xây trên [`hitechcloud-core`](https://github.com/hitechcloudvn/hitechcloud-rust-core).

## Cài đặt (trong khi crate chưa lên crates.io)

```toml
[dependencies]
hitechcloud-sender-web = { version = "0.1", features = ["axum"] }
```

Dùng `features = ["actix"]` cho actix-web.

## Cấu hình

| Biến | Công dụng |
| --- | --- |
| `HITECHCLOUD_SENDER_WEBHOOK_SECRET` | Secret ký webhook (bắt buộc để nhận webhook; không đặt: 500 `webhook_secret_not_configured`) |
| `HITECHCLOUD_SENDER_URL` | Địa chỉ API (mặc định `https://api-sender.hitechcloud.vn/v1`) |
| `HITECHCLOUD_SENDER_KEY`, `HITECHCLOUD_SENDER_SECRET` | Thông tin xác thực API cho client dùng chung |
| `HITECHCLOUD_SENDER_TIMEOUT`, `HITECHCLOUD_SENDER_MAX_RETRIES` | Thời gian chờ (giây) và số lần thử lại của client |

## axum

```rust
use axum::{routing::post, Router};
use hitechcloud_sender_web::axum::{
    client_layer, webhook_layer, VerifiedWebhook, SenderClient, SenderWebhook,
};

async fn webhook(client: SenderClient, VerifiedWebhook(event): SenderWebhook) -> &'static str {
    match event.event_type.as_str() {
        "email.accepted" => { /* event.data */ }
        _ => {}
    }
    "ok"
}

let app: Router = Router::new()
    .route("/webhooks/sender", post(webhook))
    .layer(webhook_layer())                                  // secret lấy từ HITECHCLOUD_SENDER_WEBHOOK_SECRET
    .layer(client_layer(hitechcloud_sender_web::client_from_env()?));
```

Với axum, extractor webhook đọc body nên phải là tham số cuối cùng của handler.

## actix-web

```rust
use actix_web::{web, App};
use hitechcloud_sender_web::actix::{client_data, webhook_data, VerifiedWebhook, SenderWebhook};

async fn webhook(VerifiedWebhook(event): SenderWebhook) -> &'static str {
    "ok"
}

App::new()
    .app_data(webhook_data())
    .app_data(client_data(hitechcloud_sender_web::client_from_env()?))
    .route("/webhooks/sender", web::post().to(webhook));
```

## Xác minh webhook

Extractor đọc nguyên văn body, kiểm tra header `X-HiTechCloud-Signature` bằng `verify_webhook` của SDK (`stripe_like`, header thời gian `X-HiTechCloud-Timestamp`, dung sai 300 giây) rồi mới chạy handler. Khi lỗi trả JSON `{"ok": false, "error": "...", "message": "..."}`:

| Mã | `error` | Khi nào |
| --- | --- | --- |
| 401 | `invalid_signature` | thiếu header, sai chữ ký, timestamp quá hạn hoặc JSON không hợp lệ |
| 500 | `webhook_secret_not_configured` | chưa đặt `HITECHCLOUD_SENDER_WEBHOOK_SECRET` |

`WebhookEvent` có `event_type`, `id`, `data` và toàn bộ `payload`. Các sự kiện được tài liệu hoá: `email.accepted`, `email.delivered`, `email.deferred`, `email.bounced`, `email.complained`, `email.suppressed`, `email.opened`, `email.clicked`, `email.unsubscribed`, `email.failed`, `inbound.received`, `webhook.test`.
Dùng `SenderVerifier::new(secret)` với `webhook_layer_with` / `webhook_data_with` để tự truyền secret, và `.with_tolerance(seconds)` để đổi khoảng thời gian chấp nhận.

## Ví dụ

```bash
HITECHCLOUD_SENDER_WEBHOOK_SECRET=... cargo run --example axum --features axum
HITECHCLOUD_SENDER_WEBHOOK_SECRET=... cargo run --example actix --features actix
```

## Phát triển

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Sinh tự động bởi hitechcloud-sdk-generator từ manifest HiTechCloud Sender; không sửa tay.

## Giấy phép

MIT, xem [LICENSE](LICENSE).
