//! Credentials-based Steam authentication state machine.

use crate::session::StoredSession;

/// Kind of Steam Guard second-factor challenge requested by the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardChallengeKind {
    /// A one-time code sent to the account's registered email address.
    EmailCode,
    /// A time-based one-time code from the Steam Mobile Authenticator.
    DeviceCode,
    /// An interactive confirmation prompt on the Steam Mobile app.
    DeviceConfirmation,
}

/// Lifecycle state of a credentials-based Steam authentication flow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialsAuthState {
    /// Initial state before login has started.
    Idle,
    /// Fetching the server RSA public key for password encryption.
    FetchingRsaKey,
    /// Submitting encrypted credentials to the authentication service.
    SubmittingCredentials,
    /// Waiting for the user to satisfy a Steam Guard challenge.
    AwaitingGuardCode(GuardChallengeKind),
    /// Authentication succeeded and yielded a persisted session.
    Authenticated(StoredSession),
    /// Authentication failed with a human-readable error message.
    Failed(String),
}

/// Server-provided RSA public key metadata used to encrypt account passwords.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RsaPublicKeyInfo {
    /// Hex-encoded RSA modulus.
    pub modulus_hex: String,
    /// Hex-encoded RSA public exponent.
    pub exponent_hex: String,
    /// Server timestamp associated with the RSA key.
    pub timestamp: u64,
}

/// State machine driving credentials-based Steam authentication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialsAuthClient {
    account_name: String,
    state: CredentialsAuthState,
    last_guard_code: Option<String>,
}

impl CredentialsAuthClient {
    /// Creates a new [`CredentialsAuthClient`] in the [`CredentialsAuthState::Idle`] state.
    #[must_use]
    pub fn new(account_name: String) -> Self {
        Self {
            account_name,
            state: CredentialsAuthState::Idle,
            last_guard_code: None,
        }
    }

    /// Returns the account name associated with this authentication flow.
    #[must_use]
    pub fn account_name(&self) -> &str {
        &self.account_name
    }

    /// Returns the current [`CredentialsAuthState`].
    #[must_use]
    pub fn state(&self) -> &CredentialsAuthState {
        &self.state
    }

    /// Returns the most recently submitted Steam Guard code, if any.
    #[must_use]
    pub fn last_guard_code(&self) -> Option<&str> {
        self.last_guard_code.as_deref()
    }

    /// Builds a deterministic RSA-abstracted credential payload and transitions to
    /// [`CredentialsAuthState::SubmittingCredentials`].
    pub fn begin_login(
        &mut self,
        rsa_key: &RsaPublicKeyInfo,
        password: &str,
    ) -> Result<Vec<u8>, String> {
        if self.account_name.trim().is_empty() {
            return Err("account name must not be empty".to_string());
        }
        if password.is_empty() {
            return Err("password must not be empty".to_string());
        }
        if rsa_key.modulus_hex.trim().is_empty() || rsa_key.exponent_hex.trim().is_empty() {
            return Err("rsa public key modulus and exponent must not be empty".to_string());
        }

        let payload = format!(
            "account={};ts={};mod={};exp={};pw_len={}",
            self.account_name,
            rsa_key.timestamp,
            rsa_key.modulus_hex,
            rsa_key.exponent_hex,
            password.len()
        )
        .into_bytes();

        self.state = CredentialsAuthState::SubmittingCredentials;
        Ok(payload)
    }

    /// Transitions the client into [`CredentialsAuthState::AwaitingGuardCode`] for `challenge`.
    pub fn on_server_challenge(&mut self, challenge: GuardChallengeKind) {
        self.state = CredentialsAuthState::AwaitingGuardCode(challenge);
    }

