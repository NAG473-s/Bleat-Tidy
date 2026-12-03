"""Build the finish blanket and three individually animated garden guests."""

import math
import sys
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from mesh_parts import Part, export_model, prepare_model


def blanket(group):
    p = Part(group, "Gingham weave and fringe")
    w, d, nx, ny = 1.62, 1.20, 13, 9
    for j in range(ny + 1):
        for i in range(nx + 1):
            x, y = w * (i / nx - 0.5), d * (j / ny - 0.5)
            z = 0.037 + 0.008 * math.sin(1.34 * i + 0.94 * j)
            p.vertices.append((x, y, z))
            if i and j:
                a = j * (nx + 1) + i
                p.face(
                    (a - nx - 2, a - nx - 1, a, a - 1), ["f7dfb0", "e2a38a", "b86153"][(i % 2) + (j % 2)]
                )
    for side in (-1, 1):
        for j in range(34):
            x = -0.79 + j * 0.048
            p.limb((x, side * 0.596, 0.039), (x + 0.012, side * 0.64, 0.025), 0.010, 0.005, "f0d7a4", 4)
    p.finish()
    p = Part(group, "Wicker hamper")
    x, y = -0.42, 0.23
    p.board((x, y, 0.17), (0.61, 0.39, 0.255), "9f6844")
    for j in range(4):
        z = 0.09 + j * 0.06
        for sign in (-1, 1):
            p.board((x, y + sign * 0.199, z), (0.64, 0.027, 0.023), "d9aa6b", 0.008)
            p.board((x + sign * 0.31, y, z), (0.026, 0.40, 0.022), "c9935b", 0.007)
    for j in range(9):
        for sign in (-1, 1):
            p.limb(
                (x - 0.27 + j * 0.068, y + sign * 0.206, 0.07),
                (x - 0.26 + j * 0.068, y + sign * 0.206, 0.29),
                0.01,
                0.012,
                "b8824d",
                5,
            )
    pts = [
        (x + 0.23 * math.cos(j * math.pi / 10), y, 0.29 + 0.30 * math.sin(j * math.pi / 10))
        for j in range(11)
    ]
    for a, b in zip(pts, pts[1:]):
        p.limb(a, b, 0.031, 0.03, "c69555", 7)
    for j in range(3):
        p.egg(
            (x - 0.17 + j * 0.14, y - 0.03, 0.29),
            (0.083, 0.074, 0.078),
            "ca5f48" if j % 2 else "ecc071",
            8,
            5,
        )
    p.finish()
    p = Part(group, "Berry cake, lemonade and cups")
    p.limb((0.13, -0.23, 0.045), (0.13, -0.23, 0.084), 0.25, 0.25, "648f86", 16)
    for z, col in [(0.09, "bb855a"), (0.14, "f7d8ab"), (0.19, "a84f52"), (0.22, "f7ddb7")]:
        p.limb((0.13, -0.23, z), (0.13, -0.23, z + 0.045), 0.18, 0.18, col, 12)
    for j in range(6):
        a = j * math.tau / 6
        p.egg(
            (0.13 + 0.117 * math.cos(a), -0.23 + 0.117 * math.sin(a), 0.28),
            (0.044, 0.045, 0.045),
            "ac4951",
            8,
            4,
        )
    for x, y, r, h in [(0.42, 0.24, 0.14, 0.36), (0.59, -0.02, 0.067, 0.16), (-0.28, -0.30, 0.068, 0.16)]:
        p.limb((x, y, 0.04), (x, y, 0.08 + h * 0.63), r * 0.81, r, "e6bb65", 10)
        p.limb((x, y, 0.08 + h * 0.63), (x, y, h + 0.058), r, r * 0.82, "b6d5bd", 10)
        p.egg((x, y - r * 0.56, h + 0.056), (r * 0.66, r * 0.27, r * 0.59), "ffe29a", 9, 4)
    p.limb((0.55, 0.24, 0.29), (0.64, 0.24, 0.28), 0.026, 0.03, "96bdab", 6)
    p.limb((0.64, 0.24, 0.28), (0.60, 0.24, 0.14), 0.03, 0.026, "96bdab", 6)
    p.limb((0.60, 0.24, 0.14), (0.52, 0.24, 0.13), 0.026, 0.026, "96bdab", 6)
    p.finish()


def eyes(p, width, front, h):
    for side in (-1, 1):
        x = side * width
        p.egg((x, front, h), (0.039, 0.030, 0.041), "343933", 8, 4)
        p.egg((x + 0.005, front - 0.021, h + 0.013), (0.013, 0.010, 0.014), "ffebc5", 7, 3)


