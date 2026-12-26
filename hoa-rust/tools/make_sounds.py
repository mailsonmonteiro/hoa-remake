#!/usr/bin/env python3
"""Makes simple sounds from scratch, for moments no other file covers (change 21).

    python3 -I tools/make_sounds.py <out folder>

Free of anyone's rights: every one is computed here. Then run
tools/import_sounds.py on them like on any other raw file. Needs numpy.
"""
import sys
import wave
from pathlib import Path

import numpy as np

SR = 44100
rng = np.random.default_rng(21)


def t(s):
    return np.arange(int(s * SR)) / SR


def tone(f, s, shape="sine"):
    """`f`: one pitch, or (from, to) sliding."""
    x = t(s)
    f = np.full(len(x), f, float) if np.isscalar(f) else f[0] * (f[1] / f[0]) ** (x / s)
    p = 2 * np.pi * np.cumsum(f) / SR
    if shape == "sine":
        return np.sin(p)
    # Soft saw and brass: harmonics that stay below the hearing limit.
    n = {"saw": 14, "brass": 9, "bell": 0}[shape]
    if shape == "bell":
        return sum(a * np.sin(p * m) * np.exp(-x * d) for m, a, d in [(1, 1, 4), (2.76, .5, 7), (5.4, .25, 12), (8.9, .12, 18)])
    return sum(np.sin(p * k) / k ** (1.0 if shape == "saw" else 1.25) for k in range(1, n + 1) if f.max() * k < 16000) * 0.6


def noise(s, lo, hi):
    """Noise between two pitches, cut in the spectrum with soft edges."""
    n = int(s * SR)
    f = np.fft.rfftfreq(n, 1 / SR) + 1e-9
    w = 1 / (1 + (lo / f) ** 6) / (1 + (f / hi) ** 6)
    x = np.fft.irfft(np.fft.rfft(rng.normal(size=n)) * w, n)
    return x / np.abs(x).max()


def env(x, attack, decay):
    k = t(len(x) / SR + 0.01)[:len(x)]
    return x * np.minimum(1, k / attack) * np.exp(-np.maximum(0, k - attack) / decay)


def mix(*parts):
    """(sound, start in seconds, loudness) laid over each other."""
    out = np.zeros(max(int(a * SR) + len(x) for x, a, _ in parts))
    for x, a, v in parts:
        i = int(a * SR)
        out[i:i + len(x)] += x * v
    return out


def notes(seq, shape, attack, decay):
    return mix(*[(env(tone(f, s, shape), attack, decay * s), a, 1.0) for f, a, s in seq])


def room(x, s=0.5, wet=0.22):
    """A little echo, so the bells and horns don't sound like a phone."""
    tail = noise(s, 200, 6000) * np.exp(-t(s) * 7 / s * 0.9)
    n = len(x) + len(tail)
    y = np.fft.irfft(np.fft.rfft(x, n) * np.fft.rfft(tail, n), n)
    return mix((x, 0, 1.0), (y / np.abs(y).max() * np.abs(x).max(), 0.012, wet))


C, D, E, F, G, A, B = 261.63, 293.66, 329.63, 349.23, 392.0, 440.0, 493.88
growl = lambda f, s: tone(f, s, "saw") * (0.6 + 0.4 * np.sin(2 * np.pi * 27 * t(s))) + 0.35 * noise(s, 60, 500)

