# /// script
# requires-python = ">=3.11"
# dependencies = ["jsonschema>=4.18,<5", "pillow>=11,<13"]
# ///
"""Check one local ZIP before reviewing it for the appearance catalog."""
import argparse
from pathlib import Path
from shutil import copytree
import stat
import sys
from tempfile import TemporaryDirectory
from zipfile import BadZipFile, ZIP_DEFLATED, ZIP_STORED, ZipFile
import zlib

from PIL import Image

from build_catalog import MAX_ZIP, package

REQUIRED = {"manifest.json", "day.png", "avatar.png", "loot.png"}
ALLOWED = REQUIRED | {"night.png", "preview.png"}


def review(path, output=None):
    if path.is_symlink() or not path.is_file() or path.stat().st_size > MAX_ZIP:
        raise ValueError("请选择不超过 16 MiB 的本地 ZIP 文件")
    with TemporaryDirectory() as temp, ZipFile(path) as archive:
        stage = Path(temp)
        items = archive.infolist()
        names = {item.filename for item in items}
        if len(names) != len(items) or not REQUIRED <= names <= ALLOWED:
            raise ValueError("ZIP 根目录只接受一份清单和规定的 PNG，不能缺少必需文件或重名")
        # The catalog publishes uncompressed ZIPs. Bound reads before decoding.
        if sum(i.file_size for i in items) > MAX_ZIP:
            raise ValueError("解压后的素材超过目录打包上限 16 MiB")
        for item in items:
            if item.orig_filename != item.filename:
                raise ValueError("ZIP 中的文件名不一致")
            if (stat.S_IFMT(item.external_attr >> 16) not in (0, stat.S_IFREG)
                    or item.flag_bits & 1 or item.compress_type not in (ZIP_STORED, ZIP_DEFLATED)):
                raise ValueError("仅接受普通文件，压缩方式限存储或 Deflate，不支持加密")
            if item.filename == "manifest.json" and item.file_size > 64 * 1024:
                raise ValueError("清单超过 64 KiB")
            data = archive.read(item)
            if len(data) != item.file_size:
                raise ValueError("文件长度不符")
            (stage / item.filename).write_bytes(data)
        entry, _, _ = package(stage)
        if output is not None:
            copytree(stage, output)
        return entry


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="按外观目录规则校验本地来稿")
    parser.add_argument("zip", type=Path)
    parser.add_argument("--out", type=Path, help="校验通过后导出到新目录，不覆盖旧稿")
    args = parser.parse_args()
    try:
        entry = review(args.zip, args.out)
    except (OSError, ValueError, BadZipFile, zlib.error, EOFError, RuntimeError,
            Image.DecompressionBombError) as exc:
        sys.exit(f"来稿校验失败  {exc}")
    print(f"校验通过  {entry['theme']['name']} · {entry['role']['name']} v{entry['version']}  "
          f"{entry['author']}  {entry['url']}")
