#!/usr/bin/env python3
"""Download and verify the immutable Polaria game-data release pinned by the app."""

import argparse
import hashlib
import json
import os
import shutil
import sqlite3
import subprocess
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
LOCK_PATH = ROOT / "polaria-data.lock.json"
INSTALL_DIR = ROOT / "rust-engine" / "data" / "release"


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def verify(database: Path, manifest_path: Path, lock: dict) -> None:
    if sha256(database) != lock["sha256"]:
        raise ValueError(f"database SHA-256 does not match {LOCK_PATH.name}")
    if sha256(manifest_path) != lock["manifestSha256"]:
        raise ValueError(f"manifest SHA-256 does not match {LOCK_PATH.name}")

    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    if manifest.get("database", {}).get("sha256") != lock["sha256"]:
        raise ValueError("manifest database hash does not match the pinned database hash")
    if manifest.get("engineSchemaVersion") != lock["engineSchemaVersion"]:
        raise ValueError("manifest schema version does not match the app's pinned schema")
    if str(manifest.get("indexerVersion")) != str(lock["indexerVersion"]):
        raise ValueError("manifest indexer version does not match the app's pinned version")

    connection = sqlite3.connect(f"file:{database.resolve()}?mode=ro", uri=True)
    try:
        schema_version = connection.execute("PRAGMA user_version").fetchone()[0]
        if schema_version != lock["engineSchemaVersion"]:
            raise ValueError(
                f"database schema version {schema_version} does not match the pinned version"
            )
        if not connection.execute("SELECT 1 FROM search_documents LIMIT 1").fetchone():
            raise ValueError("database is missing its search document records")
    finally:
        connection.close()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--force", action="store_true", help="download the pinned release again")
    args = parser.parse_args()
    lock = json.loads(LOCK_PATH.read_text(encoding="utf-8"))
    database = INSTALL_DIR / lock["artifact"]
    manifest = INSTALL_DIR / lock["manifest"]

    if not args.force and database.is_file() and manifest.is_file():
        try:
            verify(database, manifest, lock)
            print(f"Verified pinned Polaria-data {lock['release']} at {database}")
            return
        except (OSError, ValueError, json.JSONDecodeError, sqlite3.Error):
            pass

    INSTALL_DIR.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="polaria-data-") as temp_dir:
        temp = Path(temp_dir)
        subprocess.run(
            [
                "gh",
                "release",
                "download",
                lock["release"],
                "--repo",
                lock["repository"],
                "--pattern",
                lock["artifact"],
                "--pattern",
                lock["manifest"],
                "--dir",
                str(temp),
            ],
            check=True,
        )
        downloaded_database = temp / lock["artifact"]
        downloaded_manifest = temp / lock["manifest"]
        verify(downloaded_database, downloaded_manifest, lock)

        staged_database = INSTALL_DIR / f".{lock['artifact']}.tmp"
        staged_manifest = INSTALL_DIR / f".{lock['manifest']}.tmp"
        shutil.copyfile(downloaded_database, staged_database)
        shutil.copyfile(downloaded_manifest, staged_manifest)
        os.replace(staged_database, database)
        os.replace(staged_manifest, manifest)

    print(f"Installed and verified Polaria-data {lock['release']} at {database}")


if __name__ == "__main__":
    main()
