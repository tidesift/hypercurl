/// Deterministic, strictly monotonic millisecond nonce generator for Hyperliquid `/exchange` actions.
///
/// Hyperliquid requires each signed `/exchange` request's `nonce` to be a unique,
/// increasing millisecond timestamp close to current UTC time. Because this generator
/// never reads the system clock directly, callers supply `now_ms` explicitly (supporting
/// native `std::time::SystemTime`, browser `Date.now()`, Python `time.time_ns() // 1_000_000`,
/// and deterministic test clocks).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default)]
pub struct NonceGenerator {
  last: u64,
}

impl NonceGenerator {
  /// Creates a new generator starting at `0`.
  #[inline(always)]
  pub const fn new() -> Self {
    Self { last: 0 }
  }

  /// Creates a new generator seeded with the last previously emitted nonce.
  #[inline(always)]
  pub const fn with_last(last: u64) -> Self {
    Self { last }
  }

  /// Returns the most recently generated nonce (`0` if none has been emitted yet).
  #[inline(always)]
  pub const fn last(&self) -> u64 {
    self.last
  }

  /// Generates the next strictly increasing nonce given the current wall-clock time in milliseconds.
  ///
  /// If `now_ms` is greater than [`last`](Self::last), returns `now_ms`; otherwise advances
  /// by 1 millisecond so rapid bursts within the same millisecond still produce unique nonces.
  #[inline]
  pub fn next(&mut self, now_ms: u64) -> u64 {
    let next = if now_ms > self.last {
      now_ms
    } else {
      self.last.saturating_add(1)
    };
    self.last = next;
    next
  }
}

#[cfg(test)]
mod tests;
