#!/usr/bin/env python3
"""Check downloaded desktop packages against the release checkout without extracting them."""

import argparse
import json
from pathlib import Path
import subprocess
import tarfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
# Expected file(1) descriptions on the Ubuntu verification runner.
FORMATS = {
    'linux-x64': ('ELF 64-bit', 'x86-64'),
    'linux-armv7': ('ELF 32-bit', 'ARM', 'ld-linux-armhf.so.3'),
    'windows-x64': ('PE32+', 'x86-64'),
    'macos-arm64': ('Mach-O 64-bit', 'arm64'),
    'macos-x64': ('Mach-O 64-bit', 'x86_64'),
}


def verify_archive(path, platform, files):
    windows = platform.startswith('windows-')
    executable = 'Seppong.exe' if windows else 'Seppong'
    prefix = path.name.removesuffix('.zip' if windows else '.tar.gz') + '/'
    expected = {prefix + name for name in [executable, *files]}
    with (zipfile.ZipFile(path) if windows else tarfile.open(path, 'r:gz')) as archive:
        names = archive.namelist() if windows else archive.getnames()
        if set(names) != expected or len(names) != len(expected):
            difference = sorted(expected.symmetric_difference(names)) or 'duplicate entries'
            raise SystemExit(f'{path}: unexpected archive contents: {difference}')
        if not windows:
            for member in archive.getmembers():
                if not member.isfile():
                    raise SystemExit(f'{path}: {member.name} is not a regular file')
            if not archive.getmember(prefix + executable).mode & 0o111:
                raise SystemExit(f'{path}: missing executable permission')

        def read(name):
            if windows:
                return archive.read(prefix + name)
            with archive.extractfile(prefix + name) as stream:
                return stream.read()

        description = subprocess.check_output(['file', '-b', '-'], input=read(executable)).decode().strip()
        if not all(token in description for token in FORMATS[platform]):
            raise SystemExit(f'{path}: wrong executable for {platform}: {description}')
        for name, source in files.items():
            data = read(name)
            # Git on Windows checks out the instructions with CRLF line endings.
            if name == 'README.md':
                data = data.replace(b'\r\n', b'\n')
            if data != source.read_bytes():
                raise SystemExit(f'{path}: {name} differs from {source}')
        print(f'{path}: {description}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path)
    parser.add_argument('--tag', required=True)
    parser.add_argument('--platform', choices=FORMATS, help='Check a single platform in isolation')
    args = parser.parse_args()
    targets = json.loads((ROOT / 'scripts/desktop-targets.json').read_text())
    platforms = {entry['platform'] for entry in targets}
    if platforms != FORMATS.keys() or len(targets) != len(platforms):
        parser.error('Expected exactly one matrix entry for each supported executable format')
    if len({entry['target'] for entry in targets}) != len(targets):
        parser.error('Duplicate Rust target in desktop matrix')
    archives = {}
    for platform in platforms:
        if args.platform and args.platform != platform:
            continue
        suffix = 'zip' if platform.startswith('windows-') else 'tar.gz'
        archives[f'Seppong-{args.tag}-{platform}.{suffix}'] = platform
    actual = {path.name for path in args.directory.iterdir()}
    if actual != archives.keys():
        parser.error(f'Archive set differs: {sorted(actual ^ archives.keys())}')
    tracked = subprocess.check_output(['git', 'ls-files', '-z', '--', 'assets/'], cwd=ROOT)
    files = {path: ROOT / path for path in tracked.decode().split('\0') if path}
    files['README.md'] = ROOT / 'docs/play-desktop.md'
    for name, platform in archives.items():
        verify_archive(args.directory / name, platform, files)


if __name__ == '__main__':
    main()
