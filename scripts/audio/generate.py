"""Render the audio collection from scratch, including its preview and ZIP."""
import argparse
import os
from pathlib import Path
import subprocess
import sys

# arcade_preview reads menu's cap-hop.wav. finish consumes the other renders.
GENERATORS = (
    'menu', 'arcade_preview', 'sunny', 'boogie', 'parade', 'after_dark',
    'victory', 'last_drop', 'brick_pop', 'cap_whistle', 'fountain_fizz',
    'paddle_clink', 'pickup_spark', 'stone_break', 'stone_split', 'wall_blip',
    'finish',
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, help='Override the default output/audio directory')
    args = parser.parse_args()
    if args.output:
        os.environ['SEPPONG_AUDIO_DIR'] = str(args.output.resolve())
    from audio_files import OUTPUT

    for name in GENERATORS:
        print(f'Rendering {name}', flush=True)
        subprocess.run([sys.executable, Path(__file__).with_name(name + '.py')], check=True)
    print(OUTPUT / 'seppong-audio.zip')


if __name__ == '__main__':
    main()
