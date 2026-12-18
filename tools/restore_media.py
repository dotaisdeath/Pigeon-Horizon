"""Restore the processed song and frames from the official v0.4.0 mod archive."""
import argparse
import hashlib
from pathlib import Path
import zipfile

ROOT = Path(__file__).resolve().parents[1]
MOD = ROOT / "pigeon_horizon"
SHA256 = "d4c07881d813cb8243868f6d26ccc124c99430bbfc9939b4d7daec201ec930b0"


def restore(archive: Path) -> None:
    base = "assets/pigeon_horizon"
    media = [f"{base}/sounds/solo.ogg"]
    media += [f"{base}/textures/entity/solo{i}.png" for i in range(178)]
    with archive.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != SHA256:
            raise SystemExit("Expected the unmodified Pigeon (Horizon) v0.4.0 .hmod")
        stream.seek(0)
        with zipfile.ZipFile(stream) as package:
            # Read only the fixed media paths. Keep all local code and edits.
            missing = []
            for name in media:
                dest = MOD / name
                if not dest.resolve().is_relative_to(MOD.resolve()):
                    raise SystemExit(f"Unexpected path: {dest}")
                if not dest.exists():
                    missing.append(name)
                elif dest.read_bytes() != package.read(name):
                    raise SystemExit(f"Local file differs, stopped before writing: {name}")
            for name in missing:
                dest = MOD / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                with dest.open("xb") as target:
                    target.write(package.read(name))
    print(f"Restored {len(missing)} files. All {len(media)} media files are present.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    restore(parser.parse_args().archive)
