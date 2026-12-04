"""The dairymaid leads three decorated cattle through a garlanded gate."""

import math
import random
from itertools import pairwise

from alm_landscape import gate, poly
from alm_props import blade, cow, daisy, empty, joint, stem, vessel
from mesh_parts import TAU, Part


def herder(group, root):
    p = Part(group, "Dairymaid | dirndl, apron and blouse")
    vessel(
        p, (0, 0, 0), [(0.37, 0.259), (0.42, 0.27), (0.65, 0.177), (0.84, 0.152)], "446a64", 12, (1, 0.84)
    )
    vessel(p, (0, 0, 0), [(0.412, 0.266), (0.444, 0.262)], "aaa876", 12, (1, 0.85))
    p.egg((0, 0, 0.941), (0.181, 0.133, 0.226), "eee1c8", 10, 5)
    vessel(
        p, (0, 0, 0), [(0.80, 0.149), (0.87, 0.158), (1.02, 0.178), (1.10, 0.135)], "954c50", 10, (1, 0.77)
    )
    # The apron flares with the skirt and its hem carries a checked ribbon.
    for k in range(6):
        a = -0.89 + k * 0.30
        b = a + 0.30

        def at(angle, r, h):
            return (r * math.sin(angle), -0.86 * r * math.cos(angle) - 0.008, h)

        off = len(p.vertices)
        p.vertices.extend(
            [at(a, 0.251, 0.46), at(b, 0.251, 0.46), at(b, 0.160, 0.815), at(a, 0.160, 0.815)]
        )
        p.face(tuple(off + i for i in range(4)), "d4b28b" if k % 2 else "dec19b")
        p.limb(at(a, 0.241, 0.49), at(b, 0.241, 0.49), 0.009, 0.009, "a0635c", 5)
    p.board((0, -0.135, 0.812), (0.273, 0.046, 0.054), "ad5b59")
    p.egg((0, -0.125, 0.975), (0.059, 0.035, 0.126), "eee3cc", 8, 4)
    for i in range(3):
        p.egg((-0.062, -0.134, 0.891 + 0.054 * i), (0.012, 0.012, 0.014), "d5b16b", 6, 3)
    p.limb((0, 0, 1.065), (0, -0.012, 1.235), 0.065, 0.077, "c58e71", 8)
    joint(p, parent=root)
    h = Part(group, "Dairymaid | face, plaited hair and felt hat")
    h.egg((0, -0.018, 0.027), (0.132, 0.117, 0.161), "dfad8a", 11, 6)
    h.egg((0, 0.037, 0.081), (0.138, 0.116, 0.135), "7a513c", 10, 5)
    for side in (-1, 1):
        h.egg((side * 0.119, -0.011, 0.036), (0.031, 0.029, 0.042), "daa181", 7, 4)
        h.egg((side * 0.052, -0.121, 0.056), (0.014, 0.012, 0.016), "474640", 7, 3)
        h.egg((side * 0.073, -0.112, 0.012), (0.021, 0.012, 0.014), "d89480", 7, 3)
        for i in range(4):
            h.egg(
                (side * (0.107 + 0.012 * math.sin(i * 2)), 0.047 + i * 0.008, -0.007 - i * 0.041),
                (0.026, 0.034, 0.039),
                "80583d" if i % 2 else "936a48",
                8,
                3,
            )
        h.egg((side * 0.106, 0.064, -0.147), (0.037, 0.022, 0.021), "b95f60", 7, 3)
    h.egg((0, -0.135, 0.026), (0.024, 0.024, 0.027), "d59c7b", 8, 3)
    h.limb((-0.021, -0.129, -0.018), (0.021, -0.129, -0.018), 0.005, 0.005, "a97061", 6)
    vessel(
        h,
        (0, 0, 0),
        [(0.147, 0.208), (0.163, 0.221), (0.185, 0.146), (0.257, 0.119), (0.284, 0.083)],
        "69765a",
        12,
        (1, 0.9),
    )
    vessel(h, (0, 0, 0), [(0.174, 0.149), (0.20, 0.143)], "ae7151", 12, (1, 0.91))
    daisy(h, (-0.13, -0.077, 0.204), 0.045, "ebd8a4")
    blade(h, (-0.134, -0.067, 0.191), (-0.182, -0.034, 0.32), 0.022, "89977a")
    head = joint(h, (0, -0.006, 1.254), root)
    legs = []
    arms = []
    for side in (-1, 1):
        p = Part(group, "Dairymaid | walking boot")
        p.limb((0, 0, 0), (0, 0, -0.283), 0.067, 0.040, "bd9e81", 8)
        p.limb((0, 0, -0.14), (0, 0, -0.285), 0.054, 0.044, "d6c6a9", 8)
        p.egg((0, -0.037, -0.33), (0.057, 0.107, 0.067), "695647", 8, 4)
        legs.append(joint(p, (side * 0.101, 0, 0.397), root))
        a = Part(group, "Dairymaid | staff arm" if side == 1 else "Dairymaid | sleeve")
        a.egg((0, 0, -0.053), (0.079, 0.081, 0.099), "f0e2c6", 9, 4)
        hand = (side * 0.032, -0.135 if side == 1 else -0.028, -0.295)
        stem(a, [(0, 0, -0.076), (side * 0.037, 0.001, -0.203), hand], [0.050, 0.042, 0.030], "daad89", 7)
        a.egg(hand, (0.037, 0.041, 0.046), "e1ad87", 8, 4)
        if side == 1:
            stem(
                a,
                [
                    (0.079, -0.162, -1.025),
                    (0.044, -0.15, -0.38),
                    (0.027, -0.113, 0.088),
                    (0.064, -0.12, 0.15),
                ],
                [0.017, 0.019, 0.022, 0.017],
                "9d805a",
            )
        arms.append(joint(a, (side * 0.163, 0.002, 1.068), root))
    return legs, arms, head


