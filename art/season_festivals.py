"""Two short, anchor-relative seasonal scenes, animated at 24 frames per second."""

import math

import bpy
from alm_props import blade, empty, joint
from mesh_parts import Part, TAU, linear
from render_alm import import_model
from season_landscape import flagged
from season_props import cherries


def borrowed(group, file, name, scale, mesh=0):
    imported = import_model(file)
    meshes = sorted((o for o in imported if o.type == "MESH"), key=lambda o: o.name)
    obj = meshes[mesh]
    # The current scene holds temporary glTF imports; the film exports only its own collection.
    for original in imported:
        if original != obj:
            bpy.data.objects.remove(original, do_unlink=True)
    for coll in list(obj.users_collection):
        coll.objects.unlink(obj)
    group.objects.link(obj)
    obj.name = name
    obj.scale = (scale,) * 3
    return obj


def key(obj, frame, pos, yaw=None):
    obj.location = pos
    obj.keyframe_insert(data_path="location", frame=frame)
    if yaw is not None:
        obj.rotation_euler.z = yaw
        obj.keyframe_insert(data_path="rotation_euler", frame=frame)


def guest(group, i):
    return borrowed(group, "guests", f"Guest {i + 1}", 0.84, i % 3)


def mayfest(group):
    dancers = empty(group, "Ribbon dance")
    for i, color in enumerate(("cf7680", "e4bb77", "79aaa0", "b498be")):
        a = i * TAU / 4
        p = Part(group, f"May ribbon {i + 1}")
        for k in range(14):
            ids = []
            for j in (k, k + 1):
                t = j / 14
                theta = a + 0.9 * (1 - t)
                r = 0.14 + 1.86 * t
                z = 3.45 - 2.73 * t - 0.29 * math.sin(t * math.pi)
                for side in (-1, 1):
                    ids.append(len(p.vertices))
                    p.vertices.append(
                        (
                            r * math.cos(theta) - side * 0.046 * math.sin(theta),
                            r * math.sin(theta) + side * 0.046 * math.cos(theta),
                            z,
                        )
                    )
            p.sheet((ids[0], ids[1], ids[3], ids[2]), color)
        joint(p, parent=dancers)
        animal = borrowed(group, "lamb", f"May lamb {i + 1}", 1.0)
        animal.parent = dancers
        for j in range(37):
            key(
                animal,
                1 + j * 6,
                (
                    2.00 * math.cos(a),
                    2.00 * math.sin(a),
                    0.19 * abs(math.sin(j * 1.6 + i)),
                ),
                a + math.pi,
            )
        person = guest(group, i)
        for frame, r in [(1, 4.5), (67 + i * 8, 2.88), (217, 2.88)]:
            key(
                person,
                frame,
                (math.cos(a + 0.46) * r, math.sin(a + 0.46) * r, 0.0),
                a - 0.95,
            )
    for frame, angle in [(1, 0), (217, TAU)]:
        key(dancers, frame, (0, 0, 0), angle)


