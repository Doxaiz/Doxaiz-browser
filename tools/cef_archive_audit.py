#!/usr/bin/env python3
"""Audit the pinned official CEF binary archives without running them.

The audit is deliberately evidence collection, not a codec or licence verdict.
It verifies the pins, inventories each tar archive, keeps its CREDITS.html,
and scans native ELF/Mach-O/PE files for codec-related strings.  A string can
be present without the corresponding codec being usable, and its absence does
not prove that a platform codec or an external component is absent.

Usage:
    python3 tools/cef_archive_audit.py --out "$RUNNER_TEMP/cef-official-audit"

For a local/pre-downloaded audit, --archive PLATFORM=PATH can be repeated with
one of the five keys in PLATFORM_ARCHES below.  The pinned SHA-256 is still
checked.  The output directory contains report.json, REPORT.md, inventories,
CREDITS.html copies, and capped native-string match details.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path
from typing import Any


PLATFORM_ARCHES = {
    "macos-aarch64": "macosarm64",
    "macos-x86_64": "macosx64",
    "linux-x86_64": "linux64",
    "linux-aarch64": "linuxarm64",
    "windows-x86_64": "windows64",
}
MAX_CREDITS_BYTES = 64 * 1024 * 1024
MAX_VERSION_BYTES = 1024 * 1024
MAX_SAMPLES = 12
COPY_BUFFER = 1024 * 1024

# These expressions look for evidence in strings, not for a codec capability.
# Keep the H.264 encoder expression separate: a decoder-related string is not
# evidence that an encoder was compiled in.  The tokens deliberately do not
# require a trailing word boundary: H264Encoder, AACDecoder and HEVCDecoder
# are common spellings in native symbol/string tables.
H264_STRING = r"(?:\bh[._ -]?264|\bavc1|\bavc(?=[._ -]?(?:decoder|encoder)\b)|\bavc\b)"
AAC_STRING = r"(?:\baac|\bmp4a|mpeg[._ -]?4[._ -]?aac)"
HEVC_STRING = r"(?:\bhevc|\bh[._ -]?265|\bh265)"
CODEC_PATTERNS = {
    "H.264": re.compile(H264_STRING, re.IGNORECASE),
    "AAC": re.compile(AAC_STRING, re.IGNORECASE),
    "HEVC": re.compile(HEVC_STRING, re.IGNORECASE),
    "H.264 encoder": re.compile(
        H264_STRING + r".{0,160}encod|encod.{0,160}(?:" + H264_STRING + r")",
        re.IGNORECASE,
    ),
}
RELATED_PATTERNS = {
    "FFmpeg": re.compile(r"\bffmpeg\b|\blibav(?:codec|format|util)\b", re.IGNORECASE),
    "Widevine": re.compile(r"\bwidevine\b", re.IGNORECASE),
    "platform media frameworks": re.compile(
        r"\bvideotoolbox\b|\bmediacodec\b|\bmediafoundation\b", re.IGNORECASE
    ),
}
CREDITS_PATTERNS = {
    **RELATED_PATTERNS,
    "H.264": CODEC_PATTERNS["H.264"],
    "AAC": CODEC_PATTERNS["AAC"],
    "HEVC": CODEC_PATTERNS["HEVC"],
    "LGPL/GPL": re.compile(r"\b(?:l?gpl|agpl)\b", re.IGNORECASE),
    "MPL": re.compile(r"\bmpl\b", re.IGNORECASE),
    "proprietary": re.compile(r"\bproprietary\b", re.IGNORECASE),
}

# ELF, PE/MZ, Mach-O and universal-binary magics.  Other file types are not
# scanned, which avoids turning resource strings into binary evidence.
NATIVE_MAGICS = {
    b"\x7fELF",  # ELF
    b"MZ",  # PE/COFF
    b"\xfe\xed\xfa\xce",
    b"\xce\xfa\xed\xfe",
    b"\xfe\xed\xfa\xcf",
    b"\xcf\xfa\xed\xfe",
    b"\xca\xfe\xba\xbe",
    b"\xca\xfe\xba\xbf",
}


class AuditError(Exception):
    """An archive or audit input could not be checked."""


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for block in iter(lambda: source.read(COPY_BUFFER), b""):
            digest.update(block)
    return digest.hexdigest()


def clean_text(value: str, limit: int = 300) -> str:
    """Make an archive string safe to put in JSON/Markdown and bounded."""
    value = "".join(char if char >= " " and char != "\x7f" else " " for char in value)
    return " ".join(value.split())[:limit]


def new_matches(patterns: dict[str, re.Pattern[str]]) -> dict[str, dict[str, Any]]:
    return {name: {"count": 0, "samples": []} for name in patterns}


def add_match(
    matches: dict[str, dict[str, Any]],
    name: str,
    text: str,
    location: str,
    line: int | None = None,
) -> None:
    entry = matches[name]
    entry["count"] += 1
    if len(entry["samples"]) >= MAX_SAMPLES:
        return
    sample: dict[str, Any] = {"location": location, "text": clean_text(text)}
    if line is not None:
        sample["line"] = line
    entry["samples"].append(sample)


def scan_text(text: str, patterns: dict[str, re.Pattern[str]]) -> dict[str, dict[str, Any]]:
    matches = new_matches(patterns)
    for number, line in enumerate(text.splitlines(), 1):
        for name, pattern in patterns.items():
            if pattern.search(line):
                add_match(matches, name, line, "CREDITS.html", number)
    return matches


def scan_strings(path: Path, patterns: dict[str, re.Pattern[str]]) -> dict[str, dict[str, Any]]:
    """Run strings once and count all requested expressions in one pass."""
    matches = new_matches(patterns)
    process = subprocess.Popen(
        ["strings", "-a", "-n", "4", str(path)],
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    )
    assert process.stdout is not None
    try:
        for raw_line in process.stdout:
            line = raw_line.decode("utf-8", errors="replace").rstrip("\r\n")
            for name, pattern in patterns.items():
                if pattern.search(line):
                    add_match(matches, name, line, path.name)
    finally:
        process.stdout.close()
        status = process.wait()
    if status != 0:
        raise AuditError(f"strings exited with status {status} for {path.name}")
    return matches


def merge_matches(
    destination: dict[str, dict[str, Any]],
    source: dict[str, dict[str, Any]],
    file_name: str,
) -> None:
    for name, values in source.items():
        destination[name]["count"] += values["count"]
        for sample in values["samples"]:
            if len(destination[name]["samples"]) >= MAX_SAMPLES:
                continue
            merged = dict(sample)
            merged["location"] = f"{file_name}: {sample.get('location', '')}".rstrip(": ")
            destination[name]["samples"].append(merged)


def parse_pin(pin: Path) -> dict[str, Any]:
    """Read, rather than duplicate, the official pin's version and hashes."""
    text = pin.read_text(encoding="utf-8")

    def one(pattern: str, description: str) -> re.Match[str]:
        matches = list(re.finditer(pattern, text, re.MULTILINE))
        if len(matches) != 1:
            raise AuditError(f"{pin}: expected one {description}, found {len(matches)}")
        return matches[0]

    version = one(r"^CEF_VERSION='([^']+)'$", "CEF_VERSION").group(1)
    base_url = one(r"^BASE_URL='([^']+)'$", "BASE_URL").group(1)
    if not base_url.startswith("https://"):
        raise AuditError(f"{pin}: BASE_URL must use HTTPS")
    one(r'^NAME="cef_binary_\$\{CEF_VERSION\}"$', "NAME")

    section_match = re.search(
        r'(?ms)^case "\$\(host_os\)-\$\(host_arch\)" in\n(.*?)^esac\s*$', text
    )
    if section_match is None:
        raise AuditError(f"{pin}: cannot find the host platform case")
    section = section_match.group(1)
    archive_lines = re.findall(r"^\s+ARCHIVE=.*$", section, re.MULTILINE)
    if len(archive_lines) != len(PLATFORM_ARCHES):
        raise AuditError(
            f"{pin}: expected {len(PLATFORM_ARCHES)} archive pins, found {len(archive_lines)}"
        )

    archives = []
    for key, archive_platform in PLATFORM_ARCHES.items():
        block = re.search(
            "(?ms)^  " + re.escape(key) + r"\)\n(.*?)^    ;;\s*$", section
        )
        if block is None:
            raise AuditError(f"{pin}: missing platform block {key}")
        body = block.group(1)
        archive_match = re.search(
            r'ARCHIVE="\$\{NAME\}_([a-z0-9]+)_minimal\.tar\.bz2"', body
        )
        sha_match = re.search(r"^    SHA256=([0-9a-f]{64})$", body, re.MULTILINE)
        if archive_match is None or sha_match is None:
            raise AuditError(f"{pin}: incomplete archive/SHA-256 pin for {key}")
        if archive_match.group(1) != archive_platform:
            raise AuditError(f"{pin}: unexpected archive platform for {key}")
        archives.append(
            {
                "key": key,
                "archive": f"cef_binary_{version}_{archive_platform}_minimal.tar.bz2",
                "sha256": sha_match.group(1),
            }
        )

    lock_path = pin.parent.parent / "Cargo.lock"
    lock = lock_path.read_text(encoding="utf-8")
    lock_match = re.search(
        r'(?ms)^name = "cef-dll-sys"\r?\nversion = "([^"]+)"', lock
    )
    if lock_match is None or "+" not in lock_match.group(1):
        raise AuditError(f"{lock_path}: cannot read cef-dll-sys version")
    wanted = lock_match.group(1).split("+", 1)[1]
    if not version.startswith(wanted + "+"):
        raise AuditError(
            f"{pin}: official CEF {version} does not match cef-dll-sys wanting {wanted}"
        )
    return {"version": version, "base_url": base_url, "archives": archives}


