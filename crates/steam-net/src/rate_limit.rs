use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Configuration for a token bucket rate limiter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BucketConfig {
    /// Maximum number of tokens the bucket can hold.
    pub capacity: f64,
    /// Number of tokens added per second.
    pub refill_per_sec: f64,
}

impl Default for BucketConfig {
    fn default() -> Self {
        Self {
            capacity: 5.0,
            refill_per_sec: 1.0,
        }
    }
}

#[derive(Debug, Clone)]
struct TokenBucket {
    tokens: f64,
    last_refill: Instant,
    config: BucketConfig,
}

impl TokenBucket {
    fn new(config: BucketConfig, now: Instant) -> Self {
        Self {
            tokens: config.capacity.max(0.0),
            last_refill: now,
            config,
        }
    }

    fn refill(&mut self, now: Instant) {
        let elapsed = now
            .saturating_duration_since(self.last_refill)
            .as_secs_f64();
        if elapsed > 0.0 && self.config.refill_per_sec > 0.0 {
            self.tokens = (self.tokens + elapsed * self.config.refill_per_sec)
                .min(self.config.capacity.max(0.0));
        }
        if now > self.last_refill {
            self.last_refill = now;
        }
    }

    fn try_acquire(&mut self, now: Instant) -> bool {
        self.refill(now);
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    fn time_until_available(&mut self, now: Instant) -> Duration {
        self.refill(now);
        if self.tokens >= 1.0 {
            Duration::ZERO
        } else if self.config.refill_per_sec <= 0.0 {
            Duration::MAX
        } else {
            let needed = 1.0 - self.tokens;
            Duration::from_secs_f64(needed / self.config.refill_per_sec)
        }
    }
}

/// Conservative per-endpoint token bucket rate limiter.
#[derive(Debug)]
pub struct RateLimiter {
    default_config: BucketConfig,
    buckets: Mutex<HashMap<String, TokenBucket>>,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new(BucketConfig::default())
    }
}

impl RateLimiter {
    /// Creates a new `RateLimiter` with the given default bucket configuration.
    pub fn new(default_config: BucketConfig) -> Self {
        Self {
            default_config,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// Configures a specific endpoint with a custom `BucketConfig`.
    pub fn configure_endpoint(
        &self,
        endpoint: impl Into<String>,
        config: BucketConfig,
        now: Instant,
    ) {
        let mut buckets = self.buckets.lock().expect("rate limiter mutex poisoned");
        buckets.insert(endpoint.into(), TokenBucket::new(config, now));
    }

    /// Attempts to consume one token for `endpoint` at `now`.
    /// Returns `true` if allowed, `false` if throttled.
    pub fn try_acquire(&self, endpoint: &str, now: Instant) -> bool {
        let mut buckets = self.buckets.lock().expect("rate limiter mutex poisoned");
        let bucket = buckets
            .entry(endpoint.to_string())
            .or_insert_with(|| TokenBucket::new(self.default_config, now));
        bucket.try_acquire(now)
    }

    /// Returns the duration until at least one token is available for `endpoint` at `now`.
    pub fn time_until_available(&self, endpoint: &str, now: Instant) -> Duration {
        let mut buckets = self.buckets.lock().expect("rate limiter mutex poisoned");
        let bucket = buckets
            .entry(endpoint.to_string())
            .or_insert_with(|| TokenBucket::new(self.default_config, now));
        bucket.time_until_available(now)
    }
}

/// Exponential backoff policy with deterministic seeded jitter for 429 and 5xx responses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackoffPolicy {
    pub base_delay: Duration,
    pub max_delay: Duration,
    pub max_retries: u32,
    pub jitter_seed: u64,
}

impl Default for BackoffPolicy {
    fn default() -> Self {
        Self {
            base_delay: Duration::from_millis(500),
            max_delay: Duration::from_secs(30),
            max_retries: 4,
            jitter_seed: 0x9e37_79b9_7f4a_7c15,
        }
    }
}

impl BackoffPolicy {
    /// Returns `true` if the HTTP status code warrants a retry (`429` or `5xx`).
    pub fn should_retry_status(status: u16) -> bool {
        status == 429 || (500..600).contains(&status)
    }

    /// Computes the delay for a zero-based retry `attempt`, applying exponential backoff
    /// plus deterministic jitter in `[0%, 25%)` of the exponential delay, capped at `max_delay`.
    pub fn delay_for_attempt(&self, attempt: u32) -> Duration {
        let shift = attempt.min(31);
        let multiplier = 1u64 << shift;
        let base_ms = self.base_delay.as_millis() as u64;
        let exp_ms = base_ms.saturating_mul(multiplier);
        let max_ms = self.max_delay.as_millis() as u64;
        let capped_ms = exp_ms.min(max_ms);

        let jitter_fraction = deterministic_unit_fraction(self.jitter_seed, attempt) * 0.25;
        let jitter_ms = (capped_ms as f64 * jitter_fraction) as u64;
        Duration::from_millis(capped_ms.saturating_add(jitter_ms).min(max_ms))
    }
}

fn deterministic_unit_fraction(seed: u64, attempt: u32) -> f64 {
    let mut x = seed ^ (attempt as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    (x as f64) / (u64::MAX as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_consumption_and_throttling() {
        let start = Instant::now();
        let limiter = RateLimiter::new(BucketConfig {
            capacity: 2.0,
            refill_per_sec: 1.0,
        });

        assert!(limiter.try_acquire("ISteamUser/GetPlayerSummaries", start));
        assert!(limiter.try_acquire("ISteamUser/GetPlayerSummaries", start));
        assert!(!limiter.try_acquire("ISteamUser/GetPlayerSummaries", start));

        // Independent endpoint still has its own full bucket.
        assert!(limiter.try_acquire("IPlayerService/GetOwnedGames", start));

        // Wait 500ms -> 0.5 tokens, still throttled.
        let half_sec = start + Duration::from_millis(500);
        assert!(!limiter.try_acquire("ISteamUser/GetPlayerSummaries", half_sec));
        assert_eq!(
            limiter.time_until_available("ISteamUser/GetPlayerSummaries", half_sec),
            Duration::from_millis(500)
        );

        // Wait another 500ms -> 1.0 token, allowed.
        let one_sec = start + Duration::from_secs(1);
        assert!(limiter.try_acquire("ISteamUser/GetPlayerSummaries", one_sec));
    }

    #[test]
    fn backoff_calculation_and_status_matching() {
        assert!(BackoffPolicy::should_retry_status(429));
        assert!(BackoffPolicy::should_retry_status(500));
        assert!(BackoffPolicy::should_retry_status(503));
        assert!(!BackoffPolicy::should_retry_status(200));
        assert!(!BackoffPolicy::should_retry_status(404));

        let policy = BackoffPolicy {
            base_delay: Duration::from_millis(100),
            max_delay: Duration::from_millis(500),
            max_retries: 4,
            jitter_seed: 42,
        };

        let d0 = policy.delay_for_attempt(0);
        let d1 = policy.delay_for_attempt(1);
        let d2 = policy.delay_for_attempt(2);
        let d5 = policy.delay_for_attempt(5);

        assert!(d0 >= Duration::from_millis(100) && d0 <= Duration::from_millis(125));
        assert!(d1 >= Duration::from_millis(200) && d1 <= Duration::from_millis(250));
        assert!(d2 >= Duration::from_millis(400) && d2 <= Duration::from_millis(500));
        assert_eq!(d5, Duration::from_millis(500));

        // Deterministic: same attempt produces identical delay.
        assert_eq!(d1, policy.delay_for_attempt(1));
    }
}
