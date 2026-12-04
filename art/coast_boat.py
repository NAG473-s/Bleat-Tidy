"""The Hallig's shrimp trawler and the gulls that follow it out of the harbour."""

import math
from itertools import pairwise

from alm_landscape import poly
from coast_props import gull
from mesh_parts import TAU, Part


def trawler(group):
    p = Part(group, "Shrimp trawler | clinker hull, cabin and trawl booms")
    profiles = [
        (1.63, 0.40, 0.65),
        (1.38, 0.67, 0.55),
        (0.78, 0.76, 0.53),
        (-0.56, 0.73, 0.56),
        (-1.28, 0.55, 0.69),
        (-1.91, 0.068, 0.88),
    ]
    sides = (1, -1)
    for side in sides:
        for (y, r, h), (yy, rr, hh) in pairwise(profiles):
            a = [
                (side * r * w, y, h * s)
                for w, s in [
                    (0.42, -0.22),
                    (0.81, 0.12),
                    (0.94, 0.38),
                    (1, 0.72),
                    (1.01, 0.83),
                    (1.0, 1.0),
                ]
            ]
            b = [
                (side * rr * w, yy, hh * s)
                for w, s in [
                    (0.42, -0.22),
                    (0.81, 0.12),
                    (0.94, 0.38),
                    (1, 0.72),
                    (1.01, 0.83),
                    (1.0, 1.0),
                ]
            ]
            for j, col in enumerate(("9c6352", "a66a56", "527a85", "e4cd9d", "547d85")):
                poly(p, [a[j], b[j], b[j + 1], a[j + 1]], col)
            p.limb(a[-1], b[-1], 0.046, 0.044, "b59b70", 8)
            poly(p, [(0, y, h - 0.018), a[-1], b[-1], (0, yy, hh - 0.018)], "bf9f73")
    y, r, h = profiles[0]
    poly(p, [(-r, y, h), (-r * 0.8, y, 0.05), (r * 0.8, y, 0.05), (r, y, h)], "537d84")
    for xx in (-0.43, -0.23, -0.03, 0.17, 0.37):
        p.limb((xx, -1.18, 0.667), (xx, -0.72, 0.59), 0.012, 0.013, "a78c69", 5)
    p.board((0, 0.54, 0.88), (0.99, 1.04, 0.68), "dfd2ad", 0.068)
    p.board((0, 0.54, 1.425), (1.11, 1.16, 0.13), "94715a")
    p.board((0, 0.54, 1.22), (1.01, 0.99, 0.31), "587b80")
    for x in (-0.46, -0.16, 0.16, 0.46):
        p.board((x, 0.025, 1.24), (0.042, 0.05, 0.33), "e2d5b5")
    for side in sides:
        for y in (0.22, 0.55, 0.86):
            p.board((side * 0.515, y, 1.24), (0.044, 0.045, 0.33), "e2d5b5")
        p.egg((side * 0.53, 0.78, 0.89), (0.058, 0.136, 0.11), "a65e48", 10, 5)
        p.egg((side * 0.58, 0.78, 0.89), (0.012, 0.065, 0.052), "e6d9bb", 9, 4)
        p.limb(
            (side * 0.57, -0.41, 0.63),
            (side * 1.45, -0.08, 1.23),
            0.052,
            0.035,
            "a78d65",
            7,
        )
        p.limb((0, -0.28, 2.38), (side * 1.45, -0.08, 1.23), 0.014, 0.011, "625f52", 5)
        for k in range(6):
            dx = side * (0.67 + k * 0.13)
            p.limb(
                (dx, -0.16, 0.99 + k * 0.03),
                (side * (0.81 + k * 0.09), 0.14, 0.63 + k * 0.039),
                0.009,
                0.008,
                "798170",
                4,
            )
    p.limb((0, -0.28, 0.60), (0, -0.28, 2.64), 0.065, 0.033, "b29672", 8)
    p.limb((0, -0.29, 2.54), (0, -1.60, 0.79), 0.012, 0.009, "666e60", 5)
    p.limb((0, -0.29, 2.53), (0, 1.38, 0.65), 0.012, 0.009, "666e60", 5)
    poly(p, [(0, -0.28, 2.60), (0.44, -0.21, 2.49), (0, -0.28, 2.35)], "b66751")
    p.limb((0.23, 0.86, 1.45), (0.23, 0.89, 1.88), 0.076, 0.071, "687771", 8)
    p.limb((0.23, 0.89, 1.75), (0.23, 0.90, 1.87), 0.078, 0.078, "a86650", 8)
    for x, y in [(-0.28, -0.89), (0.23, -0.85)]:
        p.board((x, y, 0.70), (0.34, 0.32, 0.18), "ba9669", 0.018)
        for j in range(3):
            p.board(
                (x - 0.10 + j * 0.10, y - 0.165, 0.70),
                (0.027, 0.02, 0.17),
                "937955",
                0.005,
            )
    # A net drum and floats behind the wheelhouse distinguish a shrimp boat from a pleasure craft.
    p.limb((-0.43, 1.30, 0.72), (0.43, 1.30, 0.72), 0.16, 0.16, "63877b", 12)
    for k in range(10):
        xx = -0.36 + k * 0.079
        p.limb((xx, 1.30, 0.72), (xx + 0.026, 1.30, 0.72), 0.168, 0.168, "9caa85", 10)
    for i in range(7):
        a = i * 0.97
        p.egg(
            (-0.32 + i * 0.105, 1.29 + 0.10 * math.cos(a), 0.83 + 0.05 * math.sin(a)),
            (0.052, 0.045, 0.045),
            "d7895c" if i % 2 else "dfc783",
            8,
            4,
        )
    for side in (-1, 1):
        for k in range(3):
            yy = -1.05 + k * 0.70
            p.limb(
                (side * 0.67, yy, 0.58),
                (side * 0.73, yy + 0.045, 0.33),
                0.012,
                0.013,
                "9d9176",
                5,
            )
            p.egg(
                (side * 0.73, yy + 0.045, 0.32),
                (0.069, 0.085, 0.134),
                "c78264" if k % 2 else "d9c4a0",
                8,
                5,
            )
    return p.finish()


