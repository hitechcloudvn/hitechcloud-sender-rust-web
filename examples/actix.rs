//! actix-web server receiving HiTechCloud Sender webhooks.
//!
//! `HITECHCLOUD_SENDER_WEBHOOK_SECRET=<secret from the portal> cargo run --example actix --features actix`
//! then point the webhook of your HiTechCloud Sender account at `https://<your host>/webhooks/sender`.

use actix_web::{web, App, HttpResponse, HttpServer};
use hitechcloud_sender_web::actix::{
    client_data, webhook_data, SenderClient, SenderWebhook, VerifiedWebhook,
};

async fn webhook(_client: SenderClient, VerifiedWebhook(event): SenderWebhook) -> HttpResponse {
    println!("{} {}", event.event_type, event.data);
    HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let client = hitechcloud_sender_web::client_from_env().map_err(std::io::Error::other)?;
    let client = client_data(client);
    let verifier = webhook_data();
    HttpServer::new(move || {
        App::new()
            .app_data(verifier.clone())
            .app_data(client.clone())
            .route("/webhooks/sender", web::post().to(webhook))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
