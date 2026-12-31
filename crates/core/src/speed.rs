//! The speed limit: at most five requests a second to one host.

use std::num::NonZeroU32;
use std::time::Duration;

use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};

use crate::scope::AllowedHost;

/// Five a second means one every 200 milliseconds.
const GAP: Duration = Duration::from_millis(200);

pub struct SpeedLimit {
    limiter: DefaultKeyedRateLimiter<String>,
}

impl SpeedLimit {
    pub fn new() -> Self {
        // One at a time. Without this, five requests could leave together and
        // five more within the same second.
        let quota = Quota::with_period(GAP)
            .unwrap_or(Quota::per_second(NonZeroU32::MIN))
            .allow_burst(NonZeroU32::MIN);
        SpeedLimit {
            limiter: RateLimiter::keyed(quota),
        }
    }

    /// Wait until this host may get its next request. It needs a ticket too.
    pub async fn wait(&self, host: &AllowedHost) {
        self.limiter.until_key_ready(&host.name().to_string()).await;
    }
}

impl Default for SpeedLimit {
    fn default() -> Self {
        SpeedLimit::new()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::scope::ticket_for_tests;

    #[tokio::test]
    async fn six_requests_take_a_second() {
        let speed = SpeedLimit::new();
        let host = ticket_for_tests("one.example");
        let start = Instant::now();
        for _ in 0..6 {
            speed.wait(&host).await;
        }
        assert!(start.elapsed() >= Duration::from_millis(990));
    }

    #[tokio::test]
    async fn hosts_do_not_slow_each_other() {
        let speed = SpeedLimit::new();
        let start = Instant::now();
        for name in ["a.example", "b.example", "c.example", "d.example"] {
            speed.wait(&ticket_for_tests(name)).await;
        }
        assert!(start.elapsed() < Duration::from_millis(400));
    }
}
