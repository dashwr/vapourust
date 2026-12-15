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
}
