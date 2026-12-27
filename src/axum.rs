//! axum 0.8 integration (feature `axum`).
//!
//! ```no_run
//! use axum::{routing::post, Router};
//! use hitechcloud_sender_web::axum::{webhook_layer, VerifiedWebhook, SenderWebhook};
//!
//! async fn handle(VerifiedWebhook(event): SenderWebhook) -> &'static str {
//!     println!("{} {}", event.event_type, event.data);
//!     "ok"
//! }
//!
//! let app: Router = Router::new()
//!     .route("/webhooks/sender", post(handle))
//!     .layer(webhook_layer());
//! ```

use std::sync::Arc;

use axum::Extension;

pub use hitechcloud_core::axum::{client_layer, header_pairs, SharedClient, VerifiedWebhook};

use crate::{sdk, SenderVerifier};

/// Extractor yielding a verified [`crate::WebhookEvent`]; 401 JSON `invalid_signature` on failure.
pub type SenderWebhook = VerifiedWebhook<SenderVerifier>;

/// Extractor for the shared SDK client registered with [`client_layer`].
pub type SenderClient = SharedClient<sdk::Client>;

/// Layer registering a verifier that reads `HITECHCLOUD_SENDER_WEBHOOK_SECRET`.
pub fn webhook_layer() -> Extension<Arc<SenderVerifier>> {
    webhook_layer_with(SenderVerifier::from_env())
}

/// Layer registering a given verifier.
pub fn webhook_layer_with(verifier: SenderVerifier) -> Extension<Arc<SenderVerifier>> {
    hitechcloud_core::axum::webhook_layer(verifier)
}
