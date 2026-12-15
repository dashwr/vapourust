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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_session() -> StoredSession {
        StoredSession {
            account_name: "dasher".to_owned(),
            steam_id: 76561198000000001,
            refresh_token: "refresh-token-fixture".to_owned(),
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
}
