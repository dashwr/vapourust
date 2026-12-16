//! QR-based Steam authentication state machine and matrix generation.

use qrcode::{Color, QrCode};

use crate::session::StoredSession;

/// Boolean 2D QR code matrix for native GPUI rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    /// Width (and height) of the square QR matrix in modules.
    pub width: usize,
    /// Row-major module values (`true` = dark, `false` = light).
    pub modules: Vec<bool>,
}

impl QrMatrix {
    /// Generates a [`QrMatrix`] from the given challenge URL or payload.
    pub fn from_url(challenge_url: &str) -> Result<Self, String> {
        if challenge_url.is_empty() {
            return Err("challenge URL cannot be empty".to_owned());
        }

        let code = QrCode::new(challenge_url.as_bytes())
            .map_err(|err| format!("failed to generate QR code: {err}"))?;
        let width = code.width();
        let modules = code
            .to_colors()
            .into_iter()
            .map(|color| matches!(color, Color::Dark))
            .collect();

        Ok(Self { width, modules })
    }
}

/// Current state of a QR authentication flow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QrAuthState {
    /// No active QR authentication session.
    Idle,
    /// Waiting for the user to scan and approve the QR challenge.
    Polling {
        /// Active Steam QR challenge URL.
        challenge_url: String,
        /// Recommended polling interval in seconds.
        interval_secs: u64,
        /// Rendered QR matrix for the active challenge URL.
        matrix: QrMatrix,
    },
    /// User approved the QR challenge and a session was issued.
    Approved(StoredSession),
    /// The QR challenge expired before approval.
    Expired,
    /// The QR authentication flow failed with an error message.
    Failed(String),
}

/// Outcome of a single QR poll request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QrPollOutcome {
    /// Challenge is still awaiting user approval.
    Pending,
    /// Steam rotated the challenge URL; update the displayed QR code.
    NewChallengeUrl(String),
    /// User approved the challenge.
    Approved(StoredSession),
    /// Challenge expired.
    Expired,
}

/// State machine managing a QR authentication session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrAuthSession {
    state: QrAuthState,
}

impl Default for QrAuthSession {
    fn default() -> Self {
        Self {
            state: QrAuthState::Idle,
        }
    }
}

impl QrAuthSession {
    /// Starts a new QR authentication session in [`QrAuthState::Polling`].
    pub fn start(challenge_url: String, interval_secs: u64) -> Result<Self, String> {
        if interval_secs == 0 {
            return Err("polling interval must be greater than zero".to_owned());
        }

        let matrix = QrMatrix::from_url(&challenge_url)?;
        Ok(Self {
            state: QrAuthState::Polling {
                challenge_url,
                interval_secs,
                matrix,
            },
        })
    }

    /// Applies a [`QrPollOutcome`] transition to the session state.
    pub fn apply_poll(&mut self, outcome: QrPollOutcome) -> Result<(), String> {
        let interval_secs = match &self.state {
            QrAuthState::Polling { interval_secs, .. } => *interval_secs,
            _ => {
                return Err("cannot apply poll outcome when session is not polling".to_owned());
            }
        };

        match outcome {
            QrPollOutcome::Pending => Ok(()),
            QrPollOutcome::NewChallengeUrl(new_url) => {
                let matrix = QrMatrix::from_url(&new_url)?;
                self.state = QrAuthState::Polling {
                    challenge_url: new_url,
                    interval_secs,
                    matrix,
                };
                Ok(())
            }
            QrPollOutcome::Approved(session) => {
                self.state = QrAuthState::Approved(session);
                Ok(())
            }
            QrPollOutcome::Expired => {
                self.state = QrAuthState::Expired;
                Ok(())
            }
        }
    }

    /// Returns the current [`QrAuthState`].
    pub fn state(&self) -> &QrAuthState {
        &self.state
    }
}

/// Live Steam `BeginAuthSessionViaQR/v1` challenge payload.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveQrChallenge {
    pub client_id: u64,
    pub challenge_url: String,
    pub request_id: String,
    pub interval: f64,
}

/// Live Steam `PollAuthSessionStatus/v1` response payload.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LiveQrPoll {
    pub new_client_id: Option<u64>,
    pub new_challenge_url: Option<String>,
    pub refresh_token: Option<String>,
    pub access_token: Option<String>,
    pub account_name: Option<String>,
    pub had_remote_interaction: bool,
}

fn push_varint(buf: &mut Vec<u8>, mut v: u64) {
    loop {
        let byte = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            buf.push(byte);
            break;
        }
        buf.push(byte | 0x80);
    }
}

fn push_bytes_field(buf: &mut Vec<u8>, field_num: u32, data: &[u8]) {
    push_varint(buf, ((field_num as u64) << 3) | 2);
    push_varint(buf, data.len() as u64);
    buf.extend_from_slice(data);
}

