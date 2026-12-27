//! axum server receiving HiTechCloud Sender webhooks.
//!
//! `HITECHCLOUD_SENDER_WEBHOOK_SECRET=<secret from the portal> cargo run --example axum --features axum`
//! then point the webhook of your HiTechCloud Sender account at `https://<your host>/webhooks/sender`.

use axum::{routing::post, Json, Router};
use hitechcloud_sender_web::axum::{
    client_layer, webhook_layer, SenderClient, SenderWebhook, VerifiedWebhook,
};
use serde_json::{json, Value};

async fn webhook(_client: SenderClient, VerifiedWebhook(event): SenderWebhook) -> Json<Value> {
    // The client is shared by every handler, e.g. to fetch more details about the event.
    println!("{} {}", event.event_type, event.data);
    Json(json!({ "ok": true }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = hitechcloud_sender_web::client_from_env()?;
    let app = Router::new()
        .route("/webhooks/sender", post(webhook))
        .layer(webhook_layer())
        .layer(client_layer(client));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
