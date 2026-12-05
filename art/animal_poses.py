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
    for part in (jaw, blades):
        if part is None:
            continue
        turn(part, "Graze", shoulder, grazing)
        if jumper:
            turn(part, "Gather legs", shoulder, -0.11)
        # Morph targets add. Express the jaw stroke in the lowered head's axes so
        # the chin and the goat's beard stay attached while the mouth opens sideways.
        hinge = Vector((0, -0.73, 1.23 if jumper else 1.09))
        lowered = Matrix.Rotation(grazing, 3, "X")
        opening = Matrix.Rotation(0.27, 3, "X")
        poses = part.data.shape_keys.key_blocks
        for i, vert in enumerate(part.data.vertices):
            point = vert.co.copy()
            local = point - hinge
            neutral = point
            if part == blades:
                # All standing and walking poses tuck the blades inside the muzzle.
                neutral = Vector((0, -1.018, 1.095)).lerp(point, 0.02)
                for key in ("Basis", "Left stride", "Right stride"):
                    poses[key].data[i].co = neutral
                vert.co = neutral
            poses["Chew"].data[i].co = neutral + lowered @ (
                opening @ local - local + Vector((0.057, 0, 0))
            )
    if bell is not None:
        turn(bell, "Graze", shoulder, 0.47)
        for key, angle in [("Left stride", 0.10), ("Right stride", -0.10)]:
            turn(bell, key, shoulder, angle)