def animate(group, scene):
    scene.render.fps = 24
    scene.frame_start = 1
    scene.frame_end = 241
    # A raised gravel drove continues the pasture beyond its front edge. The figure
    # roots stay at ground level both on the Gipfelalm and when viewing the clip alone.
    procession = empty(group, "Alpine procession")
    lane = Part(group, "Drove | gravel, turf edges and wildflowers")
    rng = random.Random(511)
    rows = []
    for i in range(22):
        y = -10.55 + i
        x = -0.23 * math.sin(0.51 * y)
        width = 1.08 + rng.uniform(-0.10, 0.11)
        rows.append(
            [
                (x - width - 0.24, y, 0.014),
                (x - width, y, 0.022),
                (x - width * 0.55, y, 0.029),
                (x + width * 0.62, y, 0.029),
                (x + width, y, 0.022),
                (x + width + 0.24, y, 0.014),
            ]
        )
    for a, b in pairwise(rows):
        for i, col in enumerate(("93a581", "baac8d", "c4b598", "bfaf8e", "8fa17d")):
            poly(lane, [a[i], a[i + 1], b[i + 1], b[i]], col)
        if a[0][1] < 0:
            for k in (0, -1):
                ax, ay, az = a[k]
                bx, by, bz = b[k]
                poly(lane, [(ax, ay, -1.03), (bx, by, -1.03), (bx, by, bz), (ax, ay, az)], "9c9577")
        for _ in range(4):
            px = rng.uniform(a[1][0], a[-2][0])
            py = a[0][1] + rng.random()
            lane.egg((px, py, 0.032), (0.032, 0.025, 0.014), "aa9e83", 6, 3)
        if a[0][1] < 0:
            for k in (0, -1):
                x, y, _ = a[k]
                blade(lane, (x, y, 0.021), (x + 0.07, y + 0.06, 0.17), 0.025, "789068")
                if rng.random() < 0.54:
                    daisy(lane, (x, y, 0.11), 0.046, "e6c981")
    lane.finish().parent = procession
    p = Part(group, "Festival gate | ribbons, garland and cross braces")
    gate(p, 0, 0, True)
    gate_obj = p.finish()
    gate_obj.parent = procession
    gate_obj.scale.z = 1.38
    label = ["Dairymaid", "Liesel", "Resi", "Alma"]
    starts = [1.55, 3.55, 5.87, 8.19]
    for i, name in enumerate(label):
        root = empty(group, name)
        root.parent = procession
        root["parade_order"] = i + 1
        if i:
            legs, head, bell, tail = cow(group, True, name, root, i - 1)
        else:
            legs, arms, head = herder(group, root)
        for frame in range(1, 242, 3):
            sec = (frame - 1) / 24
            phase = TAU * (sec * (1.20 if i == 0 else 0.96) + i * 0.21)
            # The track bends gently but crosses between the posts at x=0.
            y = starts[i] - 1.06 * sec
            root.location = (-0.23 * math.sin(0.51 * y), y, 0.012 * (1 - math.cos(2 * phase)))
            root.rotation_euler.z = math.atan(0.1173 * math.cos(0.51 * y))
            root.keyframe_insert(data_path="location", frame=frame)
            root.keyframe_insert(data_path="rotation_euler", frame=frame)
            for k, leg in enumerate(legs):
                offset = [0, math.pi][k] if i == 0 else [0, math.pi, math.pi + 0.55, 0.55][k]
                leg.rotation_euler.x = 0.34 * math.sin(phase + offset)
                leg.keyframe_insert(data_path="rotation_euler", frame=frame)
            head.rotation_euler.x = 0.052 * math.sin(2 * phase + 0.3)
            head.rotation_euler.z = 0.043 * math.sin(phase * 0.5)
            head.keyframe_insert(data_path="rotation_euler", frame=frame)
            if i:
                bell.rotation_euler.x = 0.117 * math.sin(2 * phase - 0.5)
                bell.keyframe_insert(data_path="rotation_euler", frame=frame)
                tail.rotation_euler.y = 0.25 * math.sin(phase * 0.5)
                tail.keyframe_insert(data_path="rotation_euler", frame=frame)
            else:
                for k, arm in enumerate(arms):
                    arm.rotation_euler.x = [-0.22, 0.075][k] * math.sin(phase)
                    arm.keyframe_insert(data_path="rotation_euler", frame=frame)
    scene.frame_set(1)
