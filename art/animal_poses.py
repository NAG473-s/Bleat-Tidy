"""Author the walking and grazing shape keys used by Bevy on a single coloured mesh."""

from mathutils import Matrix, Vector


def turn(obj, key, pivot, radians, leg_length=1.0):
    """Pose a rigid part about a model-space joint; keep its editable local origin."""
    basis = obj.matrix_basis.copy()
    inverse = basis.inverted()
    rotate = Matrix.Rotation(radians, 3, "X")
    centre = Vector(pivot)
    pose = obj.data.shape_keys.key_blocks[key]
    for vert, target in zip(obj.data.vertices, pose.data):
        relative = basis @ vert.co - centre
        relative.z *= leg_length
        target.co = inverse @ (centre + rotate @ relative)


def pasture_poses(
    group, legs, head, shoulder, *, jumper=False, flight=False, bell=None, jaw=None, blades=None
):
    # The single-mesh export joins parts by shape-key name. Keep the same order on every part.
    keys = ["Basis", "Left stride", "Right stride", "Graze"]
    if jumper:
        keys.append("Gather legs")
    if jaw is not None:
        keys.append("Chew")
    if flight:
        keys.append("Fliegen")
    if blades is not None:
        keys.extend(["Look left", "Look right", "Mouthful"])
    for obj in group.objects:
        for name in keys:
            obj.shape_key_add(name=name, from_mix=False)
    for leg, pivot in legs:
        left, front = pivot[0] < 0, pivot[1] < 0
        swing = 0.49 if left == front else -0.49
        for key, angle in [("Left stride", swing), ("Right stride", -swing)]:
            turn(leg, key, pivot, angle)
        if flight:
            turn(leg, "Fliegen", pivot, -0.78 if front else 0.66, 1.06)
        if jumper:
            turn(leg, "Gather legs", pivot, 0.51 if front else -0.58, 0.63)
    grazing = 1.17
    turn(head, "Graze", shoulder, grazing)
    if jumper:
        turn(head, "Gather legs", shoulder, -0.11)
    lowered = Matrix.Rotation(grazing, 3, "X")
    pivot = Vector(shoulder)
    if jaw is not None:
        turn(jaw, "Graze", shoulder, grazing)
        if jumper:
            turn(jaw, "Gather legs", shoulder, -0.11)
    if blades is not None:
        # Keep a minute nonzero silhouette inside the lip so glTF retains every vertex.
        # All poses start empty. Mouthful alone unrolls the leaves from this pin.
        pin = Vector((0, -1.071, 1.224 if jumper else 1.085))
        poses = blades.data.shape_keys.key_blocks
        for i, vert in enumerate(blades.data.vertices):
            tip = vert.co.copy()
            neutral = pin.lerp(tip, 0.004)
            for pose in poses:
                pose.data[i].co = neutral
            vert.co = neutral
            poses["Graze"].data[i].co = pivot + lowered @ (neutral - pivot)
            poses["Mouthful"].data[i].co = tip
            if jumper:
                poses["Gather legs"].data[i].co = pivot + Matrix.Rotation(-0.11, 3, "X") @ (
                    neutral - pivot
                )
        for part in (head, jaw, blades):
            poses = part.data.shape_keys.key_blocks
            for key, radians in [("Look left", -0.46), ("Look right", 0.46)]:
                turn_side = Matrix.Rotation(radians, 3, "Z")
                for i, vert in enumerate(part.data.vertices):
                    arm = poses["Graze"].data[i].co - pivot
                    poses[key].data[i].co = vert.co + turn_side @ arm - arm
    if jaw is not None:
        hinge = Vector((0, -0.73, 1.23 if jumper else 1.09))
        opening = Matrix.Rotation(0.31, 3, "X")
        for part in (jaw, blades):
            if part is None:
                continue
            chew = part.data.shape_keys.key_blocks["Chew"]
            for i, vert in enumerate(part.data.vertices):
                local = vert.co - hinge
                chew.data[i].co = vert.co + lowered @ (
                    opening @ local - local + Vector((0.064, 0, 0))
                )
    if bell is not None:
        turn(bell, "Graze", shoulder, 0.47)
        for key, angle in [("Left stride", 0.10), ("Right stride", -0.10)]:
            turn(bell, key, shoulder, angle)