def guests(group):
    group["game_parts"] = True
    p = Part(group, "01 Hare")
    p.egg((0, 0.06, 0.36), (0.24, 0.27, 0.325), "b68159", 12, 6)
    p.egg((0, -0.08, 0.41), (0.161, 0.16, 0.245), "e5c192", 10, 5)
    p.egg((0, -0.11, 0.65), (0.20, 0.20, 0.205), "c49463", 12, 6)
    for side in (-1, 1):
        x = side * 0.09
        p.limb((x, -0.09, 0.77), (x * 1.72, 0.005, 1.12), 0.076, 0.042, "aa7857", 8)
        p.limb((x, -0.129, 0.82), (x * 1.70, -0.027, 1.09), 0.043, 0.023, "d39a87", 7)
        p.egg((side * 0.15, -0.097, 0.087), (0.103, 0.178, 0.077), "a67753", 9, 4)
    p.egg((0, -0.268, 0.607), (0.124, 0.077, 0.089), "e9cb9d", 9, 5)
    p.egg((0, -0.333, 0.632), (0.038, 0.027, 0.024), "76534b", 8, 4)
    eyes(p, 0.129, -0.237, 0.68)
    p.egg((0, 0.30, 0.32), (0.102, 0.115, 0.105), "fae8c7", 10, 5)
    p.finish()
    p = Part(group, "02 Hedgehog")
    p.egg((0, 0.06, 0.237), (0.305, 0.362, 0.224), "755842", 12, 6)
    for j in range(30):
        a = j * 2.39996
        r = math.sqrt((j + 0.5) / 30)
        x, y = 0.27 * r * math.cos(a), 0.29 * r * math.sin(a)
        z = 0.23 + 0.21 * math.sqrt(1 - r * r)
        p.limb(
            (x, y + 0.05, z - 0.035),
            (x * 1.16, y + 0.14, z + 0.066),
            0.064,
            0.008,
            ["ae885f", "92714e", "c7a375"][j % 3],
            5,
        )
    p.egg((0, -0.18, 0.22), (0.205, 0.20, 0.16), "d3aa7a", 10, 5)
    p.limb((0, -0.20, 0.20), (0, -0.42, 0.156), 0.133, 0.036, "dbb78a", 8)
    p.egg((0, -0.415, 0.161), (0.043, 0.047, 0.034), "534338", 8, 4)
    eyes(p, 0.124, -0.297, 0.254)
    for side in (-1, 1):
        p.egg((side * 0.146, -0.165, 0.331), (0.055, 0.044, 0.058), "ac805a", 7, 4)
        p.egg((side * 0.17, -0.13, 0.061), (0.084, 0.103, 0.057), "b78865", 7, 4)
    p.finish()
    p = Part(group, "03 Mallard")
    p.egg((0, 0.03, 0.29), (0.235, 0.33, 0.213), "ad8b69", 12, 6)
    for side in (-1, 1):
        p.egg((side * 0.174, 0.08, 0.32), (0.084, 0.23, 0.111), "8e785f", 10, 5)
        p.egg((side * 0.224, 0.09, 0.34), (0.043, 0.098, 0.058), "496a83", 8, 4)
        p.egg((side * 0.10, -0.064, 0.057), (0.089, 0.12, 0.038), "d99848", 8, 4)
    p.limb((0, -0.13, 0.34), (0, -0.155, 0.49), 0.145, 0.12, "c3976d", 9)
    p.limb((0, -0.15, 0.443), (0, -0.15, 0.488), 0.13, 0.124, "f5dfb5", 10)
    p.egg((0, -0.16, 0.551), (0.161, 0.159, 0.16), "40786a", 12, 6)
    p.egg((0, -0.327, 0.518), (0.098, 0.125, 0.042), "e3b857", 10, 4)
    eyes(p, 0.112, -0.249, 0.577)
    p.finish()


bpy.ops.wm.read_factory_settings(use_empty=True)
first = bpy.context.scene
for i, (filename, build) in enumerate([("picnic", blanket), ("guests", guests)]):
    sc = first if i == 0 else bpy.data.scenes.new("Guests")
    bpy.context.window.scene = sc
    sc.name = ["Picknick", "Gartengäste"][i]
    group = bpy.data.collections.new(sc.name)
    sc.collection.children.link(group)
    build(group)
    prepare_model(group, filename)
    export_model(group, ART.parent / "assets" / "models" / (filename + ".glb"))
bpy.context.window.scene = first
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.shading.color_type = "VERTEX"
            space.overlay.show_overlays = False
            space.region_3d.view_distance = 3
            space.region_3d.view_rotation = Vector((0.25, 0.72, -0.66)).to_track_quat("-Z", "Y")
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(ART / "Picknick.blend"), compress=True)
