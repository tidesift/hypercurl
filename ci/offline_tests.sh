#!/usr/bin/env bash
# Populate OFFLINE_TEST_ARGS with the library and every integration target except the live API tests.
offline_test_args() {
  local targets target
  targets=$(cargo metadata --no-deps --format-version 1 | jq -er '
    [.packages[] | select(.name == "hypercurl") | .targets[]
      | select(.kind | index("test")) | .name
      | select(. != "info" and . != "additional" and . != "exchange_testnet_live")]
    | if length > 0 then .[] else error("no offline integration tests") end
  ') || return 1

  OFFLINE_TEST_ARGS=(--lib)
  while IFS= read -r target; do
    target=${target%$'\r'}
    OFFLINE_TEST_ARGS+=(--test "$target")
  done <<< "$targets"
}