def raft(group):
    boat = empty(group, "Raft carrying the party")
    p = Part(group, "Raft of lashed logs")
    for i in range(10):
        x = (i - 4.5) * 0.33
        p.limb(
            (x, -1.31, 0.02),
            (x, 1.34 + 0.09 * math.sin(i), 0.02),
            0.187,
            0.176,
            ("b89466", "c19c6e", "ad8961")[i % 3],
            8,
        )
    for y in (-0.94, 0.97):
        p.board((0, y, 0.185), (3.35, 0.17, 0.12), "997953", 0.025)
    for x in (-1.45, 1.45):
        p.limb((x, 1.04, 0.15), (x, 1.04, 1.94), 0.055, 0.046, "887258", 7)
    flagged(p, (-1.45, 1.04, 1.94), (1.45, 1.04, 1.94), ["da897f", "edc27a", "82ada5"])
    for k in range(5):
        x = -1.12 + k * 0.55
        z = 1.79 - 0.28 * math.cos(x)
        color = ("f5bd7f", "eb907a", "f7d290")[k % 3]
        p.limb((x, 1.04, z + 0.10), (x, 1.04, z + 0.27), 0.011, 0.011, "8c785f", 5)
        lamp = Part(group, f"Paper lantern {k + 1}")
        lamp.egg((0, 0, 0), (0.122, 0.122, 0.17), color, 9, 5)
        for h in (-0.136, 0.135):
            lamp.limb((0, 0, h - 0.014), (0, 0, h + 0.014), 0.078, 0.078, "8f6c55", 8)
        shell = joint(lamp, (x, 1.04, z), boat)
        glow = shell.data.materials[0].copy()
        glow.name = f"Warm paper {color}"
        shader = glow.node_tree.nodes.get("Principled BSDF")
        shader.inputs["Emission Color"].default_value = linear(color)
        shader.inputs["Emission Strength"].default_value = 0.66
        shell.data.materials[0] = glow
        if k % 2 == 0:
            source = empty(group, f"Lantern raft {k + 1} | light")
            source.parent = boat
            source.location = (x, 1.04, z - 0.12)
            source.scale = (0.52,) * 3
    p.egg((0.97, -0.61, 0.39), (0.31, 0.24, 0.20), "ae8759", 9, 4)
    for j in range(8):
        cherries(
            p,
            (0.96 + 0.16 * math.cos(j * 2.4), -0.62 + 0.12 * math.sin(j * 2.4), 0.53),
            2,
        )
    joint(p, parent=boat)
    for i, file in enumerate(("sheep", "goat", "lamb", "lamb")):
        obj = borrowed(group, file, f"Raft {file} {i + 1}", 0.71 if i < 2 else 1.0)
        if file in ("sheep", "goat"):
            # The film animates these passengers by object transform in their resting pose.
            obj.shape_key_clear()
        obj.parent = boat
        if file == "goat":
            for frame, pos in [
                (1, (-1.08, -0.42, 0.23)),
                (41, (-0.84, -0.32, 0.24)),
                (62, (-0.41, -0.22, 1.19)),
                (83, (-0.30, -0.20, 1.06)),
                (217, (-0.30, -0.20, 1.06)),
            ]:
                key(obj, frame, pos, -0.26)
        else:
            key(
                obj,
                1,
                ([-0.32, 0.0, 0.53, 1.14][i], [-0.20, 0, -0.37, -0.59][i], 0.23),
                -0.26 + i * 0.28,
            )
    for i in range(2):
        obj = guest(group, i)
        obj.parent = boat
        key(obj, 1, (-0.79 + i * 1.34, 0.66, 0.23), 0.24 - 0.37 * i)
    for frame, pos, yaw in [
        (1, (0, 3.98, -0.10), 0),
        (65, (0, 3.98, -0.10), 0),
        (129, (0.85, 5.25, -0.11), -0.09),
        (217, (3.2, 8.35, -0.10), -0.21),
    ]:
        key(boat, frame, pos, yaw)
    for i in range(7):
        p = Part(group, f"Warm firefly {i + 1}")
        p.egg((0, 0, 0), (0.033, 0.03, 0.044), "ffe09e", 7, 3)
        o = joint(p)
        for j in range(9):
            t = j / 8
            key(
                o,
                1 + j * 27,
                (
                    math.sin(j + i) * 0.4 + (i - 3) * 0.65 + t * 2.55,
                    3.25 + t * 3.2 + i * 0.2,
                    0.2 + t * (1.9 + i * 0.1),
                ),
            )
    for i in range(3):
        p = Part(group, f"Fork-tailed swallow {i + 1}")
        for side in (-1, 1):
            blade(p, (0, 0, 0), (side * 0.37, 0.12, 0.12), 0.076, "566469")
            blade(p, (0, 0.02, 0), (side * 0.063, 0.20, 0.01), 0.02, "566469")
        o = joint(p)
        for j in range(9):
            t = j / 8
            key(
                o,
                1 + j * 27,
                (
                    -5 + 10 * t + math.sin(i),
                    5 + i + 1.4 * math.sin(t * 5 + i),
                    2.2 + i * 0.25 + 0.28 * math.sin(j * 1.8),
                ),
                -0.5 - 0.3 * math.sin(j),
            )


def festival(group, summer):
    scene = bpy.context.scene
    scene.render.fps = 24
    scene.frame_start, scene.frame_end = 1, 217
    group["game_parts"] = True
    group["game_animation"] = "Floßfahrt" if summer else "Maifest"
    (raft if summer else mayfest)(group)
    scene.frame_set(1)