def normalize_member_name(name: str) -> str:
    """Return a safe relative tar path; never extract through '..'."""
    if not name or name.startswith("/") or re.match(r"^[A-Za-z]:", name):
        raise AuditError(f"unsafe archive path: {name!r}")
    parts = []
    for part in name.split("/"):
        if part in ("", "."):
            continue
        if part == "..":
            raise AuditError(f"unsafe archive path: {name!r}")
        parts.append(part)
    return "/".join(parts)


def member_type(member: tarfile.TarInfo) -> str:
    if member.isreg():
        return "file"
    if member.isdir():
        return "directory"
    if member.issym():
        return "symlink"
    if member.islnk():
        return "hardlink"
    return "other"


def extract_regular_files(archive: Path, destination: Path) -> tuple[list[dict[str, Any]], list[str]]:
    """Stream a tar archive, extracting regular files but never links.

    CEF archives can contain links.  They remain in the inventory, but are not
    followed during this audit; this avoids link-based path traversal and makes
    the scanned file set explicit.  The normal CEF runtime files are regular
    files.  The stream mode also avoids repeated bz2 seeks for large archives.
    """
    destination.mkdir(parents=True, exist_ok=False)
    inventory: list[dict[str, Any]] = []
    errors: list[str] = []
    seen_files: set[str] = set()
    with tarfile.open(archive, mode="r|bz2") as tar:
        for member in tar:
            try:
                name = normalize_member_name(member.name)
            except AuditError as error:
                errors.append(str(error))
                continue
            if not name:
                continue
            kind = member_type(member)
            record: dict[str, Any] = {
                "path": name,
                "type": kind,
                "size": member.size,
            }
            if kind in ("symlink", "hardlink"):
                record["linkname"] = member.linkname
            inventory.append(record)
            target = destination.joinpath(*name.split("/"))
            if kind == "directory":
                target.mkdir(parents=True, exist_ok=True)
                continue
            if kind != "file":
                continue
            if name in seen_files:
                errors.append(f"duplicate regular file in archive: {name}")
                continue
            seen_files.add(name)
            target.parent.mkdir(parents=True, exist_ok=True)
            source = tar.extractfile(member)
            if source is None:
                errors.append(f"cannot read archive member: {name}")
                continue
            with source, target.open("wb") as output:
                shutil.copyfileobj(source, output, COPY_BUFFER)
    return inventory, errors


