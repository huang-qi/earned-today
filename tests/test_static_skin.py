from contextlib import chdir
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from PIL import Image

from make_static_skin import make_skin
from review_appearance import review


class StaticSkinTests(unittest.TestCase):
    def test_photo_round_trip_without_metadata_or_overwrite(self):
        with TemporaryDirectory() as tmp, chdir(tmp):
            photo = Path("私人照片.jpg")
            exif = Image.Exif()
            exif[270] = "private metadata"
            Image.new("RGB", (640, 360), "teal").save(photo, exif=exif)
            original = photo.read_bytes()
            output = make_skin(photo, "xiaoju", "小橘", "小明")
            self.assertEqual(output.name, "xiaoju-v1.zip")
            self.assertEqual(photo.read_bytes(), original)
            stage = Path("检查")
            entry = review(output, stage)
            self.assertEqual(entry["role"], {"id": "xiaoju", "name": "小橘"})
            self.assertEqual(entry["author"], "小明")
            manifest = json.loads((stage / "manifest.json").read_bytes())
            for clip in manifest["clips"].values():
                self.assertEqual((clip["start"], clip["count"]), (0, 1))
            for name in ("day.png", "avatar.png", "preview.png"):
                with Image.open(stage / name) as image:
                    self.assertFalse(image.getexif())
            with self.assertRaises(FileExistsError):
                make_skin(photo, "xiaoju", "新名字", "小明")
            self.assertEqual(review(output), entry)

    def test_reject_invalid_images_and_role_id(self):
        with TemporaryDirectory() as tmp, chdir(tmp):
            for size, color, role in [((300, 600), "red", "cat"), ((592, 304), None, "cat"),
                                      ((592, 304), "teal", "bad/id")]:
                Image.new("RGBA", size, color).save("input.png")
                with self.assertRaises(ValueError):
                    make_skin("input.png", role, "小橘", "小明")
            self.assertFalse(list(Path.cwd().glob("*.zip")))
