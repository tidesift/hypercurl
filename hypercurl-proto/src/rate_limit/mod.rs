#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

/// Default Hyperliquid Core REST IP rate-limit capacity (1,200 weight per minute).
pub const DEFAULT_WEIGHT_LIMIT: u32 = 1_200;

/// Default Hyperliquid Core REST IP rate-limit window duration in milliseconds (60 seconds).
pub const DEFAULT_WINDOW_MS: u64 = 60_000;

/// Configuration for [`RateLimitBudget`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  new(const, attrs(inline)),
  with(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RateLimitConfig {
  /// Maximum weight permitted per window.
  pub max_weight: u32,
  /// Rolling refill window duration in milliseconds.
  pub window_ms: u64,
}

impl RateLimitConfig {
  /// Creates the default Hyperliquid public IP rate-limit configuration (`1,200` weight / `60,000` ms).
  #[inline(always)]
  pub const fn public_default() -> Self {
    Self::new(DEFAULT_WEIGHT_LIMIT, DEFAULT_WINDOW_MS)
  }
}

impl Default for RateLimitConfig {
  #[inline(always)]
  fn default() -> Self {
    Self::public_default()
  }
}

/// Deterministic, Sans-I/O weight-based rate-limit budget tracker for Hyperliquid HTTP APIs.
///
/// Tracks weight consumption across a rolling refill window and explicit server `Retry-After`
/// cool-downs using caller-supplied monotonic millisecond timestamps (`now_ms`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
pub struct RateLimitBudget {
  /// The normalized configuration.
  config: RateLimitConfig,
  /// Remaining weight scaled by `window_ms` so refills use exact integer arithmetic
  /// without floating-point drift.
  #[view(skip)]
  scaled_available: u128,
  #[view(skip)]
  last_refill_ms: u64,
  #[view(skip)]
  blocked_until_ms: u64,
}

impl RateLimitBudget {
  /// Creates a new full budget initialized at `now_ms`.
  #[inline]
  pub const fn new(config: RateLimitConfig, now_ms: u64) -> Self {
    let window_ms = if config.window_ms == 0 {
      1
    } else {
      config.window_ms
    };
    let normalized = RateLimitConfig {
      max_weight: config.max_weight,
      window_ms,
    };
    Self {
      config: normalized,
      scaled_available: (normalized.max_weight as u128) * (window_ms as u128),
      last_refill_ms: now_ms,
      blocked_until_ms: now_ms,
    }
  }

  /// Creates a budget with Hyperliquid's default 1,200 weight / 60s window initialized at `now_ms`.
  #[inline]
  pub const fn with_defaults(now_ms: u64) -> Self {
    Self::new(
      RateLimitConfig {
        max_weight: DEFAULT_WEIGHT_LIMIT,
        window_ms: DEFAULT_WINDOW_MS,
      },
      now_ms,
    )
  }

  /// Advances internal refill state to `now_ms` (saturating if `now_ms` precedes `last_refill_ms`).
  fn refill(&mut self, now_ms: u64) {
    let elapsed = now_ms.saturating_sub(self.last_refill_ms);
    if elapsed == 0 {
      return;
    }
    self.last_refill_ms = now_ms;
    let capacity = (self.config.max_weight as u128) * (self.config.window_ms as u128);
    let added = (elapsed as u128).saturating_mul(self.config.max_weight as u128);
    self.scaled_available = self.scaled_available.saturating_add(added).min(capacity);
  }

  /// Returns the whole-unit weight currently available at `now_ms` (`0` while a `Retry-After`
  /// cooldown is active).
  #[inline]
  pub fn available(&mut self, now_ms: u64) -> u32 {
    self.refill(now_ms);
    if now_ms < self.blocked_until_ms {
      return 0;
    }
    (self.scaled_available / (self.config.window_ms as u128)) as u32
  }

  /// Attempts to reserve `weight` units at `now_ms`.
  ///
  /// Returns `Ok(())` if the budget covers `weight`, or `Err(wait_ms)` indicating how many
  /// milliseconds the caller should wait before retrying.
  pub fn try_consume(&mut self, now_ms: u64, weight: u32) -> Result<(), u64> {
    self.refill(now_ms);
    if now_ms < self.blocked_until_ms {
      return Err(self.blocked_until_ms - now_ms);
    }
    let needed = (weight as u128) * (self.config.window_ms as u128);
    if self.scaled_available >= needed {
      self.scaled_available -= needed;
      return Ok(());
    }
    if self.config.max_weight == 0 {
      return Err(u64::MAX);
    }
    let deficit = needed - self.scaled_available;
    let rate = self.config.max_weight as u128;
    let wait_ms = deficit.div_ceil(rate);
    Err(u64::try_from(wait_ms).unwrap_or(u64::MAX))
  }

  /// Records a server-imposed backoff (e.g., from an HTTP 429 `Retry-After` header).
  #[inline]
  pub fn record_retry_after(&mut self, now_ms: u64, retry_after_ms: u64) {
    self.refill(now_ms);
    let until = now_ms.saturating_add(retry_after_ms);
    if until > self.blocked_until_ms {
      self.blocked_until_ms = until;
    }
  }
}

#[cfg(test)]
mod tests;