def is_native_magic(header: bytes) -> bool:
    return header in NATIVE_MAGICS or header.startswith(b"\x7fELF") or header.startswith(b"MZ")


def required_layout(platform: str) -> list[tuple[str, str]]:
    common = [
        ("CREDITS.html", "file"),
        ("CMakeLists.txt", "file"),
        ("include/cef_version.h", "file"),
        ("cmake", "directory"),
        ("libcef_dll", "directory"),
        ("Release", "directory"),
    ]
    if platform.startswith("macos-"):
        framework = "Release/Chromium Embedded Framework.framework"
        return common + [
            (framework, "directory"),
            (f"{framework}/Resources", "directory"),
            (f"{framework}/Chromium Embedded Framework", "file"),
        ]
    if platform.startswith("linux-"):
        return common + [("Release/libcef.so", "file"), ("Resources/locales", "directory")]
    return common + [("Release/libcef.dll", "file"), ("Resources/locales", "directory")]


def read_bounded(path: Path, maximum: int) -> bytes:
    size = path.stat().st_size
    if size > maximum:
        raise AuditError(f"{path.name} is larger than the {maximum}-byte audit limit")
    return path.read_bytes()


def analyse_extracted(
    extract_root: Path,
    archive_name: str,
    platform: str,
    cef_version: str,
    out: Path,
    inventory: list[dict[str, Any]],
    entry: dict[str, Any],
) -> None:
    errors: list[str] = entry.setdefault("errors", [])
    expected_root = archive_name[: -len(".tar.bz2")]
    version_paths = [
        record["path"]
        for record in inventory
        if record["type"] == "file" and record["path"].endswith("include/cef_version.h")
    ]
    if len(version_paths) == 1:
        root = version_paths[0][: -len("include/cef_version.h")].rstrip("/")
    else:
        root = expected_root
        errors.append(
            f"expected one include/cef_version.h, found {len(version_paths)}; using {expected_root}"
        )
    if root != expected_root:
        errors.append(f"archive root is {root or '.'!r}, expected {expected_root!r}")
    base = extract_root.joinpath(*root.split("/")) if root else extract_root

    required = []
    missing = []
    for relative, kind in required_layout(platform):
        path = base.joinpath(*relative.split("/"))
        present = path.is_file() if kind == "file" else path.is_dir()
        required.append({"path": relative, "kind": kind, "present": present})
        if not present:
            missing.append(f"{kind}:{relative}")
    if missing:
        errors.append("missing required archive paths: " + ", ".join(missing))

    version_path = base / "include" / "cef_version.h"
    version_match = None
    if version_path.is_file():
        version_text = read_bounded(version_path, MAX_VERSION_BYTES).decode("utf-8", "replace")
        version_match = f'#define CEF_VERSION "{cef_version}"' in version_text
        if not version_match:
            errors.append(f"include/cef_version.h does not identify CEF {cef_version}")
    entry["layout"] = {
        "root": root or ".",
        "expected_root": expected_root,
        "required": required,
        "missing": missing,
        "version_match": version_match,
    }

    patch_markers = [
        record["path"]
        for record in inventory
        if record["path"].rsplit("/", 1)[-1] == "magnetite-patches.txt"
    ]
    entry["layout"]["magnetite_patch_markers"] = patch_markers
    if patch_markers:
        errors.append("official archive contains Magnetite patch marker(s)")

    credits_path = base / "CREDITS.html"
    if credits_path.is_file():
        try:
            credits = read_bounded(credits_path, MAX_CREDITS_BYTES)
            if not credits:
                errors.append("CREDITS.html is empty")
            else:
                credits_name = f"{platform}-CREDITS.html"
                credits_destination = out / "credits" / credits_name
                credits_destination.write_bytes(credits)
                credits_info: dict[str, Any] = {
                    "path": f"credits/{credits_name}",
                    "bytes": len(credits),
                    "sha256": hashlib.sha256(credits).hexdigest(),
                    "mentions": scan_text(credits.decode("utf-8", "replace"), CREDITS_PATTERNS),
                }
                entry["credits"] = credits_info
        except AuditError as error:
            errors.append(str(error))
    else:
        errors.append("CREDITS.html is missing")

    # Scan every extracted native file, not just a platform's expected library
    # name.  This catches helper libraries and universal binaries too.
    aggregate = new_matches(CODEC_PATTERNS)
    related = new_matches(RELATED_PATTERNS)
    all_patterns = {**CODEC_PATTERNS, **RELATED_PATTERNS}
    native_files: list[str] = []
    details: list[dict[str, Any]] = []
    for directory, directories, files in os.walk(base, followlinks=False):
        directories[:] = [
            name for name in directories if not (Path(directory) / name).is_symlink()
        ]
        for filename in files:
            path = Path(directory) / filename
            if path.is_symlink() or not path.is_file():
                continue
            with path.open("rb") as source:
                magic = source.read(4)
            if not is_native_magic(magic):
                continue
            relative = path.relative_to(base).as_posix()
            native_files.append(relative)
            try:
                matches = scan_strings(path, all_patterns)
            except (AuditError, OSError) as error:
                errors.append(f"native string scan failed for {relative}: {error}")
                continue
            details.append({"path": relative, "bytes": path.stat().st_size, "matches": matches})
            for name in CODEC_PATTERNS:
                merge_matches(aggregate, {name: matches[name]}, relative)
            for name in RELATED_PATTERNS:
                merge_matches(related, {name: matches[name]}, relative)
    if not native_files:
        errors.append("no native ELF/Mach-O/PE files were found to scan")
    entry["native_binaries"] = sorted(native_files)
    entry["codec_strings"] = aggregate
    entry["related_strings"] = related
    details_name = f"{platform}-strings.json"
    (out / "codec-matches" / details_name).write_text(
        json.dumps({"native_files": sorted(native_files), "files": details}, indent=2) + "\n",
        encoding="utf-8",
    )
    entry["string_details"] = f"codec-matches/{details_name}"


