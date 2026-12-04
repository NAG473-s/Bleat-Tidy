"""Render the last-tuft HUD portrait in Blender's vertex-colour studio, like the two animals."""

import sys
from itertools import pairwise
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from mesh_parts import Part

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
p = Part(scene.collection, "Golden meadow blades")


def leaf(root, shoulder, tip, width, colours):
    start, bend, end = map(Vector, (root, shoulder, tip))
    rings = []
    for t, spread in [(0, 0.26), (0.30, 0.87), (0.58, 1), (0.72, 0.76), (1, 0.015)]:
        center = (1 - t) ** 2 * start + 2 * (1 - t) * t * bend + t * t * end
        tangent = ((1 - t) * (bend - start) + t * (end - bend)).normalized()
        across = Vector((tangent.z, 0, -tangent.x)).normalized() * width * spread
        ridge = center + Vector((0, -width * spread * 0.46, 0))
        first = len(p.vertices)
        p.vertices.extend((center - across, ridge, center + across))
        rings.append(first)
    bands = (colours, colours, ("99a44e", "bcc368"), ("e2ac45", "f9dc80"))
    for (a, b), (left, right) in zip(pairwise(rings), bands):
        p.face((a, a + 1, b + 1, b), left)
        p.face((a + 1, a + 2, b + 2, b + 1), right)


# Leave wedges of transparent space between the tips so the tuft still reads at 44 points.
for root, bend, tip, width, colours in [
    ((-0.04, 0.09, 0.04), (-0.39, 0.14, 1.14), (-0.66, 0.08, 1.42), 0.095, ("3c7453", "628f57")),
    ((0.02, 0.16, 0.03), (0.13, 0.25, 1.18), (0.05, 0.18, 1.67), 0.112, ("397153", "7f9d55")),
    ((0.13, 0.08, 0.04), (0.52, 0.05, 1.28), (0.84, 0.08, 1.38), 0.108, ("578052", "8d9f51")),
    ((-0.05, -0.03, 0.04), (-0.59, -0.02, 0.79), (-0.95, -0.06, 0.87), 0.108, ("396a50", "79a05f")),
    ((0.03, -0.08, 0.04), (-0.28, -0.04, 0.99), (-0.32, -0.06, 1.47), 0.126, ("407752", "8fa957")),
    ((0.06, -0.13, 0.04), (0.20, -0.16, 0.94), (0.55, -0.12, 1.17), 0.132, ("477e4e", "9bab56")),
    ((-0.02, -0.20, 0.04), (-0.32, -0.22, 0.51), (-0.65, -0.19, 0.55), 0.107, ("43734a", "84a65e")),
    ((0.01, -0.22, 0.04), (0.43, -0.23, 0.56), (0.83, -0.17, 0.71), 0.106, ("3f7350", "80a158")),
]:
    leaf(root, bend, tip, width, colours)
# An oat panicle breaks the central silhouette and gives the gold a readable shape at HUD size.
a = Vector((0.008, -0.25, 0.25))
b = Vector((0.15, -0.22, 1.15))
c = Vector((0.40, -0.19, 1.53))
p.limb(a, b, 0.021, 0.015, "8e994c", 6)
p.limb(b, c, 0.016, 0.009, "c9a04e", 6)
for i in range(5):
    base = b.lerp(c, i / 5)
    side = (-1) ** i
    end = base + Vector((side * 0.083, -0.025, 0.075))
    p.limb(base, end, 0.025, 0.048, "dea53f" if side < 0 else "eec265", 6)
    p.limb(end, end + Vector((side * 0.035, 0, 0.071)), 0.048, 0.006, "f4cf77", 6)
p.finish()
scene.render.engine = "BLENDER_WORKBENCH"
shade = scene.display.shading
shade.light = "STUDIO"
shade.color_type = "VERTEX"
shade.show_shadows = True
shade.show_specular_highlight = False
scene.view_settings.view_transform = "Standard"
scene.view_settings.exposure = 0.82
scene.render.film_transparent = True
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGBA"
scene.render.resolution_x = scene.render.resolution_y = 128
scene.render.resolution_percentage = 100
camera = bpy.data.objects.new("Grass portrait camera", bpy.data.cameras.new("Grass portrait camera"))
scene.collection.objects.link(camera)
scene.camera = camera
camera.data.type = "ORTHO"
camera.data.ortho_scale = 2.14
camera.location = (0.06, -5, 2.03)
camera.rotation_euler = (Vector((-0.045, 0, 0.80)) - camera.location).to_track_quat("-Z", "Y").to_euler()
scene.render.filepath = str(ART.parent / "assets" / "ui" / "last_grass.png")
bpy.ops.render.render(write_still=True)
