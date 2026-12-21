"""Shared paths and encoding for the standalone audio generators."""
import os
from pathlib import Path
import subprocess

from scipy.io import wavfile

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = Path(os.environ.get('SEPPONG_AUDIO_DIR') or ROOT / 'output/audio').resolve()
if OUTPUT.is_relative_to(ROOT / 'assets') or OUTPUT.is_relative_to(ROOT / 'scripts'):
    raise ValueError('Choose an output directory outside assets/ and scripts/')
OUTPUT.mkdir(parents=True, exist_ok=True)


def read(name):
    return wavfile.read(OUTPUT / name)


def write(name, rate, samples):
    wav = OUTPUT / name
    wavfile.write(wav, rate, samples)
    subprocess.run([
        'ffmpeg', '-loglevel', 'error', '-y', '-i', wav, '-c:a', 'libvorbis',
        '-q:a', '7', '-page_duration', '50000' if len(samples) < rate else '1000000',
        wav.with_suffix('.ogg'),
    ], check=True)
