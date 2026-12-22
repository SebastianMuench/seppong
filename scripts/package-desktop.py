#!/usr/bin/env python3
"""Package an existing Cargo desktop release build with its runtime assets."""

import argparse
from pathlib import Path
import re
import subprocess
import tarfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
TARGETS = {
    'x86_64-unknown-linux-gnu': 'linux-x64',
    'armv7-unknown-linux-gnueabihf': 'linux-armv7',
    'x86_64-pc-windows-msvc': 'windows-x64',
    'aarch64-apple-darwin': 'macos-arm64',
    'x86_64-apple-darwin': 'macos-x64',
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--tag', required=True, help='Release tag, such as v0.2.0')
    parser.add_argument('--target', required=True, choices=TARGETS)
    parser.add_argument('--target-dir', type=Path, default=ROOT / 'target')
    parser.add_argument('--output', type=Path, default=ROOT / 'target/release-packages')
    args = parser.parse_args()
    if not re.fullmatch(r'v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)', args.tag):
        parser.error('--tag must use vMAJOR.MINOR.PATCH')

    platform = TARGETS[args.target]
    windows = platform.startswith('windows-')
    executable = 'Seppong.exe' if windows else 'Seppong'
    binary = args.target_dir / args.target / 'release' / executable
    if not binary.is_file():
        parser.error(f'Missing executable {binary}. Build with cargo build --release --target {args.target}.')

    files = [(binary, executable), (ROOT / 'docs/play-desktop.md', 'README.md')]
    # Use the same tracked assets that ship in the source checkout.
    assets = subprocess.check_output(['git', 'ls-files', '-z', '--', 'assets/'], cwd=ROOT)
    for path in assets.decode('utf-8').split('\0'):
        if path:
            files.append((ROOT / path, path))

    args.output.mkdir(parents=True, exist_ok=True)
    name = f'Seppong-{args.tag}-{platform}'
    if windows:
        archive = args.output / f'{name}.zip'
        with zipfile.ZipFile(archive, 'w', compression=zipfile.ZIP_DEFLATED) as package:
            for source, relative in files:
                package.write(source, f'{name}/{relative}')
    else:
        archive = args.output / f'{name}.tar.gz'
        with tarfile.open(archive, 'w:gz') as package:
            for source, relative in files:
                package.add(source, arcname=f'{name}/{relative}', recursive=False)
    print(archive)


if __name__ == '__main__':
    main()
