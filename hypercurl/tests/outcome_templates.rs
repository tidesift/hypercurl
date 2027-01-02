#![cfg(feature = "serde")]

use hypercurl::info::prediction::{
  OutcomeTemplate, QuestionOutcomeRole, StandaloneOutcomeRole, ValueFormat,
};
use serde_json::{Value, json};

fn template(role: Value, keywords: Value) -> Value {
  json!({"id": "example", "role": role, "name": "{name}", "description": "details", "keywords": keywords})
}

#[test]
fn each_template_role_preserves_its_payload() {
  let raw = template(
    json!({"standaloneOutcome": {"sideNames": ["Yes", "No"]}}),
    json!([]),
  );
  let parsed: OutcomeTemplate = serde_json::from_value(raw.clone()).unwrap();
  assert!(parsed.role().is_standalone_outcome());
  let role: &StandaloneOutcomeRole = parsed.role().standalone_outcome().unwrap();
  let names = role.side_names();
  assert_eq!((names[0].as_str(), names[1].as_str()), ("Yes", "No"));
  assert!(parsed.role().question_outcome().is_none());
  assert_eq!(serde_json::to_value(parsed).unwrap(), raw);

  let raw = template(json!("question"), json!([]));
  let parsed: OutcomeTemplate = serde_json::from_value(raw.clone()).unwrap();
  assert!(parsed.role().is_question());
  assert!(parsed.role().standalone_outcome().is_none());
  assert!(parsed.role().question_outcome().is_none());
  assert_eq!(serde_json::to_value(parsed).unwrap(), raw);

  let raw = template(
    json!({"questionOutcome": {"parent": "parentQuestion"}}),
    json!([]),
  );
  let parsed: OutcomeTemplate = serde_json::from_value(raw.clone()).unwrap();
  assert!(parsed.role().is_question_outcome());
  let role: &QuestionOutcomeRole = parsed.role().question_outcome().unwrap();
  assert_eq!(role.parent_template_id_ref(), "parentQuestion");
  assert_eq!(role.parent_template_id().as_str(), "parentQuestion");
  assert!(parsed.role().standalone_outcome().is_none());
  assert_eq!(serde_json::to_value(parsed).unwrap(), raw);
}

#[test]
fn keyword_pairs_preserve_all_seven_format_spellings() {
  let expected = [
    ("datetime", "dateTime", ValueFormat::DateTime),
    ("date", "date", ValueFormat::Date),
    ("text", "string", ValueFormat::String),
    ("short", "shortString", ValueFormat::ShortString),
    ("perp", "hlPerp", ValueFormat::HlPerp),
    ("count", "uInt", ValueFormat::UInt),
    ("amount", "uDecimal", ValueFormat::UDecimal),
  ];
  let keywords: Vec<Value> = expected
    .iter()
    .map(|(key, spelling, _)| json!([key, spelling]))
    .collect();
  let raw = template(json!("question"), json!(keywords));
  let parsed: OutcomeTemplate = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(parsed.keywords_ref().len(), expected.len());
  for (keyword, (key, spelling, format)) in parsed.keywords_ref().iter().zip(&expected) {
    assert_eq!(keyword.key_ref(), *key);
    assert_eq!(keyword.format(), format);
    assert_eq!(keyword.format().as_str(), *spelling);
    assert_eq!(keyword.format().to_string(), *spelling);
  }
  assert_eq!(serde_json::to_value(parsed).unwrap(), raw);
}

