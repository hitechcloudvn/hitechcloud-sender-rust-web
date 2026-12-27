# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-27

### Added
- `SenderVerifier` implementing `hitechcloud_core::WebhookVerifier` with the HiTechCloud Sender SDK (`stripe_like` signatures), secret from `HITECHCLOUD_SENDER_WEBHOOK_SECRET`.
- `WebhookEvent` with event type, id, data and the full payload.
- Configuration helpers (`config_loader`, `load_config`, `client_options`, `client_from_env`).
- Feature `axum`: `SenderWebhook` extractor, `webhook_layer`, `SenderClient`.
- Feature `actix`: `SenderWebhook` extractor, `webhook_data`, `SenderClient`.
