"""Rebuild the editable orchard and the game meshes with Blender 4.3 or later."""

import math
import random
import sys
from pathlib import Path

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "art"))
from animal_poses import crew_poses, pasture_poses
from crew_body import kerchief, leg, soft, tail
from crew_faces import blaze, ear, eyes, horns
from browse_plants import blackberry
from garden_details import canopy, dress
from meadow_plants import patch
from mesh_parts import Part, export_model, prepare_model
from pasture_coats import fleece, goat_coat, mouthful, wool_lock

OUT = ROOT / "assets" / "models"
OUT.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.name = "Die Obstwiese"
rng = random.Random(314)
TAU = math.tau


def collection(name):
    result = bpy.data.collections.new(name)
    scene.collection.children.link(result)
    return result


def animal(goat):
    group = collection("Ziege" if goat else "Schaf")
    body = Part(group, "Fell und Rumpf")
    head = Part(group, "Kopf und Ohren")
    jaw = Part(group, "Lower lip and chin")
    muzzle = "be8b63" if goat else "645c5a"
    motion = {name: {} for name in ("Blink", "Ear left", "Ear right")}
    legs = [leg(group, x, y, goat) for x in (-0.32, 0.32) for y in (-0.45, 0.46)]
    if goat:
        goat_coat(body)
        body.egg((0, -0.37, 1.08), (0.39, 0.34, 0.47), "e9bb80", 12, 6)
        head.egg((0, -0.58, 1.40), (0.36, 0.34, 0.4), "e7b77d", 12, 6)
    else:
        body.egg((0, 0.03, 0.89), (0.55, 0.77, 0.53), "e5d1b0", 16, 8)
        fleece(body)
        head.egg((0, -0.65, 1.27), (0.355, 0.33, 0.365), muzzle, 12, 6)
    tail_span = tail(body, goat)
    face_z = 1.36 if goat else 1.22
    head.egg((0, -0.91, face_z - 0.055), (0.245, 0.263, 0.175), muzzle, 16, 8)
    jaw.egg(
        (0, -0.903, face_z - 0.183), (0.205, 0.243, 0.115), "dbb58c" if goat else "918077", 14, 7
    )
    jaw.egg(
        (0, -1.038, face_z - 0.154), (0.178, 0.113, 0.047), "785b4e" if goat else "605450", 12, 5
    )
    # The cheeks meet a wide, velvety nose with a cleft in the lip.
    for side in (-1, 1):
        head.egg(
            (side * 0.097, -1.066, face_z - 0.115),
            (0.137, 0.105, 0.085),
            "dfb68a" if goat else "ad9787",
            14,
            6,
            side * 0.12,
        )
    head.egg(
        (0, -1.122, face_z - 0.075), (0.156, 0.076, 0.084), "795d54" if goat else "756663", 16, 7
    )
    head.limb((0, -1.178, face_z - 0.112), (0, -1.161, face_z - 0.164), 0.012, 0.006, "614e47", 6)
    eyes(head, "goat" if goat else "sheep", motion["Blink"])
    for side in (-1, 1):
        head.egg(
            (side * 0.084, -1.179, face_z - 0.066),
            (0.044, 0.014, 0.026),
            "4b413e",
            12,
            5,
            side * 0.22,
        )
        ear(head, side, goat, motion)
        if goat:
            horns(head, side)
    blaze(head, goat)
    if goat:
        jaw.limb((0, -0.91, 1.165), (0.014, -0.870, 0.906), 0.116, 0.029, "d8b381", 9)
        for side in (-1, 1):
            jaw.limb(
                (0.047 * side, -0.943, 1.139),
                (0.052 * side, -0.85, 0.856 + side * 0.035),
                0.064,
                0.006,
                "f3d9a8" if side > 0 else "e5c595",
                7,
            )
    else:
        head.egg((0, -0.601, 1.528), (0.310, 0.267, 0.152), "eadabe", 16, 7)
        for k, (x, y, z, dx, dy, w, l) in enumerate(
            [
                (-0.197, -0.565, 1.580, -0.64, 0.07, 0.131, 0.148),
                (0.013, -0.471, 1.617, 0.09, 0.43, 0.144, 0.139),
                (0.193, -0.575, 1.577, 0.66, 0.05, 0.139, 0.149),
                (-0.132, -0.733, 1.578, -0.36, -0.65, 0.133, 0.141),
                (0.101, -0.715, 1.598, 0.31, -0.59, 0.138, 0.136),
                (0.004, -0.810, 1.523, 0.06, -0.83, 0.106, 0.114),
            ]
        ):
            wool_lock(
                head,
                Vector((x, y, z)),
                Vector((dx, dy, 0.76)).normalized(),
                w,
                l,
                -1 if k % 2 else 1,
                ("ddcbad", "eddfc4", "f8ecd5"),
            )
    cloth = kerchief(group, goat)
    body_obj = soft(body)
    head_obj = soft(head)
    jaw_obj = soft(jaw)
    for part in (head_obj, jaw_obj, cloth):
        part["crew_portrait"] = True
    shoulder = (0, -0.33, 0.91 if goat else 0.86)
    pasture_poses(
        group,
        legs,
        head_obj,
        shoulder,
        jumper=goat,
        flight=not goat,
        jaw=jaw_obj,
        blades=mouthful(group, goat),
    )
    crew_poses(group, legs, head_obj, body_obj, cloth, tail_span, motion, shoulder)
    return group


