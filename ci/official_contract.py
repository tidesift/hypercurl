"""Extract documented Hyperliquid request names from official API Markdown.

The parser is deliberately limited to request tables and the HIP deployment
schemas listed in the checked-in contract index. It never executes SDK code.
"""
import json
from pathlib import Path
import re
import urllib.parse
import urllib.request

ROOT = Path(__file__).resolve().parent.parent
CONTRACT = ROOT / "tests/fixtures/official_contract.json"
HOST = "hyperliquid.gitbook.io"
PREFIX = "/hyperliquid-docs/for-developers/api/"
LINKING_PATH = "/hyperliquid-docs/for-developers/hyperevm/hypercore-less-than-greater-than-hyperevm-transfers"
ALLOWED_PATHS = {PREFIX + name for name in (
    "info-endpoint", "info-endpoint/perpetuals", "info-endpoint/spot", "exchange-endpoint",
    "deploying-hip-1-and-hip-2-assets", "hip-3-deployer-actions-1", "hip-4-deployer-actions",
)} | {LINKING_PATH}
HEADINGS = re.compile(r"(?m)^## (.+)$")
INFO_ROW = re.compile(r"(?m)^\|\s*type(?:<mark|\s*\|)[^\n]*$")
ACTION_ROW = re.compile(r"(?m)(?:^\| action<mark|<td>action<mark)[^\n]*$")
WIRE = re.compile(r'"type"\s*:\s*"([A-Za-z][A-Za-z0-9]*)"')


def load_contract(path=CONTRACT):
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict) or data.get("version") != 1:
        raise ValueError("invalid official contract version")
    sources = data.get("sources")
    if not isinstance(sources, dict) or not sources:
        raise ValueError("official contract sources are missing")
    for name, source in sources.items():
        if not isinstance(name, str) or not isinstance(source, dict):
            raise ValueError("invalid official source")
        url, filename = source.get("url"), source.get("filename")
        parsed = urllib.parse.urlsplit(url if isinstance(url, str) else "")
        if (parsed.scheme != "https" or parsed.hostname != HOST or parsed.username or parsed.password
                or parsed.query or parsed.fragment or parsed.path not in ALLOWED_PATHS
                or not isinstance(filename, str) or Path(filename).name != filename or not filename.endswith('.md')):
            raise ValueError(f"invalid official source: {name}")
    for kind in ("info", "exchange"):
        rows = data.get(kind)
        if not isinstance(rows, list) or not rows:
            raise ValueError(f"official {kind} contract is empty")
        seen = set()
        for row in rows:
            if (not isinstance(row, dict) or not isinstance(row.get("type"), str) or not row["type"]
                    or not isinstance(row.get("networks"), list) or not row["networks"]
                    or any(network not in ("mainnet", "testnet", "local") for network in row["networks"])
                    or not isinstance(row.get("network_evidence"), str) or not row["network_evidence"]
                    or not isinstance(row.get("sources"), list) or not row["sources"]):
                raise ValueError(f"invalid official {kind} entry")
            operation = row.get("operation") if kind == "exchange" else None
            if operation is not None and (not isinstance(operation, str) or not operation):
                raise ValueError(f"invalid official operation for {row['type']}")
            if kind == "exchange" and row["type"] in ("spotDeploy", "perpDeploy", "outcomeDeploy", "activateOutcomeDeployer") and operation is None:
                raise ValueError(f"deploy action needs an explicit operation: {row['type']}")
            key = (row["type"], operation, tuple(row["networks"]))
            if key in seen:
                raise ValueError(f"duplicate official contract entry: {key}")
            seen.add(key)
            for source in row["sources"]:
                if (not isinstance(source, dict) or not isinstance(source.get("url"), str)
                        or not isinstance(source.get("section"), str) or not source["section"]
                        or source["url"].split("#", 1)[0] not in {item["url"] for item in sources.values()}):
                    raise ValueError(f"invalid source reference for {row['type']}")
                if source != section_url(source["url"].split("#", 1)[0], source["section"]):
                    raise ValueError(f"invalid source section link for {row['type']}")
    return data


def section_url(base, heading):
    titles = {
        "Deploying HIP-1 and HIP-2 assets": PREFIX + "deploying-hip-1-and-hip-2-assets",
        "HIP-3 deployer actions": PREFIX + "hip-3-deployer-actions-1",
    }
    if titles.get(heading) == urllib.parse.urlsplit(base).path:
        return {"url": base, "section": heading}
    normalized = heading.lower().replace("'", "").replace("’", "")
    slug = re.sub(r"[^a-z0-9]+", "-", normalized).strip("-")
    return {"url": base + "#" + slug, "section": heading}