#[test]
fn malformed_roles_sides_and_keyword_pairs_are_rejected() {
  for role in [
    json!({"questionOutcome": {}}),
    json!({"standaloneOutcome": {"sideNames": ["Yes"]}}),
    json!({"standaloneOutcome": {"sideNames": ["Yes", "No", "Maybe"]}}),
  ] {
    assert!(serde_json::from_value::<OutcomeTemplate>(template(role, json!([]))).is_err());
  }
  let unknown_role =
    serde_json::from_value::<OutcomeTemplate>(template(json!("unknown"), json!([])));
  #[cfg(feature = "strict-serde")]
  assert!(unknown_role.is_err());
  #[cfg(not(feature = "strict-serde"))]
  {
    let parsed = unknown_role.unwrap();
    assert!(parsed.role().is_other());
    assert_eq!(parsed.role().unwrap_other_ref().name(), "unknown");
  }

  for keywords in [json!([["key"]]), json!([["key", "date", "extra"]])] {
    assert!(
      serde_json::from_value::<OutcomeTemplate>(template(json!("question"), keywords)).is_err()
    );
  }
  let unknown_kw = serde_json::from_value::<OutcomeTemplate>(template(
    json!("question"),
    json!([["key", "unknown"]]),
  ));
  #[cfg(feature = "strict-serde")]
  assert!(unknown_kw.is_err());
  #[cfg(not(feature = "strict-serde"))]
  {
    let parsed = unknown_kw.unwrap();
    assert!(parsed.keywords_ref()[0].format().is_other());
    assert_eq!(parsed.keywords_ref()[0].format().as_str(), "unknown");
  }

  let empty: Vec<OutcomeTemplate> = serde_json::from_str("[]").unwrap();
  assert!(empty.is_empty());
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[test]
fn response_data_for_template_vectors_preserves_array_shape() {
  use hypercurl::http::ResponseData;

  let raw = json!([
    template(json!("question"), json!([])),
    template(
      json!({"questionOutcome": {"parent": "parentQuestion"}}),
      json!([["expiry", "date"]])
    )
  ]);
  let templates: ResponseData<Vec<OutcomeTemplate>> = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(serde_json::to_value(templates).unwrap(), raw);
  let empty: ResponseData<Vec<OutcomeTemplate>> = serde_json::from_str("[]").unwrap();
  assert!(empty.as_inner().is_empty());
  assert_eq!(serde_json::to_value(empty).unwrap(), json!([]));

  let unknown_fmt = json!([
    template(json!("question"), json!([])),
    template(json!("question"), json!([["key", "unknown"]]))
  ]);
  let res = serde_json::from_value::<ResponseData<Vec<OutcomeTemplate>>>(unknown_fmt);
  #[cfg(feature = "strict-serde")]
  assert!(res.is_err());
  #[cfg(not(feature = "strict-serde"))]
  {
    let templates = res.unwrap();
    assert_eq!(templates.as_inner().len(), 2);
    assert!(
      templates.as_inner()[1].keywords_ref()[0]
        .format()
        .is_other()
    );
  }

  let malformed = json!([
    template(json!("question"), json!([])),
    template(json!("question"), json!([["key"]]))
  ]);
  assert!(serde_json::from_value::<ResponseData<Vec<OutcomeTemplate>>>(malformed).is_err());
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[test]
fn response_data_nested_vectors_preserve_dex_leading_null() {
  use hypercurl::{http::ResponseData, info::perps::Dex};

  let raw = json!([[null], [null]]);
  let nested: ResponseData<Vec<Vec<Dex>>> = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(nested.as_inner().len(), 2);
  assert!(nested.as_inner().iter().all(Vec::is_empty));
  assert_eq!(serde_json::to_value(nested).unwrap(), raw);
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[test]
fn response_data_limits_untrusted_sequence_size_hints() {
  use hypercurl::http::ResponseData;
  use serde::{Deserialize, de::value::SeqDeserializer};

  struct HugeHint;
  impl Iterator for HugeHint {
    type Item = Value;

    fn next(&mut self) -> Option<Self::Item> {
      None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
      (usize::MAX, Some(usize::MAX))
    }
  }

  let deserializer = SeqDeserializer::<_, serde_json::Error>::new(HugeHint);
  let output = ResponseData::<Vec<OutcomeTemplate>>::deserialize(deserializer).unwrap();
  assert!(output.as_inner().is_empty());
}
