//! Direct Rust translation of upstream decentralized plugin authentication contracts.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// Sensitive credential string. Serialization is intentionally transparent for
/// wire compatibility, but Debug output is redacted to reduce accidental logging.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SensitiveString(String);

impl SensitiveString {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SensitiveString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SensitiveString(<redacted>)")
    }
}

/// Factory matching upstream `sensitive(s)`.
pub fn sensitive(value: impl Into<String>) -> SensitiveString {
    SensitiveString::new(value)
}

pub type MarketplaceSessionToken = SensitiveString;
pub type PluginTicket = SensitiveString;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Basic,
    Pro,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TokenExchangeRequest {
    #[serde(rename = "apiKey")]
    pub api_key: SensitiveString,
    pub audience: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TokenExchangeResponse {
    pub token: SensitiveString,
    #[serde(rename = "expiresAt")]
    pub expires_at: u64,
    pub kid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<Tier>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebSocketAuthMessage {
    #[serde(rename = "type")]
    pub message_type: String,
    pub v: u8,
    pub token: PluginTicket,
}

impl WebSocketAuthMessage {
    pub fn new(token: PluginTicket) -> Self {
        Self {
            message_type: "auth".into(),
            v: 1,
            token,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PkceConnectRequest {
    pub state: String,
    pub code_challenge: String,
    pub code_challenge_method: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PkceTokenExchange {
    pub grant_type: String,
    pub redirect_uri: String,
    pub client_id: String,
    pub code: String,
    pub code_verifier: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PkceTokenExchangeResponse {
    #[serde(rename = "apiKey")]
    pub api_key: SensitiveString,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<Tier>,
    #[serde(rename = "issuedAt", default, skip_serializing_if = "Option::is_none")]
    pub issued_at: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginJwtClaims {
    pub iss: String,
    pub sub: String,
    pub aud: String,
    pub exp: u64,
    pub nbf: u64,
    pub iat: u64,
    pub jti: String,
    pub tier: Tier,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuthErrorResponse {
    pub error: String,
    pub error_description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Jwk {
    pub kty: String,
    pub kid: String,
    #[serde(rename = "use", default, skip_serializing_if = "Option::is_none")]
    pub key_use: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub e: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JwksResponse {
    pub keys: Vec<Jwk>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_debug_is_redacted_but_wire_shape_is_string() {
        let secret = sensitive("abc123");
        assert_eq!(format!("{secret:?}"), "SensitiveString(<redacted>)");
        assert_eq!(
            serde_json::to_value(secret).unwrap(),
            serde_json::json!("abc123")
        );
    }

    #[test]
    fn websocket_auth_message_matches_upstream() {
        let message = WebSocketAuthMessage::new(sensitive("ticket"));
        assert_eq!(
            serde_json::to_value(message).unwrap(),
            serde_json::json!({"type":"auth","v":1,"token":"ticket"})
        );
    }
}