def sections(text):
    matches = list(HEADINGS.finditer(text))
    for i, match in enumerate(matches):
        yield match.group(1).strip(), text[match.end():matches[i + 1].start() if i + 1 < len(matches) else len(text)]


def add(mapping, key, source, heading):
    mapping.setdefault(key, []).append(section_url(source, heading))


def info_page(text, source, mapping):
    count = 0
    for heading, section in sections(text):
        if "/info" not in section:
            continue
        row = INFO_ROW.search(section)
        if not row:
            raise ValueError(f"cannot identify info request in {source}: {heading}")
        pieces = row.group().split("|")
        description = pieces[3].strip() if len(pieces) > 3 else ""
        names = re.findall(r'"([A-Za-z][A-Za-z0-9]*)"', description)
        if not names:
            match = re.match(r"([A-Za-z][A-Za-z0-9]*)\b", description)
            names = [match.group(1)] if match else []
        if not names:
            raise ValueError(f"cannot parse info type in {source}: {heading}")
        for name in names:
            add(mapping, (name, None, "mainnet"), source, heading)
        count += 1
    if not count:
        raise ValueError(f"no info requests found in {source}")


def exchange_page(text, source, mapping):
    count = 0
    for heading, section in sections(text):
        if "/exchange" not in section:
            continue
        row = ACTION_ROW.search(section)
        match = WIRE.search(row.group()) if row else None
        if not match:
            raise ValueError(f"cannot identify exchange request in {source}: {heading}")
        name = match.group(1)
        body = row.group()
        if name == "userOutcome":
            branch = re.search(r'"userOutcome"\s*,.*?"([A-Za-z][A-Za-z0-9]*)"\s*:', body)
            if not branch:
                raise ValueError(f"cannot identify outcome operation: {heading}")
            operations = [branch.group(1)]
        elif name == "order":
            operations = [key for key in ("limit", "trigger") if f'"{key}"' in body]
        elif name == "trailingStop":
            operations = [key for key in ("pct", "px") if f'"{key}"' in body]
        else:
            operations = [None]
        if not operations:
            raise ValueError(f"cannot identify exchange variants: {heading}")
        for operation in operations:
            add(mapping, (name, operation, "mainnet"), source, heading)
        for alternate in re.findall(r'`\{"type"\s*:\s*"([A-Za-z][A-Za-z0-9]*)"', section):
            add(mapping, (alternate, None, "mainnet"), source, heading)
        count += 1
    if not count:
        raise ValueError(f"no exchange requests found in {source}")


def deploy_docs(hip1, hip3, hip4, sources, info, exchange):
    for text, name, source_id, label in ((hip1, "spotDeploy", "hip1", "Deploying HIP-1 and HIP-2 assets"),
                                          (hip3, "perpDeploy", "hip3", "HIP-3 deployer actions")):
        operations = re.findall(r'type:\s*"' + name + r'"\s*;\s*([A-Za-z]\w*)\s*:', text)
        if not operations:
            raise ValueError(f"no documented {name} operations")
        for operation in operations:
            if operation != "star":
                add(exchange, (name, operation, "mainnet"), sources[source_id]["url"], label)
    if not re.search(r"HIP-3\\?\* \(testnet-only\)", hip3, re.I):
        raise ValueError("missing HIP-3 star testnet-only scope")
    if '"userStarState"' not in hip3:
        raise ValueError("missing HIP-3 star info request")
    add(info, ("userStarState", None, "testnet"), sources["hip3"]["url"], "User star state")
    block = re.search(r"type Hip3StarProxyOperation\s*=([\s\S]*?)```", hip3)
    if not block or "type Hip3StarOperation" not in hip3:
        raise ValueError("missing HIP-3 star operation schema")
    proxy = re.findall(r"\|\s*\{\s*([A-Za-z]\w*)\s*:", block.group(1))
    if not proxy or not re.search(r"\|\s*\{\s*setOracle\s*:", hip3):
        raise ValueError("missing HIP-3 star operations")
    for operation in [*("star.proxy." + item for item in proxy), "star.setOracle"]:
        add(exchange, ("perpDeploy", operation, "testnet"), sources["hip3"]["url"], "Star actions")
    if not re.search(r"(?im)^Testnet-only\s*$", hip4):
        raise ValueError("missing HIP-4 testnet-only scope")
    activation = re.findall(r'"type"\s*:\s*"activateOutcomeDeployer"\s*,\s*"(activate|deactivate)"', hip4)
    if set(activation) != {"activate", "deactivate"}:
        raise ValueError("missing HIP-4 activation operations")
    for operation in sorted(set(activation)):
        add(exchange, ("activateOutcomeDeployer", operation, "testnet"), sources["hip4"]["url"], "Activation")
    outcomes = re.findall(r"(?m)^\*\*`([A-Za-z]\w*)`\*\*", hip4)
    if not outcomes:
        raise ValueError("missing HIP-4 deployment operations")
    for operation in outcomes:
        add(exchange, ("outcomeDeploy", operation, "testnet"), sources["hip4"]["url"], "Action reference")


