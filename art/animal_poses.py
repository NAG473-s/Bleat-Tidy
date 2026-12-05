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
