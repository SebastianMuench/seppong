# Regenerate Seppong audio

Use Python 3.10+ with NumPy and SciPy, plus FFmpeg with the `libvorbis` encoder on `PATH`. From the repository root, render the full collection with these commands.

```sh
python3 -m venv target/audio-venv
target/audio-venv/bin/python -m pip install numpy scipy
target/audio-venv/bin/python scripts/audio/generate.py
```

The default destination is `output/audio/` under the repository root, independent of the working directory. Generated files with matching names are replaced. Use `--output` for a separate render or set `SEPPONG_AUDIO_DIR` for any individual script. Relative overrides resolve from the current working directory.

```sh
target/audio-venv/bin/python scripts/audio/generate.py --output output/audition
SEPPONG_AUDIO_DIR=output/audition target/audio-venv/bin/python scripts/audio/wall_blip.py
```

Each generator writes a WAV and a Vorbis OGG. `generate.py` runs `menu.py` before `arcade_preview.py` and runs `finish.py` last. The final step validates the encoded selection, writes a cue sheet, and bundles 23 clips and the cue sheet in `seppong-audio.zip`. The audition reel and alternate takes stay outside the archive.

The scripts cover a subset of the shipped soundtrack. For example, the generated PartyBox pulse is a preview, while the game uses separate left and right clips. Review individual renders before copying any into `assets/audio/`. Regeneration leaves the game's assets untouched.
