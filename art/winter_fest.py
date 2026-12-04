"""The four worlds meet at the stable. All motion shares a single nine-second clip."""

import math
from pathlib import Path

import bpy

from alm_parade import herder
from alm_props import cow, empty, joint, vessel
from coast_props import gull
from mesh_parts import Part, TAU, linear


def villager(group, root):
    p = Part(group, "Stable keeper | wool coat and leather gloves")
    vessel(
        p, (0, 0, 0), [(0.38, 0.22), (0.44, 0.248), (0.94, 0.19), (1.05, 0.156)], "567b78", 12, (1, 0.79)
    )
    p.egg((0, -0.015, 1.22), (0.151, 0.138, 0.17), "c99575", 12, 6)
    p.egg((0, 0.027, 1.30), (0.147, 0.13, 0.11), "695b52", 11, 5)
    vessel(p, (0, -0.01, 0), [(1.28, 0.157), (1.32, 0.161), (1.42, 0.121), (1.45, 0.052)], "af5e52", 12)
    p.egg((0.02, 0, 1.47), (0.053, 0.054, 0.056), "d8c6ae", 8, 4)
    for s in [-1, 1]:
        p.egg((s * 0.062, -0.134, 1.24), (0.014, 0.013, 0.017), "534b46", 7, 4)
        p.egg((s * 0.084, -0.116, 1.203), (0.024, 0.012, 0.017), "c78066", 7, 3)
        p.limb((s * 0.151, 0, 0.98), (s * 0.24, -0.061, 0.70), 0.069, 0.055, "567b78", 8)
        p.egg((s * 0.237, -0.064, 0.686), (0.057, 0.062, 0.066), "a87351", 7, 4)
    p.egg((0, -0.146, 1.196), (0.029, 0.033, 0.031), "ca9170", 8, 4)
    p.egg((0, -0.113, 1.135), (0.114, 0.035, 0.060), "8e8170", 10, 4)
    vessel(p, (0, 0, 0), [(1.016, 0.139), (1.075, 0.145), (1.107, 0.12)], "ce9f64", 12)
    p.board((0.083, -0.15, 0.948), (0.079, 0.060, 0.23), "d4a467")
    for j in range(3):
        p.egg((-0.018, -0.154, 0.66 + j * 0.11), (0.019, 0.011, 0.019), "c3a576", 7, 3)
    joint(p, parent=root)
    legs = []
    for s in [-1, 1]:
        leg = Part(group, "Stable keeper | boot")
        leg.limb((0, 0, 0), (0, 0, -0.33), 0.066, 0.054, "68655e")
        leg.egg((0, -0.039, -0.36), (0.073, 0.113, 0.075), "594b43", 9, 4)
        legs.append(joint(leg, (s * 0.103, 0, 0.44), root))
    return legs


def arrivals(root, start, seat, begin, end, bob, legs=(), turn=0):
    for frame in range(1, 218, 3):
        t = max(0, min(1, (frame - begin) / (end - begin)))
        f = t * t * (3 - 2 * t)
        swing = math.sin(t * math.pi) ** 0.72
        stride = math.sin(t * TAU * (5 if legs else 3.5))
        root.location = tuple(a + (b - a) * f for a, b in zip(start, seat))
        root.location.z += bob * abs(stride) * swing
        route = math.atan2(seat[0] - start[0], start[1] - seat[1])
        delta = math.atan2(math.sin(turn - route), math.cos(turn - route))
        root.rotation_euler.z = route + delta * max(0, (t - 0.65) / 0.35)
        root.keyframe_insert(data_path="location", frame=frame)
        root.keyframe_insert(data_path="rotation_euler", frame=frame)
        for k, leg in enumerate(legs):
            leg.rotation_euler.x = 0.43 * stride * swing * (-1 if k in [1, 2] else 1)
            leg.keyframe_insert(data_path="rotation_euler", frame=frame)


