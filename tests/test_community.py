"""Exercise the exact template, submission validator and catalog served to clients."""
import json
from pathlib import Path
from shutil import copytree
import tempfile
import unittest
from zipfile import ZipFile

from build_catalog import build, generate, key, package
from review_appearance import review

ROOT = Path(__file__).resolve().parents[1]
EXAMPLE = ROOT / "examples/rabbit"
ZIP = ROOT / "examples/rabbit-v1.zip"


class CommunityTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name) / "社区 投稿"
        self.root.mkdir()
        self.role = self.root / "examples" / "rabbit"
        copytree(EXAMPLE, self.role)
        self.manifest = self.role / "manifest.json"

    def edit(self, **changes):
        source = json.loads(self.manifest.read_bytes())
        source.update(changes)
        self.manifest.write_text(json.dumps(source, ensure_ascii=False), encoding="utf-8")

    def test_published_catalog_is_reproducible(self):
        self.assertGreater(build(ROOT, verify=True, base_index=None), 0)

    def test_template_round_trip_and_no_overwrite(self):
        dest = self.root / "来稿"
        entry = review(ZIP, dest)
        self.assertEqual(entry, package(EXAMPLE)[0])
        self.assertEqual(package(dest), package(EXAMPLE))
        with self.assertRaises(FileExistsError):
            review(ZIP, dest)

    def test_bad_zip_never_exports_source_files(self):
        path = self.root / "损坏.zip"
        dest = self.root / "来稿"
        with ZipFile(path, "w") as archive:
            for file in self.role.iterdir():
                archive.write(file, file.name)
            archive.writestr("extra.txt", "unexpected")
        with self.assertRaises(ValueError):
            review(path, dest)
        self.assertFalse(dest.exists())

    def test_missing_preview_fallback_and_legacy_compatibility(self):
        (self.role / "preview.png").unlink()
        plain, _, thumb = package(self.role)
        self.assertTrue(thumb.startswith(b"\x89PNG"))
        self.assertEqual(plain["minAppVersion"], "0.5.0")
        clips = json.loads(self.manifest.read_bytes())["clips"]
        for field, version in [("carry", "0.6.0"), ("bonus", "0.7.0")]:
            self.edit(clips={**clips, field: clips["earn"]})
            self.assertEqual(package(self.role)[0]["minAppVersion"], version)
        self.edit(clips={**clips, "carry": clips["earn"], "bonus": clips["earn"]})
        with self.assertRaises(ValueError):
            package(self.role)

    def test_invalid_drop_and_duplicate_keys(self):
        self.edit(drop={"frame": 12, "x": 1, "y": 1})
        with self.assertRaisesRegex(ValueError, "drop.frame"):
            package(self.role)
        original = (EXAMPLE / "manifest.json").read_text(encoding="utf-8")
        self.manifest.write_text(original.replace("{", '{"version": 2,', 1), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "重复字段"):
            package(self.role)

    def test_changed_package_must_increment_version(self):
        prev = package(self.role)[0]
        previous = {key(prev): prev}
        self.edit(note="更新说明")
        out = self.root / "output"
        out.mkdir()
        with self.assertRaisesRegex(ValueError, "递增"):
            generate(self.role.parent, out, previous)
        self.assertFalse((out / "index.json").exists())
        self.edit(version=prev["version"] + 1)
        self.assertEqual(generate(self.role.parent, out, previous), 1)
        item, = json.loads((out / "index.json").read_bytes())["packs"]
        self.assertEqual(review(out / item["url"]), item)

    def test_check_detects_stale_files_without_repairing_them(self):
        build(self.root, verify=False, base_index=None)
        target, = (self.root / "catalog/v1").glob("*.zip")
        target.write_bytes(b"bad")
        with self.assertRaisesRegex(ValueError, "不一致"):
            build(self.root, verify=True, base_index=None)
        self.assertEqual(target.read_bytes(), b"bad")

    def test_reject_duplicate_identity(self):
        copytree(self.role, self.role.parent / "same")
        with self.assertRaisesRegex(ValueError, "冲突"):
            build(self.root, verify=False, base_index=None)
