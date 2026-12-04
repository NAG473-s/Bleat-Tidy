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


def pasture_poses(group, legs, head, shoulder, *, jumper=False, bell=None):
    # The single-mesh export joins parts by shape-key name. Keep the same order on every part.
    keys = ["Basis", "Left stride", "Right stride", "Graze"]
    if jumper:
        keys.append("Gather legs")
    for obj in group.objects:
        for name in keys:
            obj.shape_key_add(name=name, from_mix=False)
    for leg, pivot in legs:
        left, front = pivot[0] < 0, pivot[1] < 0
        swing = 0.49 if left == front else -0.49
        for key, angle in [("Left stride", swing), ("Right stride", -swing)]:
            turn(leg, key, pivot, angle)
        if jumper:
            turn(leg, "Gather legs", pivot, 0.51 if front else -0.58, 0.63)
    turn(head, "Graze", shoulder, 1.17)
    if jumper:
        turn(head, "Gather legs", shoulder, -0.11)
    if bell is not None:
        turn(bell, "Graze", shoulder, 0.47)
        for key, angle in [("Left stride", 0.10), ("Right stride", -0.10)]:
            turn(bell, key, shoulder, angle)
