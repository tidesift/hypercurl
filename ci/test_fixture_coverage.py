import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import check_fixture_coverage as coverage


class FixtureCoverageTests(unittest.TestCase):
    def test_sdk_source_audit_only_reads_request_literals(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            methods = root / "src/api/info/_methods"
            methods.mkdir(parents=True)
            (methods / "sample.ts").write_text('''export const FooRequest = v.object({type: v.literal("foo")});
export type FooRequest = unknown;
const response = {type: v.literal("notARequest")};
''')
            self.assertEqual(coverage.sdk_types(root, "info"), {"foo"})
            (methods / "bad.ts").write_text('export const noRequest = 1;')
            with self.assertRaises(ValueError):
                coverage.sdk_types(root, "info")
            with self.assertRaises(ValueError):
                coverage.sdk_types(root, "exchange")

    def test_missing_network_action_or_pinned_type_fails(self):
        with tempfile.TemporaryDirectory() as directory:
            inventory = Path(directory) / "inventory.json"
            inventory.write_text(json.dumps({"version": 1, "methods": [{"wire_type": "foo"}]}))
            cases = [{"network": "mainnet", "request": {"type": "foo"}}]
            exchange = [{"kind": "exchange", "mode": "unsigned-offline", "network": "mainnet", "action": "order"}]
            with mock.patch.object(coverage, "INFO_INVENTORY", inventory), \
                 mock.patch.object(coverage, "postman_types", return_value=({("mainnet", "foo")}, {("mainnet", "order")})), \
                 mock.patch.object(coverage.fetch_fixtures, "load_cases", side_effect=[cases, []]), \
                 mock.patch.object(coverage.fetch_fixtures, "load_unverified", return_value=[]), \
                 mock.patch.object(coverage.exchange_fixtures, "generate", return_value=exchange), \
                 contextlib.redirect_stdout(io.StringIO()):
                coverage.check()
            with mock.patch.object(coverage, "INFO_INVENTORY", inventory), \
                 mock.patch.object(coverage, "postman_types", return_value=({("testnet", "foo")}, {("mainnet", "cancel")})), \
                 mock.patch.object(coverage.fetch_fixtures, "load_cases", side_effect=[cases, []]), \
                 mock.patch.object(coverage.fetch_fixtures, "load_unverified", return_value=[]), \
                 mock.patch.object(coverage.exchange_fixtures, "generate", return_value=exchange):
                with self.assertRaises(ValueError) as caught:
                    coverage.check()
            self.assertIn("testnet", str(caught.exception))
            self.assertIn("cancel", str(caught.exception))


if __name__ == "__main__":
    unittest.main()
