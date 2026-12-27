//! Signed test delivery shared by the tests (generated from the reference implementation).
#![allow(dead_code)]

use hitechcloud_sender_web::SenderVerifier;

pub const SECRET: &str = "whsec_test";
pub const TIMESTAMP: i64 = 1700000000;
pub const BODY: &str = r#"{"event":"test.event","data":{"id":1}}"#;
pub const SIGNATURE: &str =
    "t=1700000000,v1=8f2c852a755818ab27fe07344539bc3caa56f10330082c41d7c9dc5d2ec092bb";
pub const SIGNATURE_HEADER: &str = "X-HiTechCloud-Signature";
/// `true` when the scheme signs a timestamp (stale deliveries are rejected).
pub const TIMESTAMPED: bool = true;

/// Headers of the signed delivery.
pub fn headers() -> Vec<(&'static str, String)> {
    vec![
        (SIGNATURE_HEADER, SIGNATURE.to_string()),
        ("X-HiTechCloud-Timestamp", TIMESTAMP.to_string()),
    ]
}

/// Verifier with the test secret and a clock fixed at the signing time.
pub fn verifier() -> SenderVerifier {
    SenderVerifier::new(SECRET).with_now(TIMESTAMP)
}

/// Stand-in for a client shared with the handlers.
pub struct FakeClient {
    pub name: &'static str,
}
