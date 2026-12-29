# /// script
# requires-python = ">=3.11"
# dependencies = ["jsonschema>=4.18,<5", "pillow>=11,<13"]
# ///
"""把一张横图打包为可直接导入的静态角色外观。"""
import argparse
import json
from pathlib import Path
from shutil import copyfile
from tempfile import TemporaryDirectory

from PIL import Image, ImageOps

from build_catalog import ROOT, package


def make_skin(source, role_id, name, author, version=1):
    rabbit = ROOT / "examples/rabbit"
    clip = {"start": 0, "count": 1, "fps": 1}
    manifest = {
        "schemaVersion": 1, "version": version, "author": author.strip(),
        "theme": {"id": "personal", "name": "自制外观"},
        "role": {"id": role_id, "name": name.strip()},
        "note": "静态外观 · 战利品来自工位爆金币兔骑士示例",
        "sheet": {"scale": 4, "columns": 1, "rows": 1},
        "clips": {"idle": clip, "earn": clip, "rest": clip},
        "drop": {"frame": 0, "x": 148, "y": 76},
        "loot": json.loads((rabbit / "manifest.json").read_bytes())["loot"],
    }
    with TemporaryDirectory() as tmp:
        folder = Path(tmp)
        with Image.open(source, formats=["PNG", "JPEG", "WEBP"]) as original:
            if getattr(original, "is_animated", False):
                raise ValueError("请选择单张静态图片")
            photo = ImageOps.exif_transpose(original).convert("RGBA")
        if photo.width <= photo.height:
            raise ValueError("请使用横图，建议尺寸为592×304像素")
        photo.info.clear()
        for file, size in (("day.png", (592, 304)), ("preview.png", (296, 152)), ("avatar.png", (112, 112))):
            ImageOps.fit(photo, size, Image.Resampling.LANCZOS).save(folder / file)
        copyfile(rabbit / "loot.png", folder / "loot.png")
        (folder / "manifest.json").write_text(json.dumps(manifest, ensure_ascii=False), encoding="utf-8")
        _, raw, _ = package(folder)

    dest = Path(f"{role_id}-v{version}.zip")
    with dest.open("xb") as output:
        output.write(raw)
    return dest


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", type=Path, help="PNG、JPEG或WebP横图，主角居中")
    parser.add_argument("--id", required=True, help="用小写字母开头，例如 xiaoju")
    parser.add_argument("--name", required=True, help="角色名，最多12字")
    parser.add_argument("--author", required=True, help="署名，最多64字")
    parser.add_argument("--version", type=int, default=1, help="更新原角色时递增，默认1")
    args = parser.parse_args()
    try:
        result = make_skin(args.image, args.id, args.name, args.author, args.version)
    except FileExistsError:
        parser.error("已有同名文件。更新角色请递增 --version")
    except (OSError, ValueError, Image.DecompressionBombError) as exc:
        parser.error(str(exc))
    print(f"已生成 {result}，拖入挂件后保存即可使用。")
    print("图片已居中裁切并清除元数据。分享前请检查画面和署名，示例美术许可见 ASSETS.md。")