def propeller_wake(group):
    p = Part(group, "Propeller wash and broken bow waves")
    for side in (-1, 1):
        for row in range(4):
            trail = []
            for j in range(10):
                t = j / 9
                xx = side * (0.56 + 0.38 * t + 0.05 * math.sin(4 * t + row))
                y = 0.78 + row * 0.48 + 0.91 * t
                width = 0.014 + 0.052 * math.sin(math.pi * t)
                trail.append(((xx - width, y, 0.008), (xx + width, y, 0.008)))
            for (a, b), (c, d) in pairwise(trail):
                poly(p, [a, b, d, c], "c1d7c6" if row % 2 else "d3ddc8")
    for j in range(7):
        y = 1.2 + 0.22 * j
        x = 0.17 * math.sin(j * 1.7)
        poly(
            p,
            [
                (x - 0.13, y, 0),
                (x + 0.16, y + 0.045, 0),
                (x + 0.078, y + 0.095, 0),
                (x - 0.11, y + 0.042, 0),
            ],
            "c8dcca",
        )
    return p.finish()


def film(group, scene):
    scene.render.fps = 24
    scene.frame_start = 1
    scene.frame_end = 241
    boat = trawler(group)
    wake = propeller_wake(group)
    birds = [gull(group, True, f"Following gull {i + 1}") for i in range(4)]
    for frame in range(1, 242, 5):
        t = (frame - 1) / 240
        s = t * t * (3 - 2 * t)
        x = -0.90 + 6.6 * s
        y = -1.76 - 4.8 * s * s
        boat.location = (x, y, -0.55 + 0.04 * math.sin(TAU * (2.5 * t + 0.12)))
        boat.rotation_euler = (
            0.023 * math.sin(TAU * 2 * t),
            0.046 * math.sin(TAU * (2.5 * t + 0.18)),
            1.54 - 0.68 * s,
        )
        wake.location = (x, y, -0.342 + 0.018 * y)
        wake.rotation_euler.z = boat.rotation_euler.z
        strength = 0.08 + 0.90 * math.sin(math.pi * t) ** 0.72
        wake.scale = (strength, strength, 1)
        for channel in ("location", "rotation_euler", "scale"):
            wake.keyframe_insert(channel, frame=frame)
        boat.keyframe_insert("location", frame=frame)
        boat.keyframe_insert("rotation_euler", frame=frame)
        for i, b in enumerate(birds):
            phase = i * 1.75 + t * TAU * (1.15 + 0.09 * i)
            b.location = (
                x - 1.6 - 0.41 * i + math.cos(phase) * 0.72,
                y + 0.38 + 0.53 * i + math.sin(phase) * 0.84,
                1.76 + 0.18 * i + 0.24 * math.sin(phase * 1.5),
            )
            b.rotation_euler = (
                0.09 * math.sin(phase),
                0.24 * math.sin(phase * 2),
                1.25 + 0.48 * math.sin(phase),
            )
            b.keyframe_insert("location", frame=frame)
            b.keyframe_insert("rotation_euler", frame=frame)
    scene.frame_set(1)