def download_archive(
    pin: dict[str, Any], archive_pin: dict[str, str], destination: Path
) -> str:
    archive = archive_pin["archive"]
    url = pin["base_url"] + "/" + archive.replace("+", "%2B")
    destination.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [
            "curl",
            "-fsSL",
            "--retry",
            "5",
            "--retry-delay",
            "2",
            "--connect-timeout",
            "30",
            "-o",
            str(destination),
            url,
        ],
        check=True,
    )
    return url


def audit_archive(
    pin: dict[str, Any],
    archive_pin: dict[str, str],
    overrides: dict[str, Path],
    work: Path,
    out: Path,
) -> dict[str, Any]:
    key = archive_pin["key"]
    archive_name = archive_pin["archive"]
    entry: dict[str, Any] = {
        "platform": key,
        "archive": archive_name,
        "expected_sha256": archive_pin["sha256"],
        "errors": [],
    }
    archive_path = overrides.get(key, work / "downloads" / archive_name)
    extract_root = work / "extracted" / key
    inventory: list[dict[str, Any]] = []
    try:
        if key in overrides:
            entry["source"] = "pre-downloaded archive (pin hash still verified)"
        else:
            entry["url"] = download_archive(pin, archive_pin, archive_path)
        if not archive_path.is_file():
            raise AuditError(f"archive does not exist: {archive_path}")
        actual = sha256_file(archive_path)
        entry["actual_sha256"] = actual
        entry["bytes"] = archive_path.stat().st_size
        entry["sha256_verified"] = actual == archive_pin["sha256"]
        if not entry["sha256_verified"]:
            raise AuditError(
                f"SHA-256 mismatch: expected {archive_pin['sha256']}, got {actual}"
            )
        inventory, extraction_errors = extract_regular_files(archive_path, extract_root)
        entry["errors"].extend(extraction_errors)
        inventory_name = f"{key}.json"
        (out / "inventory" / inventory_name).write_text(
            json.dumps({"archive": archive_name, "members": inventory}, indent=2) + "\n",
            encoding="utf-8",
        )
        entry["inventory"] = f"inventory/{inventory_name}"
        entry["member_count"] = len(inventory)
        analyse_extracted(
            extract_root,
            archive_name,
            key,
            pin["version"],
            out,
            inventory,
            entry,
        )
    except Exception as error:  # Keep a partial report and try the other platforms.
        entry["errors"].append(f"{type(error).__name__}: {error}")
    finally:
        # Keep only small reports and credits in the artifact, never the large
        # binary archives or their extracted runtimes.
        shutil.rmtree(extract_root, ignore_errors=True)
        if key not in overrides:
            try:
                archive_path.unlink()
            except FileNotFoundError:
                pass
    entry["status"] = "failed" if entry["errors"] else "completed"
    return entry


