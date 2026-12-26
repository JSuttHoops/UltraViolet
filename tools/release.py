"""Stage a checked Store build, the accompanying notices and SHA-256 sums."""
import hashlib
from pathlib import Path
import subprocess
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from build import BUILD, ROOT, STORE_ASSET, build, check_store
from notices import contents
from prepare import prepare

NOTICES = "UltraViolet-notices.zip"


def stage(folder, files):
    """Use only release filenames and fixed timestamps in public metadata."""
    app = folder / STORE_ASSET
    check_store(app.read_bytes())
    archive = folder / NOTICES
    temp = archive.with_suffix(".tmp")
    with ZipFile(temp, "w") as out:
        for name, source in files.items():
            data = source.read_bytes()
            if not data.strip():
                raise ValueError(f"Empty notice in {name}")
            out.writestr(ZipInfo(name), data, compress_type=ZIP_DEFLATED)
    temp.replace(archive)
    sums = "".join(
        f"{hashlib.sha256(file.read_bytes()).hexdigest()}  {file.name}\n"
        for file in (app, archive)
    )
    (folder / "SHA256SUMS").write_text(sums, encoding="ascii", newline="\n")
    print(sums, end="")


if __name__ == "__main__":
    prepare()
    app = build()
    third_party = ROOT / "THIRD_PARTY.txt"
    if third_party.read_text(encoding="utf-8") != contents():
        raise SystemExit("Review dependency notices and run python tools/notices.py")
    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    docs = Path(sysroot) / "share/doc/rust"
    files = {
        "LICENSE": ROOT / "LICENSE",
        "THIRD_PARTY.txt": third_party,
        "musl/COPYRIGHT": BUILD / "toolchain/ziglang/lib/libc/musl/COPYRIGHT",
        "rust/COPYRIGHT-library.html": docs / "COPYRIGHT-library.html",
    }
    licenses = sorted((docs / "licenses").glob("*.txt"))
    if not licenses:
        raise SystemExit("Install Rust's documentation with rustup component add rust-docs")
    files.update((f"rust/licenses/{path.name}", path) for path in licenses)
    stage(app.parent, files)
