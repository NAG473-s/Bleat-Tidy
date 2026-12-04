"""Perform the alpine waltz and synthesize the six alpine sounds (NumPy and SciPy)."""

from pathlib import Path

import numpy as np
from make_music import RATE, hz, pluck
from scipy.io import wavfile

DEST = Path(__file__).resolve().parents[1] / "assets" / "audio"
BEAT = 60 / 76
HARMONY = [
    "G",
    "C",
    "G",
    "D",
    "Em",
    "C",
    "Am",
    "D",
    "G",
    "C",
    "Bm",
    "Em",
    "Am",
    "D",
    "G",
    "D",
    "Em",
    "Bm",
    "C",
    "G",
    "Am",
    "Em",
    "C",
    "D",
    "G",
    "C",
    "Em",
    "D",
    "C",
    "Am",
    "D",
    "G",
]
CHORDS = {
    "G": (43, 59, 62, 67),
    "C": (48, 60, 64, 67),
    "D": (50, 57, 62, 66),
    "Em": (40, 59, 64, 67),
    "Am": (45, 57, 60, 64),
    "Bm": (47, 59, 62, 66),
}
# Pairs of quarter-note offsets and melody pitches. Each pair of bars forms a call and reply.
MELODY = [
    [(0, 71), (1.5, 69), (2, 67)],
    [(0, 64), (2, 67)],
    [(0, 69), (1, 71), (2, 74)],
    [(0, 69)],
    [(0, 67), (1, 71), (2.5, 74)],
    [(0, 72), (1.5, 71)],
    [(0, 69), (2, 64)],
    [(1, 66), (2, 69)],
    [(0, 74), (1.5, 71), (2, 67)],
    [(0, 72), (2, 76)],
    [(0, 74), (2, 71)],
    [(0, 67), (1.5, 64)],
    [(0, 69), (1, 72), (2, 71)],
    [(0, 69), (2, 66)],
    [(0, 67)],
    [(1.5, 62), (2, 66)],
    [(0, 67), (2, 71)],
    [(0, 66), (1.5, 69)],
    [(0, 64), (1, 67), (2, 72)],
    [(0, 71)],
    [(0, 72), (2, 69)],
    [(0, 67), (1.5, 64)],
    [(0, 64), (1, 67), (2.5, 69)],
    [(0, 66)],
    [(0, 71), (1, 74), (2, 79)],
    [(0, 76), (1.5, 72)],
    [(0, 74), (2, 71)],
    [(0, 69), (2, 66)],
    [(0, 67), (1, 64), (2, 67)],
    [(0, 69), (2, 64)],
    [(0, 66), (1.5, 69), (2, 66)],
    [(0, 67)],
]


def times(duration):
    return np.arange(round(RATE * duration)) / RATE


def edge(t, attack, release):
    return np.minimum(1, t / attack) * np.minimum(1, (len(t) / RATE - t) / release)


def place(track, seconds, note, gain=1):
    start = round(seconds * RATE) % len(track)
    end = min(len(note), len(track) - start)
    track[start : start + end] += gain * note[:end]
    if end < len(note):
        track[: len(note) - end] += gain * note[end:]


def hammered(note):
    t = times(2.45)
    f = hz(note)
    tone = np.zeros(len(t))
    for detune, weight in [(1, 0.56), (1.0019, 0.28), (0.9983, 0.16)]:
        for k, g in enumerate([1, 0.38, 0.20, 0.14, 0.077, 0.041], 1):
            tone += (
                weight
                * g
                * np.sin(2 * np.pi * f * k * (1 + 0.00017 * k * k) * detune * t)
                * np.exp(-t * (1.9 + 0.68 * k))
            )
    return tone * edge(t, 0.007, 0.16)


def accordion(note, dur, phase):
    t = times(dur)
    omega = 2 * np.pi * hz(note) * t
    voice = np.zeros(len(t))
    for k, g in enumerate([1, 0.30, 0.24, 0.14, 0.082, 0.054, 0.03], 1):
        voice += g * (0.72 * np.sin(omega * k) + 0.28 * np.sin(omega * k * 1.0016 + 0.18))
    return voice * np.sin(np.pi * t / dur) ** 0.82 * (0.91 + 0.09 * np.sin(2 * np.pi * 2.7 * t + phase))