    /// Validates and records a Steam Guard code, transitioning back to
    /// [`CredentialsAuthState::SubmittingCredentials`].
    pub fn submit_guard_code(&mut self, code: &str) -> Result<(), String> {
        if !matches!(self.state, CredentialsAuthState::AwaitingGuardCode(_)) {
            return Err("not awaiting a steam guard code".to_string());
        }
        let trimmed = code.trim();
        if trimmed.is_empty() {
            return Err("steam guard code must not be empty".to_string());
        }

        self.last_guard_code = Some(trimmed.to_string());
        self.state = CredentialsAuthState::SubmittingCredentials;
        Ok(())
    }

    /// Marks authentication as complete with `session`.
    pub fn on_authenticated(&mut self, session: StoredSession) {
        self.state = CredentialsAuthState::Authenticated(session);
    }

    /// Marks authentication as failed with `msg`.
    pub fn on_error(&mut self, msg: String) {
        self.state = CredentialsAuthState::Failed(msg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_rsa_key() -> RsaPublicKeyInfo {
        RsaPublicKeyInfo {
            modulus_hex: "A1B2C3D4".to_string(),
            exponent_hex: "010001".to_string(),
            timestamp: 1_700_000_000,
        }
    }

    fn sample_session() -> StoredSession {
        StoredSession {
            account_name: "dasher".to_string(),
            steam_id: 76_561_198_000_000_001,
            refresh_token: "refresh-token-fixture".to_string(),
            access_token: None,
            remember_me: true,
        }
    }

    #[test]
    fn happy_path_without_guard_challenge() {
        let mut client = CredentialsAuthClient::new("dasher".to_string());
        assert_eq!(client.state(), &CredentialsAuthState::Idle);
        assert_eq!(client.account_name(), "dasher");

        let payload = client
            .begin_login(&sample_rsa_key(), "hunter2")
            .expect("begin_login should succeed");
        assert!(!payload.is_empty());
        assert_eq!(client.state(), &CredentialsAuthState::SubmittingCredentials);

        let session = sample_session();
        client.on_authenticated(session.clone());
        assert_eq!(
            client.state(),
            &CredentialsAuthState::Authenticated(session)
        );
    }

    #[test]
    fn steam_guard_email_and_device_challenges() {
        let mut client = CredentialsAuthClient::new("dasher".to_string());
        client
            .begin_login(&sample_rsa_key(), "hunter2")
            .expect("begin_login should succeed");

        client.on_server_challenge(GuardChallengeKind::EmailCode);
        assert_eq!(
            client.state(),
            &CredentialsAuthState::AwaitingGuardCode(GuardChallengeKind::EmailCode)
        );
        client
            .submit_guard_code("ABC12")
            .expect("email guard code should be accepted");
        assert_eq!(client.last_guard_code(), Some("ABC12"));
        assert_eq!(client.state(), &CredentialsAuthState::SubmittingCredentials);

        client.on_server_challenge(GuardChallengeKind::DeviceCode);
        assert_eq!(
            client.state(),
            &CredentialsAuthState::AwaitingGuardCode(GuardChallengeKind::DeviceCode)
        );
        client
            .submit_guard_code("99887")
            .expect("device guard code should be accepted");
        assert_eq!(client.last_guard_code(), Some("99887"));
        assert_eq!(client.state(), &CredentialsAuthState::SubmittingCredentials);

        let session = sample_session();
        client.on_authenticated(session.clone());
        assert_eq!(
            client.state(),
            &CredentialsAuthState::Authenticated(session)
        );
    }

    #[test]
    fn empty_guard_code_is_rejected() {
        let mut client = CredentialsAuthClient::new("dasher".to_string());
        client
            .begin_login(&sample_rsa_key(), "hunter2")
            .expect("begin_login should succeed");
        client.on_server_challenge(GuardChallengeKind::EmailCode);

        let err = client
            .submit_guard_code("   ")
            .expect_err("empty guard code must fail");
        assert!(err.contains("empty"));
        assert_eq!(
            client.state(),
            &CredentialsAuthState::AwaitingGuardCode(GuardChallengeKind::EmailCode)
        );
        assert_eq!(client.last_guard_code(), None);
    }

    #[test]
    fn error_state_records_message() {
        let mut client = CredentialsAuthClient::new("dasher".to_string());
        client
            .begin_login(&sample_rsa_key(), "hunter2")
            .expect("begin_login should succeed");

        client.on_error("invalid credentials".to_string());
        assert_eq!(
            client.state(),
            &CredentialsAuthState::Failed("invalid credentials".to_string())
        );
    }

    #[test]
    fn encrypts_password_with_rsa_public_key() {
        use rsa::traits::PublicKeyParts as _;
        let mut rng = rand::thread_rng();
        let priv_key = rsa::RsaPrivateKey::new(&mut rng, 1024).expect("keygen");
        let pub_key = priv_key.to_public_key();
        let info = RsaPublicKeyInfo {
            modulus_hex: format!("{:x}", pub_key.n()),
            exponent_hex: format!("{:x}", pub_key.e()),
            timestamp: 123456,
        };
        let b64 = encrypt_steam_password_b64(&info, "hunter2").expect("encrypt");
        assert!(!b64.is_empty());
    }
}

/// Live Steam `BeginAuthSessionViaCredentials/v1` challenge payload.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveCredentialsChallenge {
    pub client_id: u64,
    pub request_id: String,
    pub steam_id: u64,
    pub interval: f64,
    pub confirmation_types: Vec<u32>,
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

fn push_fixed64_field(buf: &mut Vec<u8>, field_num: u32, val: u64) {
    push_varint(buf, ((field_num as u64) << 3) | 1);
    buf.extend_from_slice(&val.to_le_bytes());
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

/// Encrypts a Steam password using the server RSA public key and returns base64 ciphertext.
pub fn encrypt_steam_password_b64(
    rsa_key: &RsaPublicKeyInfo,
    password: &str,
) -> Result<String, String> {
    use rsa::BigUint;
    let n = BigUint::parse_bytes(rsa_key.modulus_hex.trim().as_bytes(), 16)
        .ok_or_else(|| "invalid RSA modulus hex".to_owned())?;
    let e = BigUint::parse_bytes(rsa_key.exponent_hex.trim().as_bytes(), 16)
        .ok_or_else(|| "invalid RSA exponent hex".to_owned())?;
    let pub_key =
        rsa::RsaPublicKey::new(n, e).map_err(|err| format!("invalid RSA public key: {err}"))?;
    let mut rng = rand::thread_rng();
    let encrypted = pub_key
        .encrypt(&mut rng, rsa::Pkcs1v15Encrypt, password.as_bytes())
        .map_err(|err| format!("RSA encryption failed: {err}"))?;
    Ok(b64_encode(&encrypted))
}

/// Fetches Steam's RSA public key for `account_name`.
pub fn fetch_rsa_public_key_live(account_name: &str) -> Result<RsaPublicKeyInfo, String> {
    let output = std::process::Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            "10",
            "-G",
            "https://api.steampowered.com/IAuthenticationService/GetPasswordRSAPublicKey/v1/?format=json",
            "--data-urlencode",
            &format!("account_name={account_name}"),
        ])
        .output()
        .map_err(|e| format!("failed to run curl: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "curl failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let v: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|e| format!("invalid RSA key JSON: {e}"))?;
    let resp = v
        .get("response")
        .ok_or_else(|| "missing response object".to_owned())?;
    let modulus_hex = resp
        .get("publickey_mod")
        .and_then(|s| s.as_str())
        .ok_or_else(|| "missing publickey_mod".to_owned())?
        .to_owned();
    let exponent_hex = resp
        .get("publickey_exp")
        .and_then(|s| s.as_str())
        .ok_or_else(|| "missing publickey_exp".to_owned())?
        .to_owned();
    let timestamp = resp
        .get("timestamp")
        .and_then(|t| t.as_str())
        .and_then(|s| s.parse::<u64>().ok())
        .or_else(|| resp.get("timestamp").and_then(|t| t.as_u64()))
        .ok_or_else(|| "missing RSA timestamp".to_owned())?;
    Ok(RsaPublicKeyInfo {
        modulus_hex,
        exponent_hex,
        timestamp,
    })
}

/// Starts a live credentials authentication session against Steam's `IAuthenticationService`.
pub fn begin_credentials_auth_live(
    account_name: &str,
    password: &str,
    remember_me: bool,
) -> Result<LiveCredentialsChallenge, String> {
    let rsa_key = fetch_rsa_public_key_live(account_name)?;
    let encrypted_pw = encrypt_steam_password_b64(&rsa_key, password)?;

    let mut msg = Vec::new();
    push_bytes_field(&mut msg, 1, b"vapourust");
    push_bytes_field(&mut msg, 2, account_name.as_bytes());
    push_bytes_field(&mut msg, 3, encrypted_pw.as_bytes());
    push_varint_field(&mut msg, 4, rsa_key.timestamp);
    push_varint_field(&mut msg, 5, u64::from(remember_me));
    push_varint_field(&mut msg, 6, 2); // k_EAuthTokenPlatformType_WebBrowser
    push_varint_field(&mut msg, 7, if remember_me { 1 } else { 2 });
    push_bytes_field(&mut msg, 8, b"Community");

    let b64 = b64_encode(&msg);
    let output = std::process::Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            "10",
            "-X",
            "POST",
            "https://api.steampowered.com/IAuthenticationService/BeginAuthSessionViaCredentials/v1/?format=json",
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
    let v: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|e| format!("invalid auth JSON: {e}"))?;
    let resp = v
        .get("response")
        .ok_or_else(|| "Invalid account name or password.".to_owned())?;
    let client_id = resp
        .get("client_id")
        .and_then(|c| c.as_str())
        .and_then(|s| s.parse::<u64>().ok())
        .or_else(|| resp.get("client_id").and_then(|c| c.as_u64()))
        .ok_or_else(|| {
            resp.get("extended_error_message")
                .and_then(|s| s.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("Invalid account name or password.")
                .to_owned()
        })?;
    let request_id = resp
        .get("request_id")
        .and_then(|r| r.as_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Invalid account name or password.".to_owned())?
        .to_owned();
    let steam_id = resp
        .get("steamid")
        .and_then(|s| s.as_str())
        .and_then(|s| s.parse::<u64>().ok())
        .or_else(|| resp.get("steamid").and_then(|s| s.as_u64()))
        .unwrap_or(0);
    let interval = resp.get("interval").and_then(|i| i.as_f64()).unwrap_or(5.0);
    let confirmation_types = resp
        .get("allowed_confirmations")
        .and_then(|a| a.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.get("confirmation_type").and_then(|t| t.as_u64()))
                .map(|t| t as u32)
                .collect()
        })
        .unwrap_or_default();

    Ok(LiveCredentialsChallenge {
        client_id,
        request_id,
        steam_id,
        interval,
        confirmation_types,
    })
}

/// Submits a Steam Guard code for an active credentials authentication session.
pub fn submit_steam_guard_code_live(
    client_id: u64,
    steam_id: u64,
    code: &str,
    code_type: u32,
) -> Result<(), String> {
    let mut msg = Vec::new();
    push_varint_field(&mut msg, 1, client_id);
    push_fixed64_field(&mut msg, 2, steam_id);
    push_bytes_field(&mut msg, 3, code.trim().as_bytes());
    push_varint_field(&mut msg, 4, u64::from(code_type));

    let b64 = b64_encode(&msg);
    let output = std::process::Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            "10",
            "-X",
            "POST",
            "https://api.steampowered.com/IAuthenticationService/UpdateAuthSessionWithSteamGuardCode/v1/?format=json",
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
    Ok(())
}
