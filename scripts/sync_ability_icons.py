#!/usr/bin/env python3
"""Fetch Warframe ability icons used by Polaria from the Warframe Wiki."""

from __future__ import annotations

import concurrent.futures
import hashlib
import json
import re
import urllib.parse
import urllib.request
from collections import defaultdict
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
WARFRAME_EXPORT = ROOT / "rust-engine/data/public-export/ExportWarframes_en.json"
OUTPUT = ROOT / "desktop/static/ability-icons"
MODULE_URL = "https://wiki.warframe.com/w/Module:Ability/data?action=raw"
IMAGE_ROOT = "https://wiki.warframe.com/images/"


def get(url: str) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": "Polaria ability icon sync/1.0"})
    with urllib.request.urlopen(request, timeout=30) as response:
        return response.read()


def read_wiki_abilities(source: str) -> tuple[dict[str, dict[str, str]], dict[str, set[str]]]:
    by_internal_name: dict[str, dict[str, str]] = {}
    icons_by_name: dict[str, set[str]] = defaultdict(set)
    # Ability records in the Lua module are flat tables. Stop at each record's
    # closing brace so a missing field cannot accidentally bleed into the next.
    record_pattern = re.compile(r'\["(?P<key>[^"]+)"\]\s*=\s*\{(?P<body>.*?)(?=\n\s*\},)', re.S)
    fields = re.compile(r'\b(Name|Icon|InternalName)\s*=\s*"([^"]*)"')
    for record in record_pattern.finditer(source):
        values = dict(fields.findall(record.group("body")))
        if not all(values.get(field) for field in ("Name", "Icon", "InternalName")):
            continue
        by_internal_name[values["InternalName"]] = values
        icons_by_name[values["Name"].casefold()].add(values["Icon"])
    return by_internal_name, icons_by_name


def main() -> None:
    export = json.loads(WARFRAME_EXPORT.read_text())
    module = get(MODULE_URL).decode("utf-8")
    abilities: dict[str, str] = {}
    for frame in export["ExportWarframes"]:
        if frame.get("productCategory") != "Suits":
            continue
        for ability in frame.get("abilities", []):
            abilities[ability["abilityUniqueName"]] = ability["abilityName"]

    wiki_by_id, icons_by_name = read_wiki_abilities(module)
    mapping: dict[str, str] = {}
    sources: dict[str, str] = {}
    missing: list[str] = []
    for internal_name, ability_name in abilities.items():
        wiki_ability = wiki_by_id.get(internal_name)
        if wiki_ability is None:
            name_icons = icons_by_name.get(ability_name.casefold(), set())
            if len(name_icons) == 1:
                icon = next(iter(name_icons))
            else:
                missing.append(f"{ability_name} ({internal_name})")
                continue
        else:
            icon = wiki_ability["Icon"]
        mapping[internal_name] = icon
        sources[icon] = wiki_ability["Name"] if wiki_ability else ability_name

    if missing:
        raise SystemExit("No unambiguous Wiki icon for: " + ", ".join(missing))

    OUTPUT.mkdir(parents=True, exist_ok=True)
    local_names: dict[str, str] = {}
    for wiki_filename in sorted(set(mapping.values())):
        digest = hashlib.sha256(wiki_filename.encode()).hexdigest()[:10]
        stem = re.sub(r"[^A-Za-z0-9]+", "-", Path(wiki_filename).stem).strip("-") or "ability"
        local_filename = f"{stem}-{digest}.png"
        local_names[wiki_filename] = local_filename

    def download(wiki_filename: str) -> tuple[str, bytes]:
        url = IMAGE_ROOT + urllib.parse.quote(wiki_filename, safe="")
        payload = get(url)
        if not payload.startswith(b"\x89PNG\r\n\x1a\n"):
            raise ValueError(f"Wiki icon was not a PNG: {wiki_filename}")
        return wiki_filename, payload

    with concurrent.futures.ThreadPoolExecutor(max_workers=12) as pool:
        for wiki_filename, payload in pool.map(download, sorted(local_names)):
            (OUTPUT / local_names[wiki_filename]).write_bytes(payload)

    by_name: dict[str, str] = {}
    name_icons: dict[str, set[str]] = defaultdict(set)
    for frame in export["ExportWarframes"]:
        if frame.get("productCategory") != "Suits":
            continue
        for ability in frame.get("abilities", []):
            icon = mapping[ability["abilityUniqueName"]]
            name_icons[ability["abilityName"].casefold()].add(icon)
    for name, icons in name_icons.items():
        if len(icons) == 1:
            by_name[name] = local_names[next(iter(icons))]

    manifest = {
        "source": "https://wiki.warframe.com/w/Module:Ability/data",
        "retrieved": __import__("datetime").date.today().isoformat(),
        "catalogSource": "rust-engine/data/public-export/ExportWarframes_en.json",
        "entries": [
            {
                "ability": sources[wiki_filename],
                "wikiFile": wiki_filename,
                "file": local_names[wiki_filename],
                "wikiPage": "https://wiki.warframe.com/wiki/File:" + urllib.parse.quote(wiki_filename, safe=""),
            }
            for wiki_filename in sorted(local_names)
        ],
    }
    (OUTPUT / "manifest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")
    runtime_map = {
        "byUniqueName": {key: local_names[value] for key, value in sorted(mapping.items())},
        "byAbilityName": dict(sorted(by_name.items())),
    }
    (ROOT / "desktop/src/lib/ability-icons.json").write_text(json.dumps(runtime_map, indent=2, ensure_ascii=False) + "\n")
    print(f"Fetched {len(local_names)} wiki icon assets for {len(mapping)} unique ability records.")


if __name__ == "__main__":
    main()