def write(name, voice, peak=0.76):
    voice = voice - np.mean(voice)
    voice *= peak / max(0.001, np.max(np.abs(voice)))
    wavfile.write(DEST / (name + ".wav"), RATE, np.rint(voice * 32767).astype("<i2"))


def music(rng):
    track = np.zeros(round(len(HARMONY) * 3 * BEAT * RATE))
    for i, (chord, phrase) in enumerate(zip(HARMONY, MELODY, strict=True)):
        start = i * 3 * BEAT
        root, *upper = CHORDS[chord]
        quiet = 0.77 if 16 <= i < 24 else 1
        place(track, start + 0.014, pluck(root, rng, True), 0.205)
        for j, k in enumerate([0, 2, 1, 2]):
            if i % 4 == 3 and j >= 2:
                continue
            place(
                track,
                start + [0.77, 1.05, 1.91, 2.52][j] * BEAT + rng.uniform(0.005, 0.022),
                pluck(upper[k], rng),
                [0.082, 0.107, 0.099, 0.063][j],
            )
        for j, (offset, note) in enumerate(phrase):
            place(
                track, start + offset * BEAT + 0.024, hammered(note), (0.222 if j == 0 else 0.172) * quiet
            )
            if i in (3, 7, 11, 15, 19, 23, 27, 30) and j == 0:
                place(track, start + (offset + 0.48) * BEAT, hammered(note), 0.061)
        # A gentle bellows counter-line sustains into the next bar and answers the dulcimer.
        for k, note in enumerate([upper[0], upper[1]]):
            place(
                track,
                start + (1.05 + 0.14 * k) * BEAT,
                accordion(note, 1.60 * BEAT, i * 0.5),
                (0.048 if k == 0 else 0.033) * quiet,
            )
        if i % 4 == 2:
            place(track, start + 2.42 * BEAT, pluck(root + 7, rng, True), 0.081)
    mix = track.copy()
    for delay, gain in [(0.041, 0.115), (0.074, 0.073), (0.131, 0.048), (0.213, 0.030), (0.337, 0.023)]:
        mix += gain * np.roll(track, round(delay * RATE))
    write("music_alm", mix, 0.64)


def noise_band(t, lo, hi, rng):
    """A circular band-limited noise buffer has no filter start-up transient at its loop point."""
    f = np.fft.rfftfreq(len(t), 1 / RATE)
    s = np.fft.rfft(rng.normal(size=len(t)))
    response = (1 - np.exp(-((f / lo) ** 4))) * np.exp(-((f / hi) ** 2.7))
    s *= response
    s[0] = 0
    v = np.fft.irfft(s, n=len(t))
    return v / max(0.0001, np.std(v))


def bell_tone(f, duration, large=False):
    t = times(duration)
    voice = np.zeros(len(t))
    for ratio, g, decay in [
        (1, 0.85, 1.32),
        (1.49, 0.18, 2.14),
        (2.38, 0.46, 2.28),
        (3.17, 0.23, 3.8),
        (4.36, 0.13, 4.6),
        (5.4, 0.05, 6.1),
    ]:
        damping = decay * (0.83 if large else 1.24)
        voice += (
            g
            * np.exp(-damping * t)
            * (np.sin(2 * np.pi * f * ratio * t) + 0.21 * np.sin(2 * np.pi * f * ratio * 1.003 * t))
        )
    return voice * edge(t, 0.004, 0.19)


