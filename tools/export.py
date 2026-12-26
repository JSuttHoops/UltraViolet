"""Copy visible JPEGs from UltraViolet in a local vdev emulator. Read only."""
import argparse
import base64
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory


def files(album):
    """Guest filenames are built solely from the frame ID and a fixed suffix."""
    if not isinstance(album, list):
        raise ValueError("Invalid photo index")
    seen = set()
    for row in album:
        if not isinstance(row, dict) or type(row.get("trash")) is not bool:
            raise ValueError("Invalid photo index entry")
        if row["trash"]:
            continue
        frame = row.get("id")
        if type(frame) is not int or not 0 <= frame < (1 << 64) or frame in seen:
            raise ValueError("Invalid or duplicate frame ID")
        seen.add(frame)
        mode = row.get("mode")
        if mode not in ("Clean", "Film", "Both"):
            raise ValueError("Unknown frame mode")
        yield f"{frame:016x}.jpg", row.get("bytes")
        if mode == "Both":
            yield f"{frame:016x}.clean.jpg", row.get("clean_bytes")


def export(read, destination):
    """Validate both parts before publishing a pair. Never overwrite a folder."""
    dest = Path(destination).absolute()
    if dest.exists() or dest.is_symlink():
        raise FileExistsError(f"Choose a new destination folder. {dest} already exists.")
    index = read("album.json")
    entries = list(files(json.loads(index)))
    if not entries:
        raise ValueError("The library has no photos outside Trash.")
    dest.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=dest.parent) as scratch:
        staged = Path(scratch) / "photos"
        staged.mkdir()
        for filename, size in entries:
            if type(size) is not int or not 0 < size <= 16 << 20:
                raise ValueError(f"Unexpected file size for {filename}")
            data = read(filename)
            if (len(data) != size or not data.startswith(b"\xff\xd8")
                    or not data.endswith(b"\xff\xd9")):
                raise ValueError(f"Incomplete JPEG for {filename}")
            (staged / filename).write_bytes(data)
        if read("album.json") != index:
            raise ValueError("The library changed. Retry when the camera is idle.")
        if dest.exists() or dest.is_symlink():
            raise FileExistsError(dest)
        staged.rename(dest)
    return len(entries)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path, help="new folder for visible library photos")
    args = parser.parse_args()
    workspace = Path(__file__).resolve().parents[3]
    if not (workspace / "vdev/rpc.py").is_file():
        parser.error("Use the Violet development workspace with the app in apps/ultraviolet.")
    sys.path.insert(0, str(workspace))
    from vdev.rpc import request

    def read(key):
        reply = request("pull", path="ultraviolet." + key)
        return base64.b64decode(reply["data"], validate=True)

    try:
        count = export(read, args.folder)
    except (OSError, ValueError, RuntimeError) as error:
        parser.exit(1, f"Export stopped. {error}\n")
    print(f"Copied {count} JPEGs to {args.folder}")


if __name__ == "__main__":
    main()