SOUNDS = {
    "arrow_hit": mix((env(tone((210, 95), .14), .001, .035), 0, 1), (env(noise(.05, 1200, 6000), .0005, .008), 0, .6)),
    "slam": mix((env(tone((120, 42), .45), .002, .12), 0, 1), (env(noise(.35, 60, 900), .001, .06), 0, .7)),
    "magic_cast": room(mix((env(tone((520, 1320), .3), .02, .1), 0, .6), (env(tone((784, 1980), .3), .02, .08), .02, .35),
                           (env(tone(2637, .35, "bell"), .002, .1), .1, .25), (env(noise(.3, 3000, 9000), .05, .07), 0, .15))),
    "fire": mix((env(noise(.55, 150, 1400), .05, .14), 0, 1), (env(noise(.4, 1500, 5000), .03, .08), .02, .35),
                (env(tone((150, 60), .3), .01, .09), .02, .5)),
    "curse": room(mix((env(tone((330, 165), .6, "saw"), .04, .2), 0, .4), (env(tone((349, 172), .6, "saw"), .04, .2), 0, .4),
                      (env(noise(.6, 300, 1500), .1, .15), 0, .25)), .7, .3),
    "thunder": mix((env(noise(.25, 700, 9000), .0008, .045), 0, 1), (env(noise(.2, 500, 7000), .001, .03), .07, .7),
                   (env(noise(1.7, 30, 220), .02, .5), .03, 1.1), (env(tone((95, 35), .6), .003, .2), 0, .8)),
    "slime_hit": mix((env(tone((340, 130), .13), .003, .04), 0, 1), (env(noise(.12, 250, 1500), .004, .03), 0, .55)),
    "slime_death": mix((env(tone((170, 620), .09), .004, .05), 0, .9), (env(noise(.16, 300, 2400), .002, .035), .06, .8),
                       (env(tone((500, 900), .05), .003, .02), .13, .4), (env(tone((420, 780), .05), .003, .02), .19, .3)),
    "boss_attack": mix((env(growl((95, 55), .7), .02, .2), 0, .6), (env(tone((110, 36), .6), .002, .18), .02, 1), (env(noise(.4, 80, 1200), .001, .07), .02, .6)),
    "boss_death": mix((env(growl((120, 32), 1.9), .03, .8), 0, .8), (env(noise(1.8, 40, 400), .05, .6), .1, .7),
                      (env(tone((100, 30), .9), .003, .3), .75, 1), (env(noise(.5, 80, 1500), .001, .1), .75, .6)),
    "hero_placed": room(mix((env(tone((160, 70), .2), .002, .05), 0, .9), (env(tone(G * 2, .5, "bell"), .002, .18), .02, .35), (env(tone(C * 4, .5, "bell"), .002, .18), .08, .3))),
    "hero_lost": room(notes([(A, 0, .3), (F, .16, .3), (D, .32, .6)], "brass", .015, .35), .6, .3),
    "card_discard": env(noise(.24, 900, 5000), .06, .05),
    "spell": room(mix(*[(env(tone(f, .6, "bell"), .002, .2), i * .06, .5) for i, f in enumerate([E * 2, A * 2, B * 2, E * 4])]), .7, .3),
    "level_up": room(mix(*[(env(tone(f, .5, "brass"), .006, .13), i * .075, .5) for i, f in enumerate([C * 2, E * 2, G * 2, C * 4])]), .6, .25),
    "wave_start": room(notes([(G / 2, 0, .32), (C, .26, .95)], "brass", .05, .6), .8, .3),
    "stage_clear": room(mix((notes([(C, 0, .2), (E, .15, .2), (G, .3, .2), (C * 2, .45, 1.3)], "brass", .02, .7), 0, .6),
                            (notes([(E, .45, 1.3), (G, .45, 1.3)], "brass", .03, .7), 0, .35)), .9, .3),
    "defeat": room(mix((notes([(A, 0, .55), (G, .45, .55), (F, .9, .55), (D, 1.35, 1.8)], "brass", .04, .6), 0, .6),
                       (notes([(D / 2, 0, 1.4), (A / 4, 1.35, 1.8)], "brass", .06, .7), 0, .6)), 1.1, .35),
    "victory": room(mix((notes([(G, 0, .18), (G, .17, .18), (G, .34, .18), (C * 2, .5, .6), (B, 1.05, .22), (C * 2, 1.25, .22), (D * 2, 1.45, .3), (E * 2, 1.7, 2.0)], "brass", .02, .75), 0, .6),
                        (notes([(E, .5, .6), (G, 1.05, .6), (G, 1.7, 2.0), (C * 2, 1.7, 2.0)], "brass", .03, .75), 0, .35),
                        (notes([(C / 2, .5, .6), (G / 2, 1.05, .6), (C / 2, 1.7, 2.0)], "brass", .03, .75), 0, .45)), 1.0, .3),
}

out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
for name, x in SOUNDS.items():
    x = (x / np.abs(x).max() * 0.9 * 32767).astype("<i2")
    with wave.open(str(out / f"{name}.wav"), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(x.tobytes())
print(f"{len(SOUNDS)} sounds")
