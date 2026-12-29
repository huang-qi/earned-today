# /// script
# requires-python = ">=3.11"
# dependencies = ["jsonschema>=4.18,<5", "pillow>=11,<13"]
# ///
"""Run the local and CI acceptance checks from a fresh checkout."""
import argparse
import os
from pathlib import Path
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--community-only", action="store_true", help="仅检查外观投稿和静态目录")
    mode.add_argument("--package", type=Path, help="通过后在新目录打包并检查当前平台")
    args = parser.parse_args()
    os.chdir(ROOT)
    tests = unittest.defaultTestLoader.discover(str(ROOT / "tests"), pattern="test_*.py")
    if not tests.countTestCases() or not unittest.TextTestRunner(verbosity=2).run(tests).wasSuccessful():
        return 1
    if args.community_only:
        return 0
    env = dict(os.environ, CARGO_BUILD_JOBS="1", CARGO_TARGET_DIR=str(ROOT / "target"))
    env.pop("EARNED_CATALOG_URL", None)
    if sys.platform == "win32":
        import windows_bundle
        dll = windows_bundle.prepare(env)
    subprocess.run(["cargo", "fmt", "--all", "--", "--check"], check=True, env=env)
    subprocess.run(["cargo", "test", "--release", "--locked", "--", "--test-threads=1"],
                   check=True, env=env)
    if args.package:
        if sys.platform == "win32":
            windows_bundle.package(args.package, dll, env)
        elif sys.platform == "darwin":
            if args.package.exists():
                parser.error("打包请指定新目录")
            subprocess.run(["scripts/package-mac.sh", args.package], check=True, env=env)
            archive, = args.package.glob("工位爆金币-*-mac-*.zip")
            subprocess.run(["unzip", "-tq", archive], check=True)
        else:
            parser.error("当前平台暂未提供打包检查")
    return 0


if __name__ == "__main__":
    sys.exit(main())