def crew_poses(group, legs, head, body, cloth, tail, expressions, shoulder):
    keys = ["Lift left pair", "Lift right pair"]
    for name in expressions:
        keys.extend([name, name + " grazing"])
    keys.extend(["Breathe", "Flick tail"])
    for obj in group.objects:
        for name in keys:
            obj.shape_key_add(name=name, from_mix=False)

    # The raised and lowered versions carry one facial motion into either head orientation.
    # Their deltas interpolate in the same axes as the game's Graze pose.
    grazing = Matrix.Rotation(1.17, 3, "X")
    poses = head.data.shape_keys.key_blocks
    for name, changes in expressions.items():
        for i, delta in changes.items():
            pos = head.data.vertices[i].co
            poses[name].data[i].co = pos + delta
            poses[name + " grazing"].data[i].co = pos + grazing @ delta

    for leg, root in legs:
        poses = leg.data.shape_keys.key_blocks
        hip = Vector(root)
        front = root[1] < 0
        knee = Vector((root[0], root[1] + (-0.012 if front else 0.080), 0.448))
        hip_turn = Matrix.Rotation(-0.24 if front else -0.31, 3, "X")
        knee_turn = Matrix.Rotation(0.66 if front else 0.80, 3, "X")
        lift = poses["Lift left pair" if (root[0] < 0) == front else "Lift right pair"]
        sole = min(v.co.z for v in leg.data.vertices)
        for key in ("Left stride", "Right stride"):
            pose = poses[key]
            height = min(v.co.z for v in pose.data) - sole
            for i, v in enumerate(leg.data.vertices):
                weight = min(1.0, max(0.0, (root[2] - v.co.z) / 0.61))
                pose.data[i].co.z -= height * weight
        for i, v in enumerate(leg.data.vertices):
            p = v.co.copy()
            lower = max(0.0, min(1.0, (knee.z + 0.084 - p.z) / 0.17))
            distal = max(0.0, min(1.0, (root[2] - p.z) / 0.64))
            bent = p.lerp(knee + knee_turn @ (p - knee), lower)
            lift.data[i].co = hip + hip_turn @ (bent - hip) + Vector((0, 0, 0.142 * distal**1.6))

    pivot, tail_vertices = tail
    wag = Matrix.Rotation(0.70, 3, "Z") @ Matrix.Rotation(0.55, 3, "Y")
    pose = body.data.shape_keys.key_blocks["Flick tail"]
    for i in tail_vertices:
        offset = body.data.vertices[i].co - pivot
        pose.data[i].co = pivot + wag @ offset
    for part in (body, cloth):
        breath = part.data.shape_keys.key_blocks["Breathe"]
        for i, vert in enumerate(part.data.vertices):
            x, y, z = vert.co
            gain = max(0.0, 1.0 - ((y + 0.05) / 0.84) ** 2) * max(0.0, min(1.0, (z - 0.53) / 0.63))
            breath.data[i].co = vert.co + Vector((x * 0.071 * gain, 0, 0.037 * gain))
    # The bib follows the throat while the back of the collar stays against the withers.
    pivot = Vector(shoulder)
    graze = cloth.data.shape_keys.key_blocks["Graze"]
    for i, vertex in enumerate(cloth.data.vertices):
        pos = vertex.co
        front = max(0.0, min(1.0, (-0.235 - pos.y) / 0.505))
        rotation = Matrix.Rotation(0.30 + 0.76 * front, 3, "X")
        graze.data[i].co = pivot + rotation @ (pos - pivot)
