//! Steam Connection Manager (CM) transport and reconnect state.

use std::collections::VecDeque;
use std::time::Duration;
use thiserror::Error;

/// Message type identifier for client handshake initiation.
pub const MSG_CLIENT_HELLO: u32 = 1;

/// Message type identifier for server handshake acknowledgement.
pub const MSG_SERVER_HELLO: u32 = 2;

/// Errors returned by CM transport operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CmError {
    /// Transport is not connected.
    #[error("cm transport is disconnected")]
    Disconnected,
    /// Handshake failed or was rejected by the peer.
    #[error("cm handshake failed: {0}")]
    HandshakeFailed(String),
    /// Underlying I/O or mock transport failure.
    #[error("cm transport i/o error: {0}")]
    Io(String),
    /// Malformed or unexpected protocol frame.
    #[error("cm protocol error: {0}")]
    Protocol(String),
}

/// A single framed message exchanged over a CM transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CmFrame {
    /// Numeric Steam message type identifier.
    pub msg_type: u32,
    /// Raw serialized message payload.
    pub payload: Vec<u8>,
}

impl CmFrame {
    /// Creates a new [`CmFrame`] with the given message type and payload.
    #[must_use]
    pub fn new(msg_type: u32, payload: Vec<u8>) -> Self {
        Self { msg_type, payload }
    }
}

/// Abstraction over a Connection Manager (CM) frame transport.
pub trait CmTransport {
    /// Establishes a connection to the CM endpoint.
    fn connect(&mut self) -> Result<(), CmError>;

    /// Sends a single frame over the active connection.
    fn send(&mut self, frame: CmFrame) -> Result<(), CmError>;

    /// Receives the next available frame from the active connection.
    fn recv(&mut self) -> Result<CmFrame, CmError>;

    /// Closes the active connection.
    fn disconnect(&mut self) -> Result<(), CmError>;
}

/// In-memory mock CM transport for deterministic testing without network I/O.
#[derive(Debug, Default)]
pub struct MockCmTransport {
    connected: bool,
    handshake_complete: bool,
    fail_next_connect: bool,
    sent_frames: Vec<CmFrame>,
    scripted_responses: VecDeque<CmFrame>,
}

impl MockCmTransport {
    /// Creates a new disconnected [`MockCmTransport`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues a scripted response frame to be returned by [`CmTransport::recv`].
    pub fn push_response(&mut self, frame: CmFrame) {
        self.scripted_responses.push_back(frame);
    }

    /// Configures the next [`CmTransport::connect`] call to fail with [`CmError::Io`].
    pub fn fail_next_connect(&mut self) {
        self.fail_next_connect = true;
    }

    /// Returns `true` if the mock transport is currently connected.
    #[must_use]
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    /// Returns `true` if a `ClientHello` handshake frame has been observed.
    #[must_use]
    pub fn handshake_complete(&self) -> bool {
        self.handshake_complete
    }

    /// Returns all frames sent through [`CmTransport::send`].
    #[must_use]
    pub fn sent_frames(&self) -> &[CmFrame] {
        &self.sent_frames
    }
}

impl CmTransport for MockCmTransport {
    fn connect(&mut self) -> Result<(), CmError> {
        if self.fail_next_connect {
            self.fail_next_connect = false;
            return Err(CmError::Io("simulated connect failure".to_string()));
        }
        self.connected = true;
        self.handshake_complete = false;
        Ok(())
    }

    fn send(&mut self, frame: CmFrame) -> Result<(), CmError> {
        if !self.connected {
            return Err(CmError::Disconnected);
        }
        if frame.msg_type == MSG_CLIENT_HELLO {
            self.handshake_complete = true;
            if self.scripted_responses.is_empty() {
                self.scripted_responses
                    .push_back(CmFrame::new(MSG_SERVER_HELLO, b"server-hello".to_vec()));
            }
        }
        self.sent_frames.push(frame);
        Ok(())
    }

    fn recv(&mut self) -> Result<CmFrame, CmError> {
        if !self.connected {
            return Err(CmError::Disconnected);
        }
        self.scripted_responses
            .pop_front()
            .ok_or_else(|| CmError::Io("no scripted response available".to_string()))
    }

    fn disconnect(&mut self) -> Result<(), CmError> {
        self.connected = false;
        Ok(())
    }
}

/// Tracks exponential reconnect backoff state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconnectState {
    attempt: u32,
    base_delay: Duration,
    max_delay: Duration,
}

impl ReconnectState {
    /// Creates a new [`ReconnectState`] with the given base and maximum delays.
    #[must_use]
    pub fn new(base_delay: Duration, max_delay: Duration) -> Self {
        Self {
            attempt: 0,
            base_delay,
            max_delay,
        }
    }

    /// Returns the number of reconnect attempts recorded since the last reset.
    #[must_use]
    pub fn attempts(&self) -> u32 {
        self.attempt
    }

    /// Computes the next backoff delay and increments the attempt counter.
    pub fn next_delay(&mut self) -> Duration {
        let factor = 1u32.checked_shl(self.attempt).unwrap_or(u32::MAX);
        let delay = self.base_delay.saturating_mul(factor).min(self.max_delay);
        self.attempt = self.attempt.saturating_add(1);
        delay
    }

    /// Resets the reconnect attempt counter to zero.
    pub fn reset(&mut self) {
        self.attempt = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handshake_succeeds_with_mock_transport() {
        let mut transport = MockCmTransport::new();
        transport.connect().expect("connect should succeed");
        assert!(transport.is_connected());

        transport
            .send(CmFrame::new(MSG_CLIENT_HELLO, b"client-hello".to_vec()))
            .expect("send should succeed");
        assert!(transport.handshake_complete());

        let reply = transport.recv().expect("recv should return ServerHello");
        assert_eq!(reply.msg_type, MSG_SERVER_HELLO);
        assert_eq!(reply.payload, b"server-hello");

        transport.disconnect().expect("disconnect should succeed");
        assert!(!transport.is_connected());
    }

    #[test]
    fn send_and_recv_require_connection() {
        let mut transport = MockCmTransport::new();
        assert_eq!(
            transport.send(CmFrame::new(MSG_CLIENT_HELLO, Vec::new())),
            Err(CmError::Disconnected)
        );
        assert_eq!(transport.recv(), Err(CmError::Disconnected));
    }

    #[test]
    fn reconnect_backoff_exponential_and_capped() {
        let mut state = ReconnectState::new(Duration::from_millis(100), Duration::from_millis(500));
        assert_eq!(state.attempts(), 0);
        assert_eq!(state.next_delay(), Duration::from_millis(100));
        assert_eq!(state.next_delay(), Duration::from_millis(200));
        assert_eq!(state.next_delay(), Duration::from_millis(400));
        assert_eq!(state.next_delay(), Duration::from_millis(500));
        assert_eq!(state.next_delay(), Duration::from_millis(500));
        assert_eq!(state.attempts(), 5);

        state.reset();
        assert_eq!(state.attempts(), 0);
        assert_eq!(state.next_delay(), Duration::from_millis(100));
    }

    #[test]
    fn reconnect_with_mock_transport_after_failure() {
        let mut transport = MockCmTransport::new();
        let mut backoff = ReconnectState::new(Duration::from_millis(50), Duration::from_secs(1));

        transport.fail_next_connect();
        assert!(transport.connect().is_err());
        assert_eq!(backoff.next_delay(), Duration::from_millis(50));

        transport.connect().expect("retry connect should succeed");
        backoff.reset();
        assert_eq!(backoff.attempts(), 0);
    }
}
