use super::NonceGenerator;

#[test]
fn strictly_monotonic_across_bursts_and_clock_skew() {
  let mut generator = NonceGenerator::new();
  assert_eq!(generator.last(), 0);
  assert_eq!(generator.next(1_700_000_000_000), 1_700_000_000_000);
  // Same millisecond burst increments by 1.
  assert_eq!(generator.next(1_700_000_000_000), 1_700_000_000_001);
  assert_eq!(generator.next(1_700_000_000_000), 1_700_000_000_002);
  // Backwards wall clock never regresses.
  assert_eq!(generator.next(1_699_999_999_999), 1_700_000_000_003);
  // Forward jump catches up to wall clock.
  assert_eq!(generator.next(1_700_000_005_000), 1_700_000_005_000);
  assert_eq!(generator.last(), 1_700_000_005_000);
}
