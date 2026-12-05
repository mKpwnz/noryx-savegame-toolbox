"""Rebuild the pinned, offline icon catalogue. No JavaScript is executed."""
from __future__ import annotations

import argparse
import base64
import hashlib
import html
import json
from pathlib import Path
import re
import tarfile

PACKAGE_VERSION = "4.4.0"
PACKAGE_INTEGRITY = "7Mz8bmGoY6tZ6l3C2TXwNMLVSr0I8HPwjjFIERAuJFj3rWwLxdF2ZLkDqdrVuEE1dx5b/VXyIsP4WoSU6Q40KQ=="
MAX_ICONS = 10000
MAX_ARCHIVE_BYTES = 32 * 1024 * 1024
MAX_SVG_BYTES = 128 * 1024
ATTRIBUTES = {
    "d", "stroke", "strokeLinecap", "strokeLinejoin", "strokeWidth",
    "fill", "fillRule", "clipRule", "opacity", "fillOpacity", "strokeOpacity",
    "x", "y", "x1", "x2", "y1", "y2", "cx", "cy", "r", "rx", "ry",
    "width", "height", "points", "transform", "strokeDasharray", "strokeDashoffset",
}
TAGS = {"path", "circle", "ellipse", "rect", "line", "polyline", "polygon"}


def slug(name: str) -> str:
    name = re.sub(r"Icon$", "", name)
    name = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1-\2", name)
    name = re.sub(r"([a-z0-9])([A-Z])", r"\1-\2", name)
    name = re.sub(r"([a-zA-Z])([0-9])", r"\1-\2", name)
    return name.lower().replace("three-d", "3d").replace("three-g", "3g").replace("four-g", "4g").replace("five-g", "5g").replace("twenty-four", "24")


def svg_from_module(source: str) -> bytes:
    match = re.search(r"= (\[.*?\]);", source, re.S)
    if match is None:
        raise ValueError("Expected an icon data array")
    data = json.loads(re.sub(r'([,{]\s*)([a-zA-Z][a-zA-Z0-9]*):', r'\1"\2":', match[1]))
    if not 1 <= len(data) <= 128:
        raise ValueError("Unexpected SVG element count")
    elements = []
    for tag, attributes in data:
        if tag not in TAGS or set(attributes) - ATTRIBUTES - {"key"}:
            raise ValueError(f"Unsupported SVG shape: {tag}, {attributes.keys()}")
        attrs = []
        for key, value in attributes.items():
            if key == "key":
                continue
            key = re.sub(r"[A-Z]", lambda m: "-" + m[0].lower(), key)
            value = "white" if value == "currentColor" else str(value)
            attrs.append(f'{key}="{html.escape(value, quote=True)}"')
        elements.append("<" + tag + " " + " ".join(attrs) + "/>")
    svg = ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none">' + "".join(elements) + "</svg>\n").encode()
    if len(svg) > MAX_SVG_BYTES:
        raise ValueError("Oversized SVG")
    return svg


def read_package(archive: Path) -> tuple[dict, str, str]:
    if not archive.is_file() or archive.stat().st_size > MAX_ARCHIVE_BYTES:
        raise ValueError("Missing or oversized pinned package")
    digest = hashlib.sha512(archive.read_bytes()).digest()
    if base64.b64encode(digest).decode() != PACKAGE_INTEGRITY:
        raise ValueError("Pinned package integrity mismatch")
    icons, license_text, index = {}, "", ""
    with tarfile.open(archive, mode="r|gz") as package:
        total_bytes = 0
        for number, member in enumerate(package):
            total_bytes += member.size
            if number >= 32000 or total_bytes > 128 * 1024 * 1024:
                raise ValueError("Package expansion limit exceeded")
            is_icon = member.name.startswith("package/dist/esm/") and member.name.endswith("Icon.js")
            if not (is_icon or member.name in {"package/LICENSE.md", "package/dist/esm/index.js"}):
                continue
            if member.size > 8 * 1024 * 1024:
                raise ValueError("Oversized selected package member")
            stream = package.extractfile(member)
            if stream is None:
                raise ValueError("Non-file package member")
            source = stream.read().decode("utf-8")
            if is_icon:
                name = Path(member.name).stem.removesuffix("Icon")
                icons[name] = svg_from_module(source)
                if len(icons) > MAX_ICONS:
                    raise ValueError("Icon limit exceeded")
            elif member.name.endswith("LICENSE.md"):
                license_text = source
            else:
                index = source
    if not icons or "MIT License" not in license_text or not index:
        raise ValueError("Incomplete free package")
    return icons, license_text, index


def normalize_name(value: str) -> str:
    value = re.sub("[^a-z0-9]", "", value.lower())
    replacements = {
        "twentyfour": "24", "fourk": "4k", "sevenz": "7z",
        "onenine": "19", "nineone": "91", "first": "1st",
        "second": "2nd", "third": "3rd",
    }
    for before, after in replacements.items():
        value = value.replace(before, after)
    return value


