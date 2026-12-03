"""Render the two seamless arrangements of the original 6/8 garden tune (NumPy and SciPy)."""

from pathlib import Path

import numpy as np
from scipy import signal
from scipy.io import wavfile

RATE = 22050
PULSE = 0.42
BAR = 6 * PULSE
BARS = 32
LENGTH = round(RATE * BAR * BARS)
DEST = Path(__file__).resolve().parents[1] / "assets" / "audio"

# Bass and upper voicings in D major. The middle eight wander through B minor and E minor.
VOICES = {
    "D": (50, 62, 66, 69, 73),
    "A": (45, 61, 64, 69, 71),
    "G": (43, 62, 67, 71, 74),
    "Bm": (47, 62, 66, 71, 73),
    "Em": (40, 62, 64, 67, 71),
    "F#m": (42, 61, 66, 69, 73),
    "D/F#": (42, 62, 66, 69, 74),
    "Asus": (45, 62, 64, 69, 74),
}
HARMONY = (
    "D D/F# G A Bm G Asus A D D/F# G A Bm Em A D Bm F#m G D/F# Em Bm G A D D/F# G A Bm Em Asus A"
).split()
# Each phrase is written as eighth-note offsets and pitches. Space between answers is intentional.
THEME = [
    [(0, 69), (2, 71), (3, 74)],
    [(1, 73), (3, 69)],
    [(0, 67), (2, 69), (3, 71)],
    [(0, 69)],
    [(0, 66), (2, 69), (3, 71), (5, 69)],
    [(0, 67), (3, 62)],
    [(1, 64), (3, 69)],
    [(2, 73)],
    [(0, 74), (2, 76), (3, 78)],
    [(0, 76), (3, 73)],
    [(0, 74), (2, 71), (4, 67)],
    [(1, 69), (3, 73)],
    [(0, 71), (3, 66)],
    [(0, 67), (2, 66), (3, 64)],
    [(1, 64), (3, 61)],
    [(0, 62)],
    [(1, 66), (3, 71)],
    [(0, 73), (3, 69)],
    [(0, 71), (3, 74)],
    [(0, 73), (4, 69)],
    [(0, 67), (2, 69), (3, 71)],
    [(1, 69), (3, 66)],
    [(0, 67), (3, 62)],
    [(0, 64), (3, 73)],
    [(0, 74), (2, 71), (3, 69)],
    [(1, 66), (3, 69)],
    [(0, 67), (2, 69), (3, 71)],
    [(0, 73), (3, 69)],
    [(0, 71), (3, 66)],
    [(0, 67), (2, 66), (3, 64)],
    [(0, 62), (3, 64)],
    [(0, 61), (3, 64)],
]


def hz(note):
    return 440 * 2 ** ((note - 69) / 12)


def pluck(note, rng, bass=False):
    """Excite a damped delay line, then colour the string with the wooden body's resonance."""
    f = hz(note)
    period = RATE / f
    delay = int(period)
    fraction = period - delay
    duration = 2.25 if bass else 1.70
    impulse = np.zeros(round(RATE * duration))
    noise = rng.normal(size=delay)
    # Plucking nearer the neck attenuates the upper partials.
    shape = np.sin(np.linspace(0, np.pi, delay))
    impulse[:delay] = signal.lfilter([0.24, 0.52, 0.24], [1], noise) * shape
    impulse[:delay] -= np.mean(impulse[:delay])
    taps = np.zeros(delay + 3)
    taps[0] = 1
    damping = 0.995 if bass else 0.984
    # Linear fractional delay and a symmetric low-pass loss at each reflection.
    weights = np.convolve([1 - fraction, fraction], [0.18, 0.64, 0.18]) * damping
    taps[delay - 1 : delay + 3] -= weights
    voice = signal.lfilter([1], taps, impulse)
    t = np.arange(len(voice)) / RATE
    voice += 0.47 * np.sin(2 * np.pi * f * t) * np.exp(-t * (2.5 if bass else 4.8))
    voice *= np.minimum(1, t / 0.011) * np.exp(-t * (1.55 if bass else 2.1))
    voice *= np.minimum(1, (duration - t) / 0.10)
    return voice / max(0.1, np.max(np.abs(voice)))


def bowed(note, duration):
    t = np.arange(round(duration * RATE)) / RATE
    phase = 2 * np.pi * hz(note) * t + 0.075 * np.sin(2 * np.pi * 4.6 * t)
    env = np.sin(np.pi * t / duration) ** 1.45
    return env * (
        np.sin(phase)
        + 0.28 * np.sin(2 * phase + 0.3)
        + 0.17 * np.sin(3 * phase)
        + 0.09 * np.sin(4 * phase + 0.5)
    )


def chime(note):
    t = np.arange(round(RATE * 2.4)) / RATE
    f = hz(note)
    voice = sum(
        g * np.sin(2 * np.pi * f * m * t) * np.exp(-t * d)
        for m, g, d in [(1, 0.8, 2.1), (2.71, 0.19, 4.4), (4.13, 0.14, 5.6), (5.43, 0.05, 8.0)]
    )
    return voice * np.minimum(1, t / 0.009) * np.minimum(1, (2.4 - t) / 0.16)


def lay(track, when, voice, gain):
    start = round(when * RATE) % LENGTH
    count = min(len(voice), LENGTH - start)
    track[start : start + count] += gain * voice[:count]
    track[: len(voice) - count] += gain * voice[count:]


def render():
    rng = np.random.default_rng(814)
    strings, bass, tune, bells, pad = np.zeros((5, LENGTH), dtype=np.float64)
    for bar, chord in enumerate(HARMONY):
        root, *upper = VOICES[chord]
        start = bar * BAR
        lay(bass, start + 0.024, pluck(root, rng, True), 0.17)
        if bar % 4 != 3:
            lay(bass, start + 3 * PULSE + 0.04, pluck(root + 7, rng, True), 0.094)
        for i, k in enumerate([0, 2, 1, 1, 3, 2]):
            if i == 5 and bar % 4 == 3:
                continue
            lay(
                strings,
                start + i * PULSE + rng.uniform(0.012, 0.036),
                pluck(upper[k], rng),
                [0.16, 0.11, 0.09, 0.13, 0.115, 0.086][i],
            )
        for off, note in THEME[bar]:
            lay(tune, start + off * PULSE + 0.044, pluck(note, rng), 0.245)
        if bar % 4 in (0, 2):
            off, note = THEME[bar][-1]
            lay(bells, start + off * PULSE + 0.07, chime(note + 12), 0.048)
        lay(pad, start - 0.13, bowed(root + 12, BAR + 0.42), 0.038)
        if 16 <= bar < 24:
            lay(pad, start + 0.08, bowed(upper[1], BAR + 0.18), 0.022)
    mixes = [
        ("music", strings + bass + tune + bells + pad),
        ("music_menu", 0.39 * strings + 0.57 * bass + 0.60 * tune + 0.93 * pad),
    ]
    for name, mix in mixes:
        # Circular early reflections preserve the same room and beat across the loop boundary.
        mix = mix + 0.12 * np.roll(mix, round(0.063 * RATE)) + 0.065 * np.roll(mix, round(0.177 * RATE))
        wavfile.write(
            DEST / (name + ".wav"), RATE, np.rint(np.clip(mix * 0.66, -1, 1) * 32767).astype("<i2")
        )


if __name__ == "__main__":
    render()
