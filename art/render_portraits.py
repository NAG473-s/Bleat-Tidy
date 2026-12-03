"""Render the two crew portraits from the source collections in Obstwiese.blend."""

from pathlib import Path
import bpy
from mathutils import Vector

dest = Path(__file__).resolve().parents[1] / "assets" / "portraits"
dest.mkdir(exist_ok=True)
stage = bpy.data.scenes.new("Porträts")
bpy.context.window.scene = stage
stage.render.engine = "BLENDER_WORKBENCH"
stage.display.shading.light = "STUDIO"
stage.display.shading.color_type = "VERTEX"
stage.display.shading.show_shadows = True
stage.display.shading.show_specular_highlight = False
stage.view_settings.view_transform = "Standard"
stage.view_settings.exposure = 0.78
stage.render.film_transparent = True
stage.render.resolution_x = stage.render.resolution_y = 160
stage.render.resolution_percentage = 100
camera = bpy.data.objects.new("Porträtkamera", bpy.data.cameras.new("Porträtkamera"))
stage.collection.objects.link(camera)
stage.camera = camera
camera.data.type = "ORTHO"
camera.data.ortho_scale = 2.12
camera.location = (2.9, -4.6, 2.85)
camera.rotation_euler = (
    (Vector((0, -0.23, 1.20)) - camera.location).to_track_quat("-Z", "Y").to_euler()
)
for source, file in [("Schaf", "sheep"), ("Ziege", "goat")]:
    group = bpy.data.collections[source]
    stage.collection.children.link(group)
    stage.render.filepath = str(dest / (file + ".png"))
    bpy.ops.render.render(write_still=True)
    stage.collection.children.unlink(group)