def effects(rng):
    t = times(11)
    stream = (0.34 * noise_band(t, 120, 670, rng) + 0.39 * noise_band(t, 840, 4050, rng)) * (
        0.90 + 0.10 * np.cos(2 * np.pi * 3 * t / 11)
    )
    for _ in range(84):
        bt = times(rng.uniform(0.048, 0.15))
        freq = rng.uniform(680, 1810)
        phase = 2 * np.pi * freq * (bt + 0.004 * (1 - np.exp(-bt * 70)))
        place(
            stream,
            rng.uniform(0, 11),
            np.sin(phase) * np.exp(-bt * 38) * edge(bt, 0.009, 0.023),
            rng.uniform(0.13, 0.41),
        )
    write("stream", stream, 0.51)
    t = times(17)
    distant = np.zeros(len(t))
    for origin, freq, interval in [(0.38, 318, 3.13), (2.4, 410, 4.51), (5.35, 254, 5.48)]:
        for moment in np.arange(origin, 17, interval):
            voice = bell_tone(freq * rng.uniform(0.987, 1.014), 2.3)
            level = rng.uniform(0.25, 0.55)
            place(distant, moment + rng.uniform(-0.15, 0.15), voice, level)
            place(distant, moment + 0.28, voice, level * 0.18)
    write("cowbells", distant + 0.108 * np.roll(distant, round(0.34 * RATE)), 0.43)
    t = times(1.71)
    freq = np.interp(t, [0, 0.15, 0.37, 0.71, 1.12, 1.46, 1.71], [83, 101, 132, 125, 107, 82, 66]) * (
        1 + 0.009 * np.sin(2 * np.pi * 5.2 * t)
    )
    phase = 2 * np.pi * np.cumsum(freq) / RATE
    voice = np.zeros(len(t))
    opening = np.sin(np.pi * t / 1.71) ** 0.85
    for k in range(1, 46):
        f = k * freq
        formant = (
            0.1
            + 0.93 * np.exp(-(((f - (245 + 232 * opening)) / 130) ** 2))
            + 0.43 * np.exp(-(((f - (590 + 139 * opening)) / 185) ** 2))
            + 0.19 * np.exp(-(((f - 1180) / 260) ** 2))
        )
        voice += np.sin(k * phase + 0.3 * np.sin(k)) * (1 / k**0.96) * formant
    voice += 0.042 * noise_band(t, 90, 620, rng)
    write("moo", voice * opening * edge(t, 0.07, 0.17), 0.79)
    t = times(8)
    gust = (0.5 - 0.5 * np.cos(2 * np.pi * t / 8)) ** 1.8
    wind = (
        0.47 * noise_band(t, 65, 520, rng)
        + 0.24 * noise_band(t, 540, 2360, rng) * (0.6 + 0.4 * np.cos(2 * np.pi * 3 * t / 8))
    ) * (0.11 + 0.89 * gust)
    reed = np.sin(2 * np.pi * 233 * t + 4.8 * np.sin(2 * np.pi * t / 8))
    write("foehn", wind + gust * 0.068 * reed, 0.66)
    ringing = np.zeros(len(times(4.5)))
    for sec, f, g in [(0.0, 362, 0.82), (0.52, 363, 0.58), (1.38, 362, 0.65)]:
        place(ringing, sec, bell_tone(f, 2.95, True), g)
    write("bell", ringing, 0.78)
    t = times(1.25)
    roll = (0.21 * noise_band(t, 38, 185, rng) + 0.24 * noise_band(t, 470, 2490, rng)) * (
        0.61 + 0.28 * np.cos(2 * np.pi * (2.5 * t + 1.15 * t * t))
    )
    for moment, gain in [(0.095, 0.68), (0.48, 0.46), (0.82, 0.32), (0.99, 0.16)]:
        bt = times(0.16)
        place(
            roll,
            moment,
            np.sin(2 * np.pi * (65 * bt + 0.64 * (1 - np.exp(-bt * 23))))
            * np.exp(-bt * 27)
            * edge(bt, 0.007, 0.035),
            gain,
        )
    write("hay_roll", roll * np.sin(np.pi * t / 1.25) ** 0.93 * edge(t, 0.03, 0.13), 0.71)


if __name__ == "__main__":
    music(np.random.default_rng(907))
    effects(np.random.default_rng(1133))