def linking_doc(text, source, exchange):
    section = next((body for heading, body in sections(text)
                    if heading.lower() == "linking core and evm spot assets"), None)
    if section is None or not re.search(r'type:\s*["“]requestEvmContract["”]', section):
        raise ValueError("missing documented spot deploy EVM linking request")
    if not re.search(r'type:\s*["“]finalizeEvmContract["”]', section):
        raise ValueError("missing documented EVM link finalization request")
    input_match = re.search(r'(?m)^\s*input\s*:\s*([^\n]+)', section)
    if not input_match:
        raise ValueError("missing EVM finalization input variants")
    input_spec = input_match.group(1)
    first = re.search(r'\{\s*"([A-Za-z]\w*)"\s*:', input_spec)
    variants = ([first.group(1)] if first else []) + re.findall(r'\|\s*"([A-Za-z]\w*)"', input_spec)
    if not variants:
        raise ValueError("cannot parse EVM finalization input variants")
    if "not nested in a spot deploy action" not in section:
        raise ValueError("EVM finalization nesting description changed")
    if "once linking is enabled on mainnet" not in text:
        raise ValueError("EVM linking mainnet availability description changed")
    label = "Linking Core and EVM Spot Assets"
    add(exchange, ("spotDeploy", "requestEvmContract", "mainnet"), source, label)
    for variant in variants:
        add(exchange, ("finalizeEvmContract", variant, "mainnet"), source, label)


def parse_documents(documents, sources):
    required = {"info", "perpetuals", "spot", "exchange", "hip1", "hip3", "hip4", "evm_link"}
    if set(documents) != required or not required <= sources.keys():
        raise ValueError("official documentation pages are missing")
    for name, text in documents.items():
        if not isinstance(text, str) or len(text) < 200 or not re.search(r"(?m)^# ", text):
            raise ValueError(f"official documentation page is empty or unparseable: {name}")
    info, exchange = {}, {}
    for name in ("info", "perpetuals", "spot"):
        info_page(documents[name], sources[name]["url"], info)
    exchange_page(documents["exchange"], sources["exchange"]["url"], exchange)
    deploy_docs(documents["hip1"], documents["hip3"], documents["hip4"], sources, info, exchange)
    linking_doc(documents["evm_link"], sources["evm_link"]["url"], exchange)
    return info, exchange


def read_documents(sources, directory=None):
    class NoRedirect(urllib.request.HTTPRedirectHandler):
        def redirect_request(self, request, fp, code, msg, headers, newurl):
            return None
    opener = urllib.request.build_opener(NoRedirect())
    result = {}
    for name, source in sources.items():
        if directory is not None:
            result[name] = (Path(directory) / source["filename"]).read_text(encoding="utf-8")
        else:
            request = urllib.request.Request(source["url"] + ".md", headers={"User-Agent": "hypercurl-official-doc-audit/1"})
            with opener.open(request, timeout=30) as response:
                raw = response.read(2 * 1024 * 1024 + 1)
            if len(raw) > 2 * 1024 * 1024:
                raise ValueError(f"official document too large: {name}")
            result[name] = raw.decode("utf-8")
    return result


def contract_keys(rows, *, exchange):
    return {(row["type"], row.get("operation") if exchange else None, network)
            for row in rows for network in row["networks"]}


def verify_drift(contract, documents):
    info, exchange = parse_documents(documents, contract["sources"])
    errors = []
    for kind, parsed in (("info", info), ("exchange", exchange)):
        actual = set(parsed)
        expected = contract_keys(contract[kind], exchange=(kind == "exchange"))
        added, removed = actual - expected, expected - actual
        if added or removed:
            errors.append(f"{kind}: newly documented {sorted(added, key=str)}; absent or changed {sorted(removed, key=str)}")
        for row in contract[kind]:
            for network in row["networks"]:
                key = (row["type"], row.get("operation") if kind == "exchange" else None, network)
                expected_sources = {(source["url"], source["section"]) for source in row["sources"]}
                actual_sources = {(source["url"], source["section"]) for source in parsed.get(key, [])}
                if key in actual and expected_sources != actual_sources:
                    errors.append(f"{kind}: source section changed for {key}")
    if errors:
        raise ValueError("official documentation drift: " + "; ".join(errors))
    return len(info), len(exchange)
