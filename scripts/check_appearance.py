# /// script
# requires-python = ">=3.11"
# dependencies = ["jsonschema>=4.18,<5", "pillow>=11,<13"]
# ///
"""Validate an unpacked v1 character folder without installing it."""
import json
from pathlib import Path
import sys

from jsonschema import Draft202012Validator
from PIL import Image

SCHEMA = Path(__file__).resolve().parents[1] / "schemas" / "appearance-v1.schema.json"


def check(folder):
    sizes = {"avatar.png": (112, 112), "loot.png": (256, 64), "preview.png": (296, 152)}
    allowed = {"manifest.json", "day.png", "night.png", *sizes}
    for path in folder.iterdir():
        if path.name not in allowed or not path.is_file() or path.is_symlink():
            raise ValueError(f"包内含未声明文件或链接 {path.name}")

    m = json.loads((folder / "manifest.json").read_text(encoding="utf-8"))
    validator = Draft202012Validator(json.loads(SCHEMA.read_text(encoding="utf-8")))
    for error in validator.iter_errors(m):
        raise ValueError(f"{error.json_path} {error.message}")

    sheet = m["sheet"]
    scale, columns, rows = (int(sheet[k]) for k in ("scale", "columns", "rows"))
    w, h = scale*148, scale*76
    sizes["day.png"] = sizes["night.png"] = (columns*w, rows*h)
    if max(sizes["day.png"]) > 4096 or columns*rows*w*h > 8_388_608:
        raise ValueError("单张图集最长边为 4096 像素，总像素上限为 8388608")
    frames = set()
    for name, clip in m["clips"].items():
        end = clip["start"] + clip["count"]
        if end > columns*rows:
            raise ValueError(f"clips.{name} 超出图集范围")
        frames.update(range(int(clip["start"]), int(end)))
    if m["drop"]["frame"] >= m["clips"]["earn"]["count"]:
        raise ValueError("drop.frame 必须在 earn 动作内")

    for name, size in sizes.items():
        path = folder / name
        if name in ("preview.png", "night.png") and not path.exists():
            continue
        with Image.open(path, formats=["PNG"]) as img:
            if img.mode != "RGBA" or img.size != size or img.is_animated:
                raise ValueError(f"{name} 需要 {size[0]}×{size[1]} RGBA 静态 PNG")
            alpha = img.getchannel("A")
            if name == "loot.png":
                for i in range(4):
                    tile = alpha.crop((i*64, 0, i*64+64, 64))
                    if tile.getextrema()[1] < 128 or any(tile.getpixel((x,y)) for x in (0,63) for y in (0,63)):
                        raise ValueError(f"战利品第 {i+1} 格为空或四角不透明")
            elif name in ("day.png", "night.png"):
                for i in sorted(frames):
                    x, y = i%columns*w, i//columns*h
                    if not alpha.crop((x, y, x+w, y+h)).getbbox():
                        raise ValueError(f"{name} 引用了空帧 {i}")
            elif not alpha.getbbox():
                raise ValueError(f"{name} 为空图")
    return f"{m['theme']['id']}/{m['role']['id']} v{m['version']} · {len(frames)} 帧"


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("用法：uv run scripts/check_appearance.py 角色目录")
    try:
        print("校验通过", check(Path(sys.argv[1])))
    except (OSError, ValueError, Image.DecompressionBombError) as exc:
        sys.exit(f"校验失败  {exc}")
