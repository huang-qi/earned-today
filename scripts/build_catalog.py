# /// script
# requires-python = ">=3.11"
# dependencies = ["jsonschema>=4.18,<5", "pillow>=11,<13"]
# ///
"""Build or check the static v1 appearance catalog from examples/*/."""
import argparse
from hashlib import sha256
from io import BytesIO
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile, ZipInfo

from PIL import Image

from check_appearance import check

ROOT = Path(__file__).resolve().parents[1]
MAX_ZIP, MAX_PREVIEW, MAX_INDEX = 16 * 1024**2, 256 * 1024, 512 * 1024


def unique_fields(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("清单包含重复字段")
    for key, value in pairs:
        if isinstance(value, float) and key != "intensity":
            raise ValueError("除动效强度外，清单数字需要使用整数写法")
        strings = value if isinstance(value, list) else [value]
        if any(isinstance(s, str) and not s.isprintable() for s in strings):
            raise ValueError("清单文本不能包含控制符")
    return obj


def reject_constant(_):
    raise ValueError("清单不允许无穷值或 NaN")


def preview(folder, manifest):
    path = folder / "preview.png"
    if path.exists():
        return path.read_bytes()
    sheet = manifest["sheet"]
    w, h = 148 * sheet["scale"], 76 * sheet["scale"]
    row, col = divmod(manifest["clips"]["idle"]["start"], sheet["columns"])
    with Image.open(folder / "day.png") as image:
        first = image.crop((w * col, h * row, w * (col + 1), h * (row + 1)))
        result = BytesIO()
        # No original file metadata or platform-dependent compression decisions.
        first.info.clear()
        first.resize((296, 152), Image.Resampling.NEAREST).save(result, "PNG", compress_level=0)
        return result.getvalue()


def package(folder):
    paths = sorted(folder.iterdir())
    if len(paths) > 6 or any(p.is_symlink() or not p.is_file() for p in paths):
        raise ValueError("仅接受清单和图片，禁止目录和链接")
    if sum(p.stat().st_size for p in paths) > MAX_ZIP:
        raise ValueError("外观包超过 16 MiB")
    manifest = folder / "manifest.json"
    if manifest.stat().st_size > 64 * 1024:
        raise ValueError("清单超过 64 KiB")
    check(folder)
    m = json.loads(manifest.read_bytes(), object_pairs_hook=unique_fields, parse_constant=reject_constant)
    if m["version"] > 2**32 - 1:
        raise ValueError("版本号超出 u32 范围")
    out = BytesIO()
    with ZipFile(out, "w", allowZip64=False) as archive:
        for path in paths:
            data = path.read_bytes()
            if path.name == "manifest.json":
                data = data.replace(b"\r\n", b"\n")
            elif data[24:26] != b"\x08\x06":
                raise ValueError(f"{path.name} 需要 8 位 RGBA PNG")
            # Fixed timestamp, order, permissions, and uncompressed PNGs.
            entry = ZipInfo(path.name, (1980, 1, 1, 0, 0, 0))
            entry.create_system = 3
            entry.external_attr = 0o100644 << 16
            archive.writestr(entry, data)
    raw, thumb = out.getvalue(), preview(folder, m)
    if len(raw) > MAX_ZIP or len(thumb) > MAX_PREVIEW:
        raise ValueError("ZIP 超过 16 MiB 或预览图超过 256 KiB")
    entry = {key: m[key] for key in ("theme", "role", "author", "version", "schemaVersion")}
    stem = f"{m['theme']['id']}-{m['role']['id']}-v{m['version']}"
    min_version = "0.7.0" if "bonus" in m["clips"] else ("0.6.0" if "carry" in m["clips"] else "0.5.0")
    entry.update(minAppVersion=min_version, preview=stem+".png", url=stem+".zip",
                 bytes=len(raw), sha256=sha256(raw).hexdigest(),
                 previewSha256=sha256(thumb).hexdigest())
    return entry, raw, thumb


def key(entry):
    return entry["theme"]["id"], entry["role"]["id"]


def generate(source, output, previous):
    roles, themes = {}, {}
    if source.is_symlink():
        raise ValueError("源目录不能是链接")
    for folder in sorted(source.iterdir()):
        if folder.is_symlink():
            raise ValueError(f"禁止链接 {folder}")
        if not folder.is_dir():
            continue
        if len(roles) >= 500:
            raise ValueError("目录最多 500 个角色")
        entry, raw, thumb = package(folder)
        identity = key(entry)
        if identity in roles or (output / entry["url"]).exists():
            raise ValueError(f"{folder.name} 角色 ID 或生成文件名冲突")
        theme = entry["theme"]
        if themes.setdefault(theme["id"], theme["name"]) != theme["name"]:
            raise ValueError(f"{folder.name} 同一主题 ID 应使用同一名称")
        old = previous.get(identity)
        if old and entry != old and entry["version"] <= old["version"]:
            raise ValueError(f"{folder.name} 更新需递增 version，不能覆盖或降级")
        roles[identity] = entry
        (output / entry["url"]).write_bytes(raw)
        (output / entry["preview"]).write_bytes(thumb)
    index = {"schemaVersion": 1, "packs": [roles[k] for k in sorted(roles)]}
    data = (json.dumps(index, ensure_ascii=False, indent=2) + "\n").encode()
    if len(data) > MAX_INDEX:
        raise ValueError("目录超过 512 KiB")
    (output / "index.json").write_bytes(data)
    return len(roles)


def build(root, verify, base_index):
    dest = root / "catalog/v1"
    if dest.is_symlink() or dest.parent.is_symlink():
        raise ValueError("输出目录不能是链接")
    current = set()
    if dest.exists():
        for path in dest.iterdir():
            if path.is_symlink() or not path.is_file():
                raise ValueError(f"输出目录含链接或子目录 {path.name}")
            current.add(path.name)
    base = base_index or dest / "index.json"
    previous = {}
    if base_index or base.exists():
        if base.is_symlink() or base.stat().st_size > MAX_INDEX:
            raise ValueError("基线目录无效")
        previous = {key(e): e for e in json.loads(base.read_bytes())["packs"]}
    with TemporaryDirectory() as temp:
        stage = Path(temp)
        count = generate(root / "examples", stage, previous)
        expected = {p.name for p in stage.iterdir()}
        extra = sorted(current - expected)
        if extra:
            raise ValueError(f"请确认并移出旧版或多余文件 {extra}")
        for name in sorted(expected, key=lambda n: n == "index.json"):
            path = dest / name
            data = (stage / name).read_bytes()
            if name in current and path.stat().st_size == len(data) and path.read_bytes() == data:
                continue
            if verify:
                raise ValueError(f"{name} 缺失或不一致，请重新生成目录")
            dest.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
    return count


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="只检查，不修改目录")
    parser.add_argument("--base-index", type=Path, help="从目标分支取出的基线 index.json")
    args = parser.parse_args()
    try:
        total = build(ROOT, args.check, args.base_index)
    except (OSError, ValueError, TypeError, KeyError, Image.DecompressionBombError) as exc:
        sys.exit(f"外观目录失败  {exc}")
    print("校验通过" if args.check else "已生成", f"catalog/v1 · {total} 个角色")