garden = collection("Obstwiese")
ground = Part(garden, "Wiesensockel")
ground.board((0, 0, -0.57), (21.6, 13.2, 0.92), "936943", 0.64)
ground.board((0, 0, -0.25), (21.68, 13.27, 0.47), "c39361", 0.57)
ground.board((0, 0, -0.11), (21.78, 13.35, 0.265), "93b872", 0.58)
ground.finish()
dress(garden, "orchard")
fence = Part(garden, "Lärchenzaun und Trockenmauer")
for start, end in [
    ((-10.1, 5.95), (9.95, 5.95)),
    ((-10.15, -3.6), (-10.15, 5.95)),
    ((10.1, -3.6), (10.1, 5.95)),
    ((-10.0, -5.95), (-6.48, -5.95)),
    ((6.65, -5.95), (10, -5.95)),
]:
    a, b = Vector(start), Vector(end)
    spans = round((b - a).length / 1.55)
    for i in range(spans + 1):
        x, y = a.lerp(b, i / spans)
        h = 0.84 + rng.uniform(-0.06, 0.08)
        fence.board((x, y, h / 2), (0.17, 0.17, h), "b98859")
        fence.limb((x, y, h - 0.05), (x, y, h + 0.12), 0.123, 0.028, "d3ab7b", 4)
        if i < spans:
            nx, ny = a.lerp(b, (i + 1) / spans)
            for rail_h in (0.30, 0.60):
                fence.limb((x, y, rail_h), (nx, ny, rail_h + 0.015), 0.066, 0.062, "d6b58a", 4)
for side in (-1, 1):
    for row in range(2):
        for j in range(6):
            y = side * (1.68 + j * 0.70 + 0.19 * row)
            fence.egg(
                (rng.uniform(-0.07, 0.07), y, 0.195 + row * 0.315),
                (0.42 - row * 0.045, 0.45, 0.26 - row * 0.033),
                rng.choice(["88958a", "aab0a0", "9fa696", "747f78"]),
                8,
                4,
                j,
            )
fence.finish()


def orchard_tree(x, y, scale):
    p = Part(garden, "Apfelbaum")

    def at(a, b, c):
        return (x + a * scale, y + b * scale, c * scale)

    p.egg(at(0, 0, 0.03), (1.15 * scale, 0.86 * scale, 0.046), "759957", 14, 3)
    p.limb(at(0, 0, 0), at(-0.11, 0.03, 1.8), 0.24 * scale, 0.15 * scale, "80573d", 9)
    for a, b, h, r in [
        (-0.68, 0.02, 2.03, 0.78),
        (0.62, 0.10, 2.18, 0.79),
        (0, 0.39, 2.68, 0.88),
        (-0.32, -0.33, 2.50, 0.80),
        (0.34, -0.32, 2.70, 0.67),
    ]:
        p.limb(at(-0.06, 0, 1.0), at(a, b, h), 0.12 * scale, 0.073 * scale, "946849", 8)
        crown = (r * scale, r * 0.92 * scale, r * 0.86 * scale)
        canopy(p, at(a, b, h), crown, round((x + a) * 94), True)
    for a, b, h in [
        (-0.78, -0.52, 1.96),
        (0.65, -0.59, 2.1),
        (0.31, -0.82, 2.6),
        (-0.39, -0.89, 2.38),
        (0.96, -0.24, 2.28),
        (-0.65, 0.42, 2.60),
    ]:
        p.egg(at(a, b, h), (0.122 * scale, 0.113 * scale, 0.127 * scale), "ce654c", 9, 5)
    p.finish()


