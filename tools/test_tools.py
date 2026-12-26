"""Run from the repository with python -m unittest discover -s tools -v."""
from contextlib import contextmanager, redirect_stdout
import hashlib
import io
import json
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch
from zipfile import ZipFile

import build
import release
from export import export


@contextmanager
def workspace():
    with tempfile.TemporaryDirectory() as parent:
        yield Path(parent) / "Album"


class ExportTests(unittest.TestCase):
    def setUp(self):
        self.files = {
            "album.json": json.dumps([
                dict(id=42, mode="Both", bytes=5, clean_bytes=5, trash=False),
                dict(id=41, mode="Clean", bytes=5, trash=False),
                dict(id=40, mode="Film", bytes=5, trash=True),
            ]).encode(),
            "000000000000002a.jpg": b"\xff\xd8A\xff\xd9",
            "000000000000002a.clean.jpg": b"\xff\xd8B\xff\xd9",
            "0000000000000029.jpg": b"\xff\xd8C\xff\xd9",
        }

    def test_pairs_complete_and_trash_excluded(self):
        with workspace() as dest:
            self.assertEqual(export(self.files.__getitem__, dest), 3)
            expected = {k: v for k, v in self.files.items() if k.endswith(".jpg")}
            self.assertEqual({p.name: p.read_bytes() for p in dest.iterdir()}, expected)
            with self.assertRaises(FileExistsError):
                export(self.files.__getitem__, dest)

    def test_damaged_pair_never_publishes_half(self):
        self.files["000000000000002a.clean.jpg"] = b"short"
        with workspace() as dest:
            with self.assertRaises(ValueError):
                export(self.files.__getitem__, dest)
            self.assertFalse(dest.exists())
            self.assertEqual(list(dest.parent.iterdir()), [])

    def test_invalid_ids_do_not_select_files(self):
        for frame in ["../s", -3, True, 2**64, 42.0]:
            with self.subTest(frame=frame), workspace() as dest:
                self.files["album.json"] = json.dumps([dict(id=frame, mode="Clean", trash=False)])
                with self.assertRaises(ValueError):
                    export(self.files.__getitem__, dest)
                self.assertFalse(dest.exists())

    def test_album_changes_are_detected(self):
        def read(key):
            data = self.files[key]
            if key == "album.json":
                self.files[key] = b"[]"
            return data

        with workspace() as dest:
            with self.assertRaisesRegex(ValueError, "changed"):
                export(read, dest)
            self.assertFalse(dest.exists())


class PackageTests(unittest.TestCase):
    def test_store_files_have_relative_names_and_match_checksums(self):
        with workspace() as folder, redirect_stdout(io.StringIO()):
            folder.mkdir()
            app = folder / build.STORE_ASSET
            app.write_bytes(b"\x7fELF\x02\x01".ljust(16, b"\0") + struct.pack("<HH", 3, 183)
                            + build.manifest())
            license_file = folder / "local-name.txt"
            license_file.write_bytes(b"sample license")
            files = {"LICENSE": license_file}
            release.stage(folder, files)
            sums = (folder / "SHA256SUMS").read_text().splitlines()
            self.assertEqual(len(sums), 2)
            for line, name in zip(sums, [app.name, release.NOTICES]):
                digest = hashlib.sha256((folder / name).read_bytes()).hexdigest()
                self.assertEqual(line, f"{digest}  {name}")
            with ZipFile(folder / release.NOTICES) as notices:
                self.assertEqual(notices.namelist(), ["LICENSE"])
                self.assertEqual(notices.read("LICENSE"), b"sample license")
            license_file.write_bytes(b"")
            with self.assertRaisesRegex(ValueError, "Empty notice"):
                release.stage(folder, files)
            app.write_bytes(b"truncated")
            with self.assertRaises(ValueError):
                release.stage(folder, files)

    def test_only_camera_and_audio_output_with_exact_trailer(self):
        vmf = build.manifest()
        self.assertEqual(vmf[-4:], b"VMF1")
        self.assertEqual(struct.unpack("<H", vmf[-6:-4])[0], len(vmf) - 6)
        self.assertTrue(vmf.startswith(b"caps: camera audio-out\nwhy: "))
        header = b"\x7fELF\x02\x01".ljust(16, b"\0") + struct.pack("<HH", 3, 183)
        build.check_store(header + vmf)
        for wrong in [header, header + vmf + b"extra", header + str(build.ROOT).encode() + vmf]:
            with self.assertRaises(ValueError):
                build.check_store(wrong)

    def test_permissions_cannot_expand_silently(self):
        with tempfile.TemporaryDirectory() as directory, patch.object(build, "ROOT", Path(directory)):
            (build.ROOT / "manifest.txt").write_text("caps: camera net\nwhy: Test\n")
            with self.assertRaises(SystemExit):
                build.manifest()