def lamps(group):
    p = Part(group, "Lantern cord | larch posts, braided fir and berry bunches")
    for side in [-1, 1]:
        p.limb((3.22 * side, 0.80, 0), (3.22 * side, 0.80, 3.55), 0.09, 0.074, "8c6d55", 8)
        p.egg((3.22 * side, 0.80, 3.55), (0.12, 0.12, 0.08), "e4e6d9", 8, 4)

    def cord(t):
        return (-3.22 + 6.44 * t, 0.80, 3.48 - 0.48 * math.sin(math.pi * t))

    for j in range(34):
        a, b = cord(j / 34), cord((j + 1) / 34)
        p.limb(a, b, 0.037, 0.036, "526a52", 6)
        for s in [-1, 1]:
            p.limb(a, (a[0] + s * 0.08, a[1] + s * 0.035, a[2] - 0.12), 0.036, 0.009, "62816a", 6)
        if j % 5 == 1:
            p.egg((a[0], a[1] - 0.045, a[2] - 0.068), (0.039, 0.036, 0.044), "ae574e", 7, 4)
    bulb = bpy.data.materials.new("Amber candlelight")
    bulb.use_nodes = True
    shader = bulb.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = linear("ffcf78")
    shader.inputs["Emission Color"].default_value = linear("ffb64f")
    shader.inputs["Emission Strength"].default_value = 1.15
    for j, t in enumerate([0.08, 0.29, 0.50, 0.71, 0.92]):
        x, y, h = cord(t)
        z = h - 0.37 - (j % 2) * 0.10
        p.limb((x, y, h), (x, y, z + 0.21), 0.016, 0.016, "675d51", 5)
        for height, radius in [(-0.14, 0.122), (0.115, 0.145)]:
            vessel(
                p, (x, y, z + height), [(0, radius), (0.047, radius), (0.088, radius * 0.48)], "826a52", 6
            )
        for k in range(6):
            a = k * TAU / 6
            dx, dy = 0.111 * math.cos(a), 0.111 * math.sin(a)
            p.limb((x + dx, y + dy, z - 0.11), (x + dx, y + dy, z + 0.126), 0.012, 0.011, "856f54", 5)
        glass = Part(group, f"Lantern {j + 1} | light")
        vessel(
            glass, (0, 0, 0), [(-0.107, 0.091), (-0.082, 0.103), (0.096, 0.109), (0.124, 0.09)], "ffcf78", 6
        )
        light = joint(glass, (x, y, z))
        light.data.materials[0] = bulb
        light["ignition_frame"] = 26 + 24 * j
        for frame, scale in [
            (1, 0.001),
            (24 + 24 * j, 0.001),
            (29 + 24 * j, 1.0),
            (32 + 24 * j, 0.84),
            (37 + 24 * j, 1.0),
            (217, 1.0),
        ]:
            light.scale = (scale,) * 3
            light.keyframe_insert(data_path="scale", frame=frame)
    p.finish()


def film(group, scene):
    scene.render.fps = 24
    scene.frame_start, scene.frame_end = 1, 217
    lamps(group)
    landing = Part(group, "Stable doorstep | honey-coloured boards and worn snow at the sill")
    for j in range(7):
        x = (j - 3) * 0.65
        landing.board((x, 1.36, 0.075), (0.64, 0.94, 0.15), ["a18263", "ae8a6c", "9a795f"][j % 3])
        for k in range(3):
            landing.egg(
                (x + 0.18 * math.sin(j + k * 3), 1.68 + 0.021 * k, 0.156),
                (0.143, 0.086, 0.009),
                "c9d2c8",
                8,
                3,
            )
    landing.finish()
    root = empty(group, "The dairymaid from the Alm")
    legs, _, _ = herder(group, root)
    arrivals(root, (-4.3, 0.96, 0.08), (-0.03, 1.13, 0.19), 10, 135, 0.04, legs, turn=0.18)
    root = empty(group, "The keeper from the village")
    arrivals(root, (2.25, 2.1, 0.07), (2.19, 1.09, 0.19), 28, 114, 0.036, villager(group, root), turn=-0.18)
    root = empty(group, "Liesel and her festival bell")
    legs, head, bell, _ = cow(group, True, "Liesel", root, 1)
    arrivals(root, (-6.60, -0.81, 0.10), (-2.20, 0.04, 0.10), 4, 142, 0.045, legs, turn=0.55)
    for f in range(1, 218, 4):
        head.rotation_euler.z = 0.12 * math.sin(f * 0.042)
        head.rotation_euler.x = 0.09 * math.cos(f * 0.039)
        head.keyframe_insert(data_path="rotation_euler", frame=f)
        bell.rotation_euler.x = 0.15 * math.sin(f * 0.091)
        bell.keyframe_insert(data_path="rotation_euler", frame=f)
    # Bring the original three picnic guests, at their familiar scale, into the final gathering.
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(
        filepath=str(Path(__file__).resolve().parents[1] / "assets/models/guests.glb")
    )
    imported = sorted(set(bpy.data.objects) - before, key=lambda o: o.name)
    guests = [o for o in imported if o.type == "MESH"]
    for i, (obj, seat) in enumerate(
        zip(guests, [(-1.54, -1.39), (-0.04, -1.21), (1.66, -1.11)], strict=True)
    ):
        for col in list(obj.users_collection):
            col.objects.unlink(obj)
        group.objects.link(obj)
        obj.parent = None
        arrivals(
            obj,
            (-4.8 + i * 5, -3.9, 0.13),
            (*seat, 0.13),
            32 + 13 * i,
            146 + 13 * i,
            0.14 if i == 0 else 0.034,
            turn=0.45 - i * 0.46,
        )
    for obj in imported:
        if obj.type != "MESH":
            bpy.data.objects.remove(obj, do_unlink=True)
    bird = gull(group, True, "Coastal gull | gliding in")
    perch = (2.76, 0.73, 3.20)
    arrivals(bird, (7.3, -1.7, 4.8), perch, 48, 158, 0.18, turn=-0.76)
    folded = gull(group, False, "Coastal gull | wings folded")
    folded.location = perch
    folded.rotation_euler.z = -0.76
    for obj, first, last in [(bird, 1.22, 0.001), (folded, 0.001, 1.22)]:
        for f, k in [(1, first), (155, first), (159, last), (217, last)]:
            obj.scale = (k,) * 3
            obj.keyframe_insert(data_path="scale", frame=f)
    scene.frame_set(1)
