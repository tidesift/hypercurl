use super::*;

#[test]
fn consumes_refills_and_respects_retry_after() {
  let mut budget = RateLimitBudget::with_defaults(1_000);
  assert_eq!(budget.available(1_000), 1_200);
  assert_eq!(budget.try_consume(1_000, 1_200), Ok(()));
  assert_eq!(budget.available(1_000), 0);

  // Need 20 weight at 1200 / 60_000ms = 1 weight per 50ms -> 1000ms wait.
  assert_eq!(budget.try_consume(1_000, 20), Err(1_000));
  assert_eq!(budget.try_consume(1_999, 20), Err(1));
  assert_eq!(budget.try_consume(2_000, 20), Ok(()));

  // Explicit Retry-After blocks even if token bucket has capacity.
  budget.record_retry_after(62_000, 5_000);
  assert_eq!(budget.available(62_000), 0);
  assert_eq!(budget.try_consume(64_000, 2), Err(3_000));
  assert_eq!(budget.try_consume(67_000, 2), Ok(()));
}

#[cfg(feature = "serde")]
#[test]
fn rate_limit_config_rejects_unknown_fields() {
  let valid: RateLimitConfig =
    serde_json::from_str(r#"{"maxWeight":1200,"windowMs":60000}"#).unwrap();
  assert_eq!(valid, RateLimitConfig::public_default());

  let extra =
    serde_json::from_str::<RateLimitConfig>(r#"{"maxWeight":1200,"windowMs":60000,"extra":1}"#);
  assert!(extra.is_err());
}
