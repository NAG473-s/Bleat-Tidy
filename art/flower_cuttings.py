"""Make the grazed rosettes from the original flowers, keeping their vertex-painted leaves."""

from itertools import pairwise

import bmesh
import bpy
from alm_props import blade, vessel
from mesh_parts import Part, export_model, orchard_paint
from render_alm import import_model

# Three species per region in the same order as Flora in meadow.rs.
PLANTS = [
    "flower_pink",
    "flower_yellow",
    "flower_white",
    "gentian_blue",
    "gentian_violet",
    "edelweiss",
    "marram",
    "sea_lavender",
    "sea_aster",
    "christmas_rose",
    "snowdrop",
    "winter_heath",
    "tulip", "daffodil", "crocus", "lavender", "cornflower", "poppy",
]


def bent_leaves(group, name, species):
    objects = import_model(species)
    original = next(o for o in objects if o.type == "MESH")
    bm = bmesh.new()
    bm.from_mesh(original.data)
    bm.transform(original.matrix_world)
    # A slightly oblique bite keeps the short stems at different heights.
    bmesh.ops.bisect_plane(
        bm,
        geom=list(bm.verts) + list(bm.edges) + list(bm.faces),
        dist=0.00001,
        plane_co=(0, 0, 0.118),
        plane_no=(0.16, -0.10, 1),
        clear_outer=True,
    )
    fold = min(0.50, 0.076 / max(v.co.z for v in bm.verts))
    for v in bm.verts:
        v.co.x += 0.53 * v.co.z
        v.co.z *= fold
    bm.normal_update()
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    mesh.color_attributes[0].name = "Paint"
    mesh.color_attributes.active_color_index = 0
    mesh.color_attributes.render_color_index = 0
    mesh.materials.append(orchard_paint())
    obj = bpy.data.objects.new(name, mesh)
    group.objects.link(obj)
    for old in objects:
        bpy.data.objects.remove(old, do_unlink=True)
    return obj


def petal(p, width, length, curl, colours):
    # The midrib arches up. A narrower neck and a rounded lip read even as the petal tumbles.
    for side, colour in zip((-1, 1), colours):
        rings = [
            (0.08, -0.52, 0),
            (0.62, -0.27, 0.20),
            (1, 0.17, 0.57),
            (0.72, 0.43, 0.91),
            (0.12, 0.51, 1),
        ]
        for (u, y, z), (v, yy, zz) in pairwise(rings):
            first = len(p.vertices)
            p.vertices.extend(
                [
                    (0, length * y, curl * z),
                    (side * width * u, length * y, curl * z + u * 0.010),
                    (side * width * v, length * yy, curl * zz + v * 0.010),
                    (0, length * yy, curl * zz),
                ]
            )
            indices = list(range(first, first + 4))
            p.face(tuple(indices if side > 0 else reversed(indices)), colour)


def clipping(group, name, species):
    p = Part(group, name)
    if species == "marram":
        p.limb((0, -0.065, -0.018), (0.009, 0.073, 0.034), 0.003, 0.001, "b69b6b", 5)
        for k in range(3):
            p.egg((0.003 * k, -0.03 + 0.026 * k, 0.005 * k), (0.012, 0.026, 0.014), "cfb879", 7, 4)
    elif species in {"sea_lavender", "winter_heath"}:
        p.limb((0, -0.053, 0), (0.012, 0.041, 0.011), 0.005, 0.003, "809073", 5)
        for i in range(2):
            x, y = 0.017 * (-1) ** i, -0.010 + 0.036 * i
            if species == "winter_heath":
                vessel(
                    p,
                    (x, y, 0.012),
                    [(-0.027, 0.011), (-0.014, 0.023), (0.010, 0.022), (0.024, 0.013)],
                    "ae7393" if i else "cd92aa",
                    8,
                )
            else:
                p.egg((x, y, 0.015), (0.021, 0.022, 0.027), "b39bc1" if i else "a288ae", 7, 4)
    elif species in {"edelweiss", "snowdrop", "sea_aster"}:
        colours = {
            "edelweiss": ("e6ebd6", "b8c6b3"),
            "snowdrop": ("f6f7ed", "cee0cf"),
            "sea_aster": ("c8bad8", "a99ac1"),
        }[species]
        blade(p, (0, -0.047, -0.012), (0.02, 0.057, 0.022), 0.022, *colours)
        if species == "snowdrop":
            blade(p, (0.006, 0.035, 0.022), (0.014, 0.052, 0.025), 0.008, "8aa182")
    else:
        width, length, curl, colours = {
            "flower_pink": (0.041, 0.119, 0.026, ("cd7968", "e79bb3")),
            "flower_yellow": (0.048, 0.109, 0.035, ("e6ae4b", "f7cc63")),
            "flower_white": (0.029, 0.120, 0.025, ("f4e4c3", "fff0c8")),
            "gentian_blue": (0.033, 0.096, 0.073, ("4263be", "7897e2")),
            "gentian_violet": (0.033, 0.096, 0.073, ("705da4", "b298d2")),
            "tulip": (.044, .111, .057, ("c96572", "e88a84")),
            "daffodil": (.036, .107, .026, ("ebbf64", "f9e89b")),
            "crocus": (.032, .105, .055, ("a87fb0", "c39bd8")),
            "lavender": (.019, .084, .030, ("6b6094", "a58cc4")),
            "cornflower": (.025, .097, .032, ("5474b8", "87a4df")),
            "poppy": (.045, .115, .034, ("c76151", "ed8060")),
            "christmas_rose": (0.045, 0.102, 0.052, ("e4ddc9", "f2ecdc")),
        }[species]
        petal(p, width, length, curl, colours)
    return p.finish()


def make_cuttings(models):
    scene = bpy.data.scenes.new("Die abgeweideten Beete")
    bpy.context.window.scene = scene
    groups = []
    for label, file in [("Blattrosetten", "flower_rosettes"), ("Blüten und Ähren", "flower_clippings")]:
        group = bpy.data.collections.new(label)
        scene.collection.children.link(group)
        group["game_parts"] = True
        group["game_model"] = file
        groups.append(group)
    for i, species in enumerate(PLANTS):
        name = f"{i + 1:02} {species}"
        x, y = (i % 3 - 1) * 0.63, (1.5 - i // 3) * 0.56
        bent_leaves(groups[0], name + " crown", species).location = (x, y, 0)
        clipping(groups[1], name + " clipping", species).location = (x + 0.25, y - 0.09, 0)
    for group in groups:
        export_model(group, models / (group["game_model"] + ".glb"))
