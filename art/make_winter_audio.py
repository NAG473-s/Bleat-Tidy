"""Render the minor-key winter reprise and four close-up winter effects."""

import numpy as np

from make_alm_audio import edge, place, times, write
from make_coast_audio import surf_noise
from make_music import HARMONY, RATE, THEME, VOICES, chime, pluck


def minor(note):
    # The original is in D. Lower the third, sixth and seventh for natural minor.
    return note - int(note % 12 in (6, 11, 1))


def music(rng):
    pulse = 0.535
    track = np.zeros(round(RATE * len(HARMONY) * 6 * pulse))
    for bar, (chord, phrase) in enumerate(zip(HARMONY, THEME, strict=True)):
        start = bar * 6 * pulse
        root, *strings = map(minor, VOICES[chord])
        place(track, start + 0.018, pluck(root, rng, True), 0.19)
        for beat, degree in [(1, 0), (2, 1), (3, 2), (4, 1)]:
            if bar % 4 == 3 and beat > 2:
                continue
            place(
                track,
                start + beat * pulse + 0.035,
                pluck(strings[degree], rng),
                0.103 if beat == 3 else 0.067,
            )
        for beat, note in phrase:
            when = start + beat * pulse + 0.021
            voice = chime(minor(note) + 12)
            place(track, when, voice, 0.146)
            place(track, when + 0.021, pluck(minor(note), rng), 0.061)
            place(track, when + 0.198, voice, 0.018)
    # Room reflections wrap across the last bar into the opening.
    write("music_winter", track + 0.076 * np.roll(track, round(0.279 * RATE)), 0.66)


def effects(rng):
    t = times(0.40)
    strokes = 0.83 * np.exp(-(((t - 0.086) / 0.048) ** 2)) + 0.62 * np.exp(-(((t - 0.225) / 0.059) ** 2))
    scrape = surf_noise(t, 320, 3500, rng) * strokes + 0.39 * surf_noise(t, 75, 470, rng) * strokes
    write("snow_scrape", scrape * edge(t, 0.015, 0.05), 0.66)
    t = times(2.40)
    phase = 2 * np.pi * t / 2.40
    slide = (0.63 + 0.13 * np.sin(phase * 3)) * surf_noise(t, 660, 3900, rng)
    slide += 0.103 * np.sin(phase * 1410 + 0.86 * np.sin(phase * 4)) + 0.09 * surf_noise(t, 180, 850, rng)
    write("ice_slide", slide, 0.51)
    t = times(2.0)
    wind = np.sin(np.pi * t / 2) ** 1.85
    dust = np.zeros_like(t)
    for when in rng.uniform(0.12, 1.90, 67):
        grain = times(0.029)
        place(
            dust,
            when,
            rng.normal(size=len(grain)) * np.exp(-grain * 190) * edge(grain, 0.002, 0.006),
            rng.uniform(0.04, 0.16),
        )
    write(
        "snowfall",
        wind * (0.30 * surf_noise(t, 40, 550, rng) + 0.077 * surf_noise(t, 650, 5100, rng) + dust),
        0.55,
    )
    t = times(0.80)
    weight = (0.42 + 0.59 * np.sin(t * 13 + 0.4) ** 2) * np.sin(np.pi * t / 0.80) ** 1.4
    crunch = surf_noise(t, 42, 390, rng) + 0.23 * surf_noise(t, 290, 2150, rng)
    write("snowball", weight * crunch, 0.70)


if __name__ == "__main__":
    rng = np.random.default_rng(44031)
    music(rng)
    effects(rng)
