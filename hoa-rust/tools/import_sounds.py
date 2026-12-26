#!/usr/bin/env python3
"""Turns raw sound files into the ones the game reads (change 21).

    python3 -I tools/import_sounds.py <plan.json> <folder with the raw files> <out folder>

The bought files stay out of this repo: the out folder is hoa-audio/ (see
build.rs). plan.json, kept beside the results, says which raw file becomes
which sound:

    {"sword_hit":  {"src": "swing.ogg", "from": 0.1, "to": 0.9},
     "sword_hit_2": {"src": "other.ogg"},
     "music_menu": {"src": "tavern.ogg", "from": 0.4, "to": 82.0}}

Optional: "from"/"to" (seconds), "fade" (fade-out, seconds), "gain" (dB on top).
Music goes round and round, and its file name ends in how often, in
milliseconds (music_menu-61714.mp3). Say how the raw file joins up:
    "loop": 2.0      a loop someone faded out over its last 2 s: the fade is undone
    "overlap": 2.0   not a loop: the next round starts 2 s before the end
A sound is cut to start right on its first audible moment, so it lands with
the picture, then levelled so all sounds are about as loud as each other; the
mix itself is in src/audio.rs. Everything becomes MP3, which every browser
reads. Needs ffmpeg and numpy.
"""
import json
import subprocess
import sys
from pathlib import Path

import numpy as np

RATE = 44100
SOUND_DB, MUSIC_DB, PEAK_DB = -17.0, -19.0, -1.5
MAX_SOUND = 6.0


def read(path, ch):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-f", "f32le", "-ac", str(ch), "-ar", str(RATE), "-"],
                         check=True, capture_output=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, ch).copy()


def loudest(x, secs):
    """The loudest stretch of `secs`, in dB."""
    n = max(1, int(secs * RATE))
    p = np.concatenate([[0], np.cumsum((x ** 2).mean(axis=1), dtype=np.float64)])
    w = (p[n:] - p[:-n]) / n if len(p) > n else np.array([p[-1] / n])
    return 10 * np.log10(max(w.max(), 1e-12))


def level(x, target, secs, extra=0.0):
    g = target - loudest(x, secs) + extra
    x = x * 10 ** (g / 20)
    top = 10 ** (PEAK_DB / 20)
    peak = np.abs(x).max()
    if peak > top:
        # Round off up to 6 dB of a sharp peak, then turn the rest down.
        x = x / max(1.0, peak / (top * 2))
        x = np.where(np.abs(x) > top * 0.6, np.sign(x) * top * (0.6 + 0.4 * np.tanh((np.abs(x) / top - 0.6) / 0.4)), x)
    return x


def fade(x, secs, end):
    n = min(int(secs * RATE), len(x))
    if n:
        r = np.linspace(0, 1, n)[:, None]
        if end:
            x[-n:] *= r[::-1]
        else:
            x[:n] *= r


def main():
    plan_path, src, out = map(Path, sys.argv[1:4])
    plan = json.loads(plan_path.read_text())
    out.mkdir(parents=True, exist_ok=True)
    total = 0
    for name, p in sorted(plan.items()):
        music = name.startswith("music_")
        x = read(src / p["src"], 2 if music else 1)
        x = x[int(p.get("from", 0) * RATE):int(p["to"] * RATE) if "to" in p else None]
        stem = name
        if music:
            around = len(x) - int(p.get("overlap", 0) * RATE)
            if "loop" in p:
                n = int(p["loop"] * RATE)
                x[-n:] /= np.maximum(np.linspace(1, 0, n), 0.08)[:, None]
                # 40 ms of the start again, for the join to cross over.
                x = np.concatenate([x, x[:int(0.04 * RATE)]])
            stem = f"{name}-{around * 1000 // RATE}"
            x = level(x, MUSIC_DB, 10.0, p.get("gain", 0))
        else:
            quiet = np.abs(x).max() * 10 ** (-34 / 20)
            on = np.flatnonzero(np.abs(x).max(axis=1) > quiet)
            x = x[max(0, on[0] - 60):on[-1] + 400][:int(MAX_SOUND * RATE)]
            x = level(x, SOUND_DB, 0.12, p.get("gain", 0))
            fade(x, 0.0015, False)
            fade(x, p.get("fade", min(0.08, len(x) / RATE / 4)), True)
        f = out / f"{stem}.mp3"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ac", str(x.shape[1]), "-ar", str(RATE), "-i", "-",
                        "-map_metadata", "-1", "-c:a", "libmp3lame", "-b:a", "96k" if music else "80k", str(f)],
                       input=x.astype("<f4").tobytes(), check=True)
        total += f.stat().st_size
        print(f"{f.name:28} {len(x) / RATE:6.2f} s  {f.stat().st_size / 1024:7.1f} KB  from {p['src']}")
    print(f"{total / 1e6:.2f} MB in all")


main()