def render_markdown(report: dict[str, Any]) -> str:
    lines = [
        "# Official CEF archive audit",
        "",
        f"Status: **{report['status']}**",
        "",
        "> This is archive evidence, not a codec capability verdict, legal/patent "
        "clearance, corresponding-source review, or manual platform test result.",
        "",
    ]
    pin = report.get("pin")
    if pin:
        lines += [
            "## Pin",
            "",
            f"- CEF: `{pin.get('version', 'unknown')}`",
            f"- Base URL: `{pin.get('base_url', 'unknown')}`",
            "",
        ]
    lines += [
        "## Archives",
        "",
    ]
    if not report["archives"]:
        lines.append("No archive results were produced.")
    for entry in report["archives"]:
        lines += [f"### {entry['platform']}", ""]
        lines.append(f"- Archive: `{entry.get('archive', 'unknown')}`")
        lines.append(f"- Expected SHA-256: `{entry.get('expected_sha256', 'unknown')}`")
        if entry.get("actual_sha256"):
            lines.append(
                f"- SHA-256: `{entry['actual_sha256']}` "
                f"(verified: {str(entry.get('sha256_verified', False)).lower()})"
            )
        if entry.get("bytes") is not None:
            lines.append(f"- Downloaded bytes: {entry['bytes']}")
        if entry.get("member_count") is not None:
            lines.append(f"- Tar members inventoried: {entry['member_count']}")
        layout = entry.get("layout")
        if layout:
            lines.append(f"- Archive root: `{layout.get('root', 'unknown')}`")
            lines.append(f"- Missing required paths: {layout.get('missing') or 'none'}")
            lines.append(f"- CEF version header matches: {layout.get('version_match')}")
        credits = entry.get("credits")
        if credits:
            lines.append(
                f"- CREDITS.html: `{credits['path']}` "
                f"({credits['bytes']} bytes, SHA-256 `{credits['sha256']}`)"
            )
        lines.append(f"- Native files scanned: {len(entry.get('native_binaries', []))}")
        for title, group in (
            ("Codec-related strings (not a capability verdict)", "codec_strings"),
            ("Related strings (FFmpeg/Widevine/platform frameworks)", "related_strings"),
        ):
            values = entry.get(group)
            if not values:
                continue
            lines.append(f"- {title}:")
            for name, match in values.items():
                lines.append(f"  - {name}: {match['count']} matching string(s)")
                for sample in match["samples"][:3]:
                    location = clean_text(sample.get("location", ""), 180)
                    text = clean_text(sample.get("text", ""), 180).replace("`", "'")
                    lines.append(f"    - `{text}` ({location})")
        if entry.get("credits", {}).get("mentions"):
            lines.append("- CREDITS.html string mentions (raw evidence, not a licence verdict):")
            for name, match in entry["credits"]["mentions"].items():
                if match["count"]:
                    lines.append(f"  - {name}: {match['count']}")
        if entry.get("errors"):
            lines.append("- Errors:")
            lines.extend(f"  - {error}" for error in entry["errors"])
        lines.append("")
    if report.get("errors"):
        lines += ["## Audit errors", ""]
        lines.extend(f"- {error}" for error in report["errors"])
        lines.append("")
    lines += [
        "## Open gates",
        "",
        "- Manually test H.264, AAC and HEVC decoding and H.264 encoding on each supported platform.",
        "- Review each archive's CREDITS.html, notices, corresponding-source access, and legal/patent terms.",
        "- Review the official Chromium .100 versus Magnetite .147 security delta.",
        "- Perform manual extension, Wayland, container, and other platform checks.",
        "",
        "A green technical audit does not close any of these gates.",
        "",
    ]
    return "\n".join(lines)


