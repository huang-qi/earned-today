# /// script
# requires-python = ">=3.11"
# dependencies = ["jsonschema>=4.18,<5", "pillow>=11,<13"]
# ///
"""Export the rabbit example and submission tools into a new, local ZIP."""
from pathlib import Path
from shutil import copyfile
import sys
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile

from build_catalog import ROOT, build
from review_appearance import review

FILES = (
    ".gitattributes",
    "LICENSE",
    "ASSETS.md",
    ".github/ISSUE_TEMPLATE/appearance.yml",
    ".github/workflows/appearances.yml",
    "docs/appearance-publishing.md",
    "docs/skin-guide.md",
    "docs/skin-brief.md",
    "scripts/make_static_skin.py",
    "tests/test_static_skin.py",
    "scripts/build_catalog.py",
    "scripts/check_appearance.py",
    "scripts/review_appearance.py",
    "scripts/verify.py",
    "schemas/appearance-v1.schema.json",
    "tests/test_community.py",
    "examples/rabbit-v1.zip",
)


def export(output):
    with TemporaryDirectory() as tmp:
        stage = Path(tmp)
        for name in FILES:
            src, dest = ROOT / name, stage / name
            if src.is_symlink() or not src.is_file():
                raise ValueError(f"缺少普通文件 {name}")
            dest.parent.mkdir(parents=True, exist_ok=True)
            copyfile(src, dest)
        # Recreate the sample from the reviewed ZIP, never copy the live catalog.
        review(stage / "examples/rabbit-v1.zip", stage / "examples/rabbit")
        build(stage, verify=False, base_index=None)
        (stage / ".gitignore").write_text(".DS_Store\n__pycache__/\n.venv/\n.env*\n", encoding="utf-8")
        (stage / "README.md").write_text(
            "# 工位爆金币 · 外观社区\n\n"
            "[一张图制作皮肤](docs/skin-guide.md) · [外观需求单](docs/skin-brief.md)\n\n"
            "[下载兔骑士模板](examples/rabbit-v1.zip) · [投稿与审核](docs/appearance-publishing.md) · "
            "[浏览目录](catalog/v1/index.json)\n\n"
            "[代码许可](LICENSE) · [示例美术许可](ASSETS.md)\n\n"
            "用户可以直接将角色 ZIP 拖到挂件上。作者可从 Issues 的「外观投稿」表单提交一个 ZIP。"
            "请只附可以公开的素材和示例截图。\n\n"
            '<a id="appearance-pack"></a>\n## 外观包 v1\n\n'
            "复制 [rabbit](examples/rabbit/) 开始制作。保留根目录的 manifest.json、day.png、"
            "avatar.png 和 loot.png，按需提供 night.png 和 preview.png。"
            "给自己的作品换上独立的主题与角色 ID，更新时递增版本。"
            "尺寸和字段见[示例清单](examples/rabbit/manifest.json)与[规范](schemas/appearance-v1.schema.json)。\n\n"
            "维护者在根目录运行 `uv run --no-project scripts/verify.py --community-only`。"
            "工作流只校验，合入与分发由维护者负责。\n",
            encoding="utf-8",
        )
        output.parent.mkdir(parents=True, exist_ok=True)
        with ZipFile(output, "x", compression=ZIP_DEFLATED) as archive:
            for file in sorted(stage.rglob("*")):
                if file.is_file():
                    archive.write(file, file.relative_to(stage))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("用法  uv run --no-project scripts/export_community.py 新文件.zip")
    export(Path(sys.argv[1]))
    print("外观社区模板已导出", sys.argv[1])
