"""Perform the coast's accordion and guitar tune and synthesize the sounds of the tidal shore."""

import numpy as np
from make_alm_audio import accordion, edge, place, times, write
from make_music import RATE, pluck

BEAT = 60 / 88
# A two-beat hauling rhythm. The answering phrase comes back in the lower register.
CHORDS = [
    (50, 57, 62, 66),
    (43, 55, 59, 62),
    (50, 57, 62, 66),
    (45, 57, 61, 64),
    (47, 54, 59, 62),
    (43, 55, 59, 62),
    (45, 57, 61, 64),
    (50, 57, 62, 66),
]
THEME = [
    [(0, 62, 1.35), (1.5, 66, 0.48), (2, 69, 0.85), (3, 66, 0.8)],
    [(0, 67, 1.45), (1.5, 64, 0.45), (2, 62, 1.8)],
    [(0, 66, 0.9), (1, 69, 0.7), (2, 71, 0.75), (3, 69, 0.85)],
    [(0, 64, 1.7), (2, 61, 0.9), (3, 64, 0.8)],
    [(0, 66, 0.85), (1, 67, 0.4), (1.5, 69, 0.45), (2, 71, 1.7)],
    [(0, 67, 1.45), (1.5, 64, 0.43), (2, 62, 1.4)],
    [(0, 64, 0.88), (1, 61, 0.9), (2, 57, 1.45)],
    [(0, 62, 2.1), (2.6, 57, 1.05)],
]


def music(rng):
    bars = 24
    track = np.zeros(round(bars * 4 * BEAT * RATE))
    for bar in range(bars):
        part = bar % 8
        root, *chord = CHORDS[part]
        start = bar * 4 * BEAT
        for beat, note in [(0, root), (2, root - 5 if part in (1, 5) else root + 7)]:
            place(track, start + beat * BEAT, pluck(note, rng, True), 0.22)
        for beat in (0.65, 1.33, 2.67, 3.35):
            strings = chord if beat < 2 else chord[::-1]
            for i, note in enumerate(strings):
                place(
                    track,
                    start + beat * BEAT + i * 0.027,
                    pluck(note, rng),
                    0.069 if i < 2 else 0.082,
                )
        for beat, note, hold in THEME[part]:
            if 8 <= bar < 16 and beat >= 2:
                note -= 5 if part % 2 else 3
            length = hold * BEAT
            voice = accordion(note, length, bar * 0.54)
            place(track, start + beat * BEAT + 0.023, voice, 0.15)
            if bar >= 16 and hold > 1.3:
                place(
                    track,
                    start + (beat + 0.18) * BEAT,
                    accordion(chord[0], length * 0.82, bar),
                    0.045,
                )
    write(
        "music_kueste",
        track
        + 0.075 * np.roll(track, round(0.16 * RATE))
        + 0.041 * np.roll(track, round(0.29 * RATE)),
        0.75,
    )


def surf_noise(t, lo, hi, rng):
    # Periodic noise avoids a transient at the seam of an ambience loop.
    f = np.fft.rfftfreq(len(t), 1 / RATE)
    weight = (1 - np.exp(-((f / lo) ** 2))) * np.exp(-((f / hi) ** 2))
    band = np.fft.irfft(np.fft.rfft(rng.standard_normal(len(t))) * weight, n=len(t))
    return band / max(1e-8, np.std(band))


def effects(rng):
    t = times(18)
    phase = 2 * np.pi * t / 18
    swell = (0.5 + 0.5 * np.cos(phase * 3 + 0.92 * np.sin(phase * 2))) ** 2
    surf = surf_noise(t, 38, 370, rng) * (0.18 + 0.34 * swell) + surf_noise(
        t, 630, 3600, rng
    ) * (0.032 + 0.15 * swell**2)
    write("waves", np.tanh(surf * 0.92), 0.69)
    t = times(4.5)
    pool = surf_noise(t, 70, 410, rng) * 0.055
    for _ in range(49):
        dur = rng.uniform(0.065, 0.19)
        bt = times(dur)
        f = rng.uniform(145, 490)
        bubble = (
            np.sin(2 * np.pi * f * (bt + 2.6 * bt**2))
            * np.exp(-bt * 22)
            * edge(bt, 0.008, 0.02)
        )
        place(pool, rng.uniform(0, 4.5), bubble, rng.uniform(0.035, 0.18))
    write("tide", pool, 0.60)
    t = times(1.05)
    call = np.zeros_like(t)
    for start, length, base in [
        (0.04, 0.39, 970),
        (0.55, 0.28, 1110),
        (0.84, 0.16, 980),
    ]:
        bt = times(length)
        q = bt / length
        f = base + 470 * np.sin(q * np.pi) - 330 * q + 34 * np.sin(bt * 2 * np.pi * 19)
        phase = np.cumsum(f) * 2 * np.pi / RATE
        voice = (
            np.sin(phase) + 0.35 * np.sin(2 * phase) + 0.17 * np.sin(3 * phase)
        ) * np.sin(q * np.pi) ** 1.1
        place(call, start, voice, 0.29 if start > 0.5 else 0.41)
    write("gulls", call, 0.62)
    t = times(2.4)
    friction = (0.53 + 0.47 * np.sin(2 * np.pi * (3.4 * t + 1.6 * t * t))) ** 4
    groan = (
        (
            np.sin(2 * np.pi * (105 * t + 21 * t * t))
            + 0.34 * np.sin(2 * np.pi * (216 * t + 26 * t * t))
        )
        * friction
        * np.exp(-2.2 * t)
    )
    water = surf_noise(t, 95, 1600, rng) * np.sin(np.pi * t / 2.4) ** 1.6
    write("sluice", (groan * 0.75 + 0.29 * water) * edge(t, 0.026, 0.29), 0.72)


if __name__ == "__main__":
    gen = np.random.default_rng(3871)
    music(gen)
    effects(gen)
