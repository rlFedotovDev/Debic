#!/usr/bin/env python3
"""Read-only developer utility to list members of a .deb ar archive."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

AR_MAGIC = b"!<arch>\n"
HEADER_SIZE = 60


def read_members(package_path: Path) -> list[tuple[str, int]]:
    members: list[tuple[str, int]] = []

    with package_path.open("rb") as package:
        if package.read(8) != AR_MAGIC:
            raise ValueError("not an ar archive (missing !<arch> signature)")

        while True:
            header = package.read(HEADER_SIZE)
            if not header:
                break
            if len(header) != HEADER_SIZE:
                raise ValueError("truncated ar member header")
            if header[58:60] != b"`\n":
                raise ValueError("invalid ar member header terminator")

            raw_name = header[:16].decode("ascii", errors="strict").strip()
            try:
                member_size = int(header[48:58].decode("ascii").strip())
            except ValueError as error:
                raise ValueError("invalid ar member size") from error

            if member_size < 0:
                raise ValueError("negative ar member size")

            if raw_name.startswith("#1/"):
                try:
                    name_size = int(raw_name[3:])
                except ValueError as error:
                    raise ValueError("invalid BSD extended member name") from error
                if name_size < 0 or name_size > min(member_size, 4096):
                    raise ValueError("invalid BSD extended member name length")
                name_bytes = package.read(name_size)
                if len(name_bytes) != name_size:
                    raise ValueError("truncated BSD extended member name")
                name = name_bytes.rstrip(b"\0").decode("utf-8", errors="replace")
                payload_size = member_size - name_size
            else:
                name = raw_name[:-1] if raw_name.endswith("/") and raw_name not in {"/", "//"} else raw_name
                payload_size = member_size

            members.append((name, payload_size))
            package.seek(payload_size, 1)
            if member_size % 2:
                package.seek(1, 1)

    return members


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path, help="path to a .deb file")
    args = parser.parse_args()

    try:
        members = read_members(args.package)
    except (OSError, UnicodeError, ValueError) as error:
        print(f"inspect_deb.py: {error}", file=sys.stderr)
        return 1

    print(f"Package archive: {args.package}")
    for name, size in members:
        print(f"  {name:<24} {size:>12} bytes")
    print("Read-only inspection: nothing was extracted or executed.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