def assign_categories(icons: dict[str, bytes], index: str, categories: list[dict]) -> tuple[dict, dict, list]:
    aliases = {}
    for exports, module in re.findall(r"export \{ (.*?) \} from './(.*?)Icon.js';", index):
        for alias in re.findall(r"default as (\w+)", exports):
            aliases[normalize_name(slug(alias.removesuffix("FreeIcons")))] = module
    names = {name: slug(name) for name in icons}
    masks = {name: 0 for name in icons}
    unknown = []
    for number, category in enumerate(categories):
        if len(category["icons"]) > MAX_ICONS:
            raise ValueError("Category icon limit exceeded")
        for item in category["icons"]:
            name = aliases.get(normalize_name(item))
            if name is None or name not in icons:
                unknown.append(item)
                continue
            masks[name] |= 1 << number
    # Upstream ships compatibility aliases as separate identical shape arrays.
    geometry_masks = {}
    for name, svg in icons.items():
        geometry_masks[svg] = geometry_masks.get(svg, 0) | masks[name]
    for name, svg in icons.items():
        masks[name] |= geometry_masks[svg]
    if len(unknown) > 64:
        raise ValueError(f"Excessive unmatched website names: {unknown[:40]}")
    if len(set(names.values())) != len(names):
        raise ValueError("Duplicate icon slugs")
    return names, masks, unknown


def build(archive: Path, metadata: Path, check: bool) -> None:
    root = Path(__file__).resolve().parents[1]
    icons, license_text, index = read_package(archive)
    if metadata.stat().st_size > 2 * 1024 * 1024:
        raise ValueError("Category metadata exceeds limit")
    snapshot = json.loads(metadata.read_text(encoding="utf-8"))
    categories = snapshot["categories"]
    if not 1 <= len(categories) <= 63:
        raise ValueError("Categories exceed the bitset")
    names, masks, unknown = assign_categories(icons, index, categories)
    ordered = sorted(icons, key=names.get)
    blob = bytearray()
    entries = []
    for name in ordered:
        offset = len(blob)
        blob.extend(icons[name])
        entries.append(f'    IconInfo {{ name: IconName::{name}, slug: "{names[name]}", identifier: "{name}", category_mask: {masks[name]}, offset: {offset}, length: {len(icons[name])} }},')
    enum = "\n".join(f"    {name}," for name in ordered)
    all_names = "\n".join(f"        Self::{name}," for name in ordered)
    category_code = "\n".join(
        f'    IconCategory {{ slug: {json.dumps(c["slug"])}, title: {json.dumps(c["title"])} }},'
        for c in categories
    )
    generated = f"""// Generated by tools/import_icons.py; do not edit.
// SPDX-License-Identifier: MIT; original icon data: Hugeicons.
use super::{{IconCategory, IconInfo}};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum IconName {{
{enum}
}}
impl IconName {{
    pub const ALL: &'static [Self] = &[
{all_names}
    ];
}}
#[rustfmt::skip]
pub static CATEGORIES: &[IconCategory] = &[
{category_code}
];
#[rustfmt::skip]
pub(super) static INFO: &[IconInfo] = &[
{chr(10).join(entries)}
];
"""
    provenance = {
        "package": "@hugeicons/core-free-icons",
        "version": PACKAGE_VERSION,
        "license": "MIT",
        "source": "https://registry.npmjs.org/@hugeicons/core-free-icons/-/core-free-icons-4.4.0.tgz",
        "integrity": "sha512-" + PACKAGE_INTEGRITY,
        "style": "Stroke Rounded",
        "icon_count": len(ordered),
        "category_source": snapshot["source"],
        "category_snapshot_date": snapshot["date"],
        "category_count": len(categories),
        "website_names_absent_from_package": sorted(unknown),
        "uncategorized": [names[n] for n in ordered if masks[n] == 0],
        "svgpack_sha256": hashlib.sha256(blob).hexdigest(),
        "conversion": "JS shape arrays converted to SVG; currentColor becomes white for GPUI tint masks; geometry preserved.",
    }
    outputs = {
        root / "assets/icons/icons.svgpack": bytes(blob),
        root / "assets/icons/LICENSE.md": license_text.encode(),
        root / "assets/icons/provenance.json": (json.dumps(provenance, indent=4) + "\n").encode(),
        root / "src/icons/generated.rs": generated.encode(),
    }
    for path, content in outputs.items():
        if check:
            if path.read_bytes() != content:
                raise ValueError(f"Generated output differs: {path}")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
    print(f"{len(ordered)} icons, {len(categories)} categories, {len(provenance['uncategorized'])} uncategorized, {len(blob)} SVG bytes")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", required=True, type=Path)
    parser.add_argument("--metadata", type=Path, default=Path(__file__).resolve().parents[1] / "assets/icons/categories.json")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    build(args.archive, args.metadata, args.check)


if __name__ == "__main__":
    main()
