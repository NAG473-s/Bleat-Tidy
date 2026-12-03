"""Writes assets/audio/music.wav: a quiet garden tune that loops without a seam.

    python art/make_music.py

A placeholder made from plain sine tones until real music arrives (ordered in zeichnen.md).
Only the standard library is used. The tune is the same every run.
"""

import math
import random
import struct
import wave
from pathlib import Path

RATE = 22050
BPM = 84
BEAT = 60 / BPM
BARS = 16
LENGTH = int(BARS * 4 * BEAT * RATE)

# C major, gently: C - Am - F - G, twice per eight bars.
CHORDS = [
    [48, 52, 55, 60],  # C
    [45, 52, 57, 60],  # Am
    [41, 48, 53, 57],  # F
    [43, 50, 55, 59],  # G
]
PENTATONIC = [60, 62, 64, 67, 69, 72, 74, 76]

mix = [0.0] * LENGTH


def freq(note):
    return 440.0 * 2 ** ((note - 69) / 12)


def add(start, seconds, voice):
    """Adds a sound into the loop; whatever runs past the end wraps to the start."""
    first = int(start * RATE)
    for i in range(int(seconds * RATE)):
        mix[(first + i) % LENGTH] += voice(i / RATE)


def pad(note, seconds, level):
    f = freq(note)

    def voice(t):
        swell = min(t / 0.8, 1.0) * min((seconds - t) / 1.2, 1.0)
        tone = math.sin(2 * math.pi * f * t) + 0.5 * math.sin(2 * math.pi * f * 1.003 * t)
        return level * max(swell, 0.0) * tone

    return voice


def pluck(note, level):
    f = freq(note)

    def voice(t):
        decay = math.exp(-t * 4.5)
        tone = math.sin(2 * math.pi * f * t) + 0.3 * math.sin(4 * math.pi * f * t)
        return level * decay * min(t / 0.004, 1.0) * tone

    return voice


def shaker(level, rng):
    def voice(t):
        return level * math.exp(-t * 60) * (rng.random() * 2 - 1)

    return voice


rng = random.Random(7)
bar = 4 * BEAT
for b in range(BARS):
    chord = CHORDS[b % 4]
    for note in chord:
        add(b * bar, bar + 1.0, pad(note, bar + 1.0, 0.035))
    # A soft bass on the first and third beat.
    for beat in (0, 2):
        add(b * bar + beat * BEAT, 1.2, pluck(chord[0] - 12, 0.12))
    # The tune: a few pentatonic notes per bar, more in the second half of the loop.
    steps = rng.sample(range(8), 3 if b < 8 else 5)
    for step in sorted(steps):
        note = rng.choice(PENTATONIC)
        if note % 12 not in [n % 12 for n in chord] and rng.random() < 0.5:
            note = chord[-1] + 12
        add(b * bar + step * BEAT / 2, 1.5, pluck(note, 0.09))
    for step in range(8):
        if step % 2 == 1:
            add(b * bar + step * BEAT / 2, 0.08, shaker(0.02, rng))

peak = max(abs(s) for s in mix) or 1.0
target = Path(__file__).resolve().parent.parent / "assets" / "audio" / "music.wav"
with wave.open(str(target), "wb") as out:
    out.setnchannels(1)
    out.setsampwidth(2)
    out.setframerate(RATE)
    out.writeframes(b"".join(struct.pack("<h", int(s / peak * 0.8 * 32767)) for s in mix))
print(f"Wrote {target}, {LENGTH / RATE:.1f} s")