orchard_tree(-8.57, 4.63, 0.93)
orchard_tree(7.51, 4.26, 1.12)
orchard_tree(9.00, 2.92, 0.80)
props = Part(garden, "Apple crates and garden tools")
props.board((8.5, -4.6, 0.033), (2.31, 1.4, 0.065), "b8996a")
props.board((8.47, -4.32, 0.22), (0.65, 0.48, 0.28), "b68750")
for x in (8.29, 8.52, 8.68):
    props.egg((x, -4.31, 0.37), (0.105, 0.102, 0.107), rng.choice(["b74d3e", "df7860"]), 8, 4)
for y in (3.20, 3.83):
    props.limb((-9.3, y, 0.2), (-7.93, y, 0.2), 0.11, 0.09, "896342", 8)
props.board((-8.59, 3.52, 0.44), (1.4, 0.69, 0.15), "cfab74")
# Enamel watering can and its raised spout.
props.limb((-9.1, 2.90, 0.03), (-9.1, 2.90, 0.39), 0.21, 0.19, "518d8b", 12)
props.limb((-9.0, 2.75, 0.12), (-8.71, 2.44, 0.44), 0.085, 0.06, "5d9290", 8)
props.egg((-8.70, 2.43, 0.44), (0.10, 0.09, 0.055), "87b3a5")
props.finish()
flowers = Part(garden, "Blüteninseln und Gartenbogen")
for x in (2.12, 3.72):
    flowers.board((x, 4.85, 0.99), (0.17, 0.20, 1.98), "c99b66")
flowers.limb((1.91, 4.85, 1.97), (3.93, 4.85, 1.97), 0.099, 0.095, "d4ab78", 6)
for i in range(10):
    x = 2.06 + i * 0.191
    flowers.egg((x, 4.81, 1.99 + 0.12 * math.sin(i * 0.48)), (0.145, 0.125, 0.11), "557c53", 8, 4)
    if i % 2 == 0:
        flowers.egg((x, 4.70, 2.04), (0.065, 0.065, 0.065), "dc9178", 8, 4)
for cx, cy, radius in [
    (-9.05, -4.5, 0.57),
    (5.5, 1.55, 0.66),
    (1.57, -4.8, 0.51),
    (-1.7, 4.67, 0.43),
]:
    flowers.egg((cx, cy, 0.038), (radius * 1.07, radius * 0.80, 0.045), "73964f", 13, 3)
    for j in range(13):
        a = rng.uniform(0, TAU)
        r = radius * math.sqrt(rng.random())
        x, y = cx + r * math.cos(a), cy + r * 0.75 * math.sin(a)
        h = rng.uniform(0.16, 0.33)
        flowers.limb((x + 0.03, y, 0), (x, y, h), 0.018, 0.012, "577c50", 5)
        for k in range(5):
            a = TAU * k / 5
            flowers.egg(
                (x + 0.052 * math.cos(a), y + 0.052 * math.sin(a), h),
                (0.055, 0.045, 0.02),
                "fff0c8",
                7,
                3,
            )
        flowers.egg((x, y, h + 0.015), (0.036, 0.036, 0.023), "e6ae4b", 7, 3)
flowers.finish()

bramble = collection("Brombeere")
blackberry(bramble)

tuft = collection("Gras")
patch(tuft, "fescue", 131)

sheep = animal(False)
goat = animal(True)
for group, filename in [
    (garden, "orchard"),
    (bramble, "bramble"),
    (tuft, "grass"),
    (sheep, "sheep"),
    (goat, "goat"),
]:
    prepare_model(group, filename)
    export_model(group, OUT / (filename + ".glb"))
for group in (bramble, tuft, sheep, goat):
    scene.collection.children.unlink(group)
display = collection("Aufstellung")


def instance(group, x, y, angle=0):
    obj = bpy.data.objects.new(group.name, None)
    display.objects.link(obj)
    obj.instance_type = "COLLECTION"
    obj.instance_collection = group
    obj.location = (x, y, 0.025)
    obj.rotation_euler.z = angle


instance(sheep, -5.8, -1.5, -0.35)
instance(goat, -2.05, 0.5, 0.5)
for y in (-0.92, 0, 0.92):
    instance(bramble, 0, y, y)
instance(tuft, -4.1, -1.6)
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.shading.color_type = "VERTEX"
            space.overlay.show_overlays = False
            space.region_3d.view_distance = 23
            space.region_3d.view_rotation = Vector((0, 0.67, -0.75)).to_track_quat("-Z", "Y")
            space.region_3d.view_perspective = "ORTHO"
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(ROOT / "art" / "Obstwiese.blend"), compress=True)
