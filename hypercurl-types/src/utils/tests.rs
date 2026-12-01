use super::ArrayKeyValue;

#[test]
fn array_key_value_supports_copy_and_tuple_conversions() {
  let entry = ArrayKeyValue::from((7_u32, 42_u64));
  let copied = entry;
  assert_eq!(copied.key(), &7_u32);
  assert_eq!(copied.value(), &42_u64);
  assert_eq!(copied.into_key(), 7_u32);
  assert_eq!(entry.into_value(), 42_u64);
  assert_eq!(<(u32, u64)>::from(entry), (7_u32, 42_u64));
}

#[cfg(feature = "serde")]
#[test]
fn array_key_value_round_trips_as_two_element_json_array() {
  let raw = serde_json::json!(["xyz:AAPL", "200000000.0"]);
  let entry: ArrayKeyValue<String, String> = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(entry.key(), "xyz:AAPL");
  assert_eq!(entry.value(), "200000000.0");
  assert_eq!(serde_json::to_value(entry).unwrap(), raw);
  assert!(
    serde_json::from_value::<ArrayKeyValue<String, String>>(
      serde_json::json!({"key": "a", "value": "b"})
    )
    .is_err()
  );
}
