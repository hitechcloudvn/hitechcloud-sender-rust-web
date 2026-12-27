//! actix-web 4 integration (feature `actix`).
//!
//! ```no_run
//! use actix_web::{web, App};
//! use hitechcloud_sender_web::actix::{webhook_data, VerifiedWebhook, SenderWebhook};
//!
//! async fn handle(VerifiedWebhook(event): SenderWebhook) -> &'static str {
//!     println!("{} {}", event.event_type, event.data);
//!     "ok"
//! }
//!
//! let _app = App::new()
//!     .app_data(webhook_data())
//!     .route("/webhooks/sender", web::post().to(handle));
//! ```

use actix_web::web;

pub use hitechcloud_core::actix::{client_data, header_pairs, SharedClient, VerifiedWebhook};

use crate::{sdk, SenderVerifier};

/// Extractor yielding a verified [`crate::WebhookEvent`]; 401 JSON `invalid_signature` on failure.
pub type SenderWebhook = VerifiedWebhook<SenderVerifier>;

/// Extractor for the shared SDK client registered with [`client_data`].
pub type SenderClient = SharedClient<sdk::Client>;

/// App data registering a verifier that reads `HITECHCLOUD_SENDER_WEBHOOK_SECRET`.
pub fn webhook_data() -> web::Data<SenderVerifier> {
    webhook_data_with(SenderVerifier::from_env())
}

/// App data registering a given verifier.
pub fn webhook_data_with(verifier: SenderVerifier) -> web::Data<SenderVerifier> {
    hitechcloud_core::actix::webhook_data(verifier)
}