def write_reports(out: Path, report: dict[str, Any]) -> None:
    out.mkdir(parents=True, exist_ok=True)
    (out / "report.json").write_text(
        json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    (out / "REPORT.md").write_text(render_markdown(report), encoding="utf-8")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--pin",
        type=Path,
        default=Path(__file__).resolve().parent.parent / "scripts" / "cef-official.sh",
        help="official CEF pin script (default: scripts/cef-official.sh)",
    )
    parser.add_argument("--out", type=Path, required=True, help="audit report directory")
    parser.add_argument(
        "--work-dir",
        type=Path,
        help="parent for temporary downloads/extractions (default: system temporary directory)",
    )
    parser.add_argument(
        "--archive",
        action="append",
        default=[],
        metavar="PLATFORM=PATH",
        help="use a pre-downloaded archive; repeat for each platform",
    )
    args = parser.parse_args(argv)
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    for subdirectory in ("inventory", "credits", "codec-matches"):
        shutil.rmtree(out / subdirectory, ignore_errors=True)
        (out / subdirectory).mkdir()

    report: dict[str, Any] = {
        "schema_version": 1,
        "generated_at": dt.datetime.now(dt.timezone.utc).isoformat(),
        "status": "running",
        "archives": [],
        "errors": [],
        "codec_verdict": "not-determined-by-string-scan",
        "legal_review": "pending",
        "corresponding_source_review": "pending",
        "manual_platform_checks": "pending",
        "release_readiness": "not-assessed-by-this-audit",
        "method": [
            "Download each pinned archive and compare its locally computed SHA-256 with scripts/cef-official.sh.",
            "Inventory every tar member; extract regular files only and do not follow archive links.",
            "Check the platform layout, CEF version header, CREDITS.html, and Magnetite patch markers.",
            "Run strings on extracted ELF, Mach-O, and PE files and record capped matching samples.",
        ],
        "string_patterns": {
            **{name: pattern.pattern for name, pattern in CODEC_PATTERNS.items()},
            **{name: pattern.pattern for name, pattern in RELATED_PATTERNS.items()},
        },
        "open_gates": [
            "manual codec decode/encode tests",
            "CREDITS/notices/corresponding-source and legal/patent review",
            "official Chromium security delta",
            "manual extension/Wayland/container/platform checks",
        ],
    }
    overrides: dict[str, Path] = {}
    try:
        for specification in args.archive:
            key, separator, value = specification.partition("=")
            if not separator or key not in PLATFORM_ARCHES or not value:
                raise AuditError(f"invalid --archive value: {specification}")
            if key in overrides:
                raise AuditError(f"duplicate --archive platform: {key}")
            overrides[key] = Path(value).resolve()
        pin_path = args.pin.resolve()
        pin = parse_pin(pin_path)
        report["pin"] = {
            "path": str(pin_path),
            "version": pin["version"],
            "base_url": pin["base_url"],
        }
        if shutil.which("strings") is None:
            raise AuditError("strings (binutils) is required for native archive scanning")
        if len(overrides) not in (0, len(PLATFORM_ARCHES)):
            raise AuditError("provide --archive for all five platforms or for none")
        if args.work_dir:
            args.work_dir.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(
            prefix="cef-official-audit-", dir=args.work_dir
        ) as temporary:
            work = Path(temporary)
            for archive_pin in pin["archives"]:
                entry = audit_archive(pin, archive_pin, overrides, work, out)
                report["archives"].append(entry)
                write_reports(out, report)
                if entry["errors"]:
                    report["errors"].append(f"{entry['platform']}: archive audit failed")
    except Exception as error:  # Always leave a machine-readable failure report.
        report["errors"].append(f"{type(error).__name__}: {error}")
    finally:
        failed = bool(report["errors"]) or any(
            entry.get("errors") for entry in report["archives"]
        )
        report["status"] = "failed" if failed else "completed"
        write_reports(out, report)

    print(f"audit report: {out / 'REPORT.md'}", file=sys.stderr)
    if report["status"] == "failed":
        for error in report["errors"]:
            print(f"error: {error}", file=sys.stderr)
        return 1
    print(
        "archive audit completed; codec, legal, security, and manual gates remain open",
        file=sys.stderr,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