fn push_varint_field(buf: &mut Vec<u8>, field_num: u32, val: u64) {
    push_varint(buf, (field_num as u64) << 3);
    push_varint(buf, val);
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64[((n >> 18) & 63) as usize] as char);
        out.push(B64[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            B64[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn b64_decode(input: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for b in input.bytes() {
        if b == b'=' || b.is_ascii_whitespace() {
            continue;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(format!("invalid base64 byte: {b}")),
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Ok(out)
}

/// Encodes `CAuthentication_BeginAuthSessionViaQR_Request` as base64 protobuf.
pub fn encode_begin_qr_request_b64(device_name: &str) -> String {
    let mut msg = Vec::new();
    push_bytes_field(&mut msg, 1, device_name.as_bytes());
    push_varint_field(&mut msg, 2, 2); // EAuthTokenPlatformType::k_EAuthTokenPlatformType_WebBrowser
    push_bytes_field(&mut msg, 4, b"Community");
    b64_encode(&msg)
}

/// Encodes `CAuthentication_PollAuthSessionStatus_Request` as base64 protobuf.
pub fn encode_poll_qr_request_b64(client_id: u64, request_id_b64: &str) -> Result<String, String> {
    let req_id = b64_decode(request_id_b64)?;
    let mut msg = Vec::new();
    push_varint_field(&mut msg, 1, client_id);
    push_bytes_field(&mut msg, 2, &req_id);
    Ok(b64_encode(&msg))
}

/// Parses JSON from `IAuthenticationService/BeginAuthSessionViaQR/v1/`.
pub fn parse_begin_qr_response(json_str: &str) -> Result<LiveQrChallenge, String> {
    let v: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let resp = v
        .get("response")
        .ok_or_else(|| "missing response object".to_owned())?;
    let client_id = resp
        .get("client_id")
        .and_then(|c| c.as_str())
        .and_then(|s| s.parse::<u64>().ok())
        .or_else(|| resp.get("client_id").and_then(|c| c.as_u64()))
        .ok_or_else(|| "missing client_id".to_owned())?;
    let challenge_url = resp
        .get("challenge_url")
        .and_then(|u| u.as_str())
        .ok_or_else(|| "missing challenge_url".to_owned())?
        .to_owned();
    let request_id = resp
        .get("request_id")
        .and_then(|r| r.as_str())
        .ok_or_else(|| "missing request_id".to_owned())?
        .to_owned();
    let interval = resp.get("interval").and_then(|i| i.as_f64()).unwrap_or(5.0);
    Ok(LiveQrChallenge {
        client_id,
        challenge_url,
        request_id,
        interval,
    })
}

/// Parses JSON from `IAuthenticationService/PollAuthSessionStatus/v1/`.
pub fn parse_poll_qr_response(json_str: &str) -> Result<LiveQrPoll, String> {
    let v: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| format!("invalid JSON: {e}"))?;
    let resp = v
        .get("response")
        .ok_or_else(|| "missing response object".to_owned())?;
    Ok(LiveQrPoll {
        new_client_id: resp
            .get("new_client_id")
            .and_then(|c| c.as_str())
            .and_then(|s| s.parse::<u64>().ok())
            .or_else(|| resp.get("new_client_id").and_then(|c| c.as_u64())),
        new_challenge_url: resp
            .get("new_challenge_url")
            .and_then(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned),
        refresh_token: resp
            .get("refresh_token")
            .and_then(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned),
        access_token: resp
            .get("access_token")
            .and_then(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned),
        account_name: resp
            .get("account_name")
            .and_then(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned),
        had_remote_interaction: resp
            .get("had_remote_interaction")
            .and_then(|b| b.as_bool())
            .unwrap_or(false),
    })
}

/// Starts a live QR authentication session against Steam's `IAuthenticationService`.
pub fn begin_qr_auth_session_live(device_name: &str) -> Result<LiveQrChallenge, String> {
    let b64 = encode_begin_qr_request_b64(device_name);
    let output = std::process::Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            "10",
            "-X",
            "POST",
            "https://api.steampowered.com/IAuthenticationService/BeginAuthSessionViaQR/v1/?format=json",
            "--data-urlencode",
            &format!("input_protobuf_encoded={b64}"),
        ])
        .output()
        .map_err(|e| format!("failed to run curl: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "curl failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let body = String::from_utf8_lossy(&output.stdout);
    parse_begin_qr_response(&body)
}

/// Polls Steam's `IAuthenticationService` for QR approval status.
pub fn poll_qr_auth_session_live(
    client_id: u64,
    request_id_b64: &str,
) -> Result<LiveQrPoll, String> {
    let b64 = encode_poll_qr_request_b64(client_id, request_id_b64)?;
    let output = std::process::Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            "10",
            "-X",
            "POST",
            "https://api.steampowered.com/IAuthenticationService/PollAuthSessionStatus/v1/?format=json",
            "--data-urlencode",
            &format!("input_protobuf_encoded={b64}"),
        ])
        .output()
        .map_err(|e| format!("failed to run curl: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "curl failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let body = String::from_utf8_lossy(&output.stdout);
    parse_poll_qr_response(&body)
}

fn push_fixed64_field(buf: &mut Vec<u8>, field_num: u32, val: u64) {
    push_varint(buf, ((field_num as u64) << 3) | 1);
    buf.extend_from_slice(&val.to_le_bytes());
}

/// Exchanges a `refresh_token` for a fresh `access_token` (and optional rotated `refresh_token`)
/// via `IAuthenticationService/GenerateAccessTokenForApp/v1/`.
pub fn generate_access_token_live(
    refresh_token: &str,
    steam_id: u64,
) -> Result<(String, Option<String>), String> {
    let mut msg = Vec::new();
    push_bytes_field(&mut msg, 1, refresh_token.as_bytes());
    push_fixed64_field(&mut msg, 2, steam_id);
    push_varint_field(&mut msg, 3, 1); // k_ETokenRenewalType_None

    let b64 = b64_encode(&msg);
    let output = std::process::Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            "10",
            "-X",
            "POST",
            "https://api.steampowered.com/IAuthenticationService/GenerateAccessTokenForApp/v1/?format=json",
            "--data-urlencode",
            &format!("input_protobuf_encoded={b64}"),
        ])
        .output()
        .map_err(|e| format!("failed to run curl: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "curl failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let v: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("invalid token refresh JSON: {e}"))?;
    let resp = v
        .get("response")
        .ok_or_else(|| "missing response object".to_owned())?;
    let access_token = resp
        .get("access_token")
        .and_then(|s| s.as_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "missing access_token in refresh response".to_owned())?
        .to_owned();
    let new_refresh = resp
        .get("refresh_token")
        .and_then(|s| s.as_str())
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    Ok((access_token, new_refresh))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_session() -> StoredSession {
        StoredSession {
            account_name: "dasher".to_owned(),
            steam_id: 76561198000000001,
            refresh_token: "refresh-token-fixture".to_owned(),
            access_token: None,
            remember_me: true,
        }
    }

    #[test]
    fn generates_valid_qr_matrix() {
        let matrix = QrMatrix::from_url("https://s.team/q/1/1234567890")
            .expect("valid challenge URL should produce a QR matrix");
        assert!(matrix.width > 0);
        assert_eq!(matrix.modules.len(), matrix.width * matrix.width);
        assert!(matrix.modules.iter().any(|&m| m));
        assert!(matrix.modules.iter().any(|&m| !m));
    }

    #[test]
    fn pending_then_approved_transitions_to_approved() {
        let mut session = QrAuthSession::start("https://s.team/q/1/initial".to_owned(), 5)
            .expect("session should start");

        session
            .apply_poll(QrPollOutcome::Pending)
            .expect("pending poll should succeed");
        assert!(matches!(
            session.state(),
            QrAuthState::Polling {
                interval_secs: 5,
                ..
            }
        ));

        let stored = sample_session();
        session
            .apply_poll(QrPollOutcome::Approved(stored.clone()))
            .expect("approved poll should succeed");
        assert_eq!(session.state(), &QrAuthState::Approved(stored));
    }

    #[test]
    fn pending_then_new_challenge_url_then_expired() {
        let mut session = QrAuthSession::start("https://s.team/q/1/initial".to_owned(), 5)
            .expect("session should start");

        session
            .apply_poll(QrPollOutcome::Pending)
            .expect("pending poll should succeed");

        let rotated_url = "https://s.team/q/1/rotated".to_owned();
        session
            .apply_poll(QrPollOutcome::NewChallengeUrl(rotated_url.clone()))
            .expect("new challenge URL should update polling state");

        match session.state() {
            QrAuthState::Polling {
                challenge_url,
                interval_secs,
                matrix,
            } => {
                assert_eq!(challenge_url, &rotated_url);
                assert_eq!(*interval_secs, 5);
                assert_eq!(matrix.modules.len(), matrix.width * matrix.width);
            }
            other => panic!("expected Polling state, got {other:?}"),
        }

        session
            .apply_poll(QrPollOutcome::Expired)
            .expect("expired poll should succeed");
        assert_eq!(session.state(), &QrAuthState::Expired);
    }

    #[test]
    fn encodes_begin_qr_and_parses_steam_responses() {
        let b64 = encode_begin_qr_request_b64("vapourust");
        assert!(!b64.is_empty());

        let begin_json = r#"{"response":{"client_id":"123456789","challenge_url":"https://s.team/q/1/987654","request_id":"AQIDBA==","interval":5.0}}"#;
        let challenge = parse_begin_qr_response(begin_json).expect("begin response should parse");
        assert_eq!(challenge.client_id, 123456789);
        assert_eq!(challenge.challenge_url, "https://s.team/q/1/987654");
        assert_eq!(challenge.request_id, "AQIDBA==");

        let poll_b64 = encode_poll_qr_request_b64(challenge.client_id, &challenge.request_id)
            .expect("poll request should encode");
        assert!(!poll_b64.is_empty());

        let poll_json = r#"{"response":{"account_name":"dasher","refresh_token":"tok123","access_token":"acc456"}}"#;
        let poll = parse_poll_qr_response(poll_json).expect("poll response should parse");
        assert_eq!(poll.account_name.as_deref(), Some("dasher"));
        assert_eq!(poll.refresh_token.as_deref(), Some("tok123"));
        assert_eq!(poll.access_token.as_deref(), Some("acc456"));
    }
}
