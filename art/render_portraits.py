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
stage.render.resolution_x = stage.render.resolution_y = 256
stage.render.resolution_percentage = 100
camera = bpy.data.objects.new("Porträtkamera", bpy.data.cameras.new("Porträtkamera"))
stage.collection.objects.link(camera)
stage.camera = camera
camera.data.type = "ORTHO"
# Frame the face and the coloured scarf together, leaving room above the goat's horns.
view = Vector((2.35, -4.9, 1.74))
camera.rotation_euler = (-view).to_track_quat("-Z", "Y").to_euler()
for source, file, target, framing in [
    ("Schaf", "sheep", (0, -0.67, 1.32), 1.51),
    ("Ziege", "goat", (0, -0.54, 1.52), 1.98),
]:
    parts = bpy.data.collections[source].objects
    bust = [obj for obj in parts if obj.get("crew_portrait")]
    if not bust:
        # Older editable orchards have whole figures without portrait tags.
        bust = list(parts)
        target, framing = (0, -0.23, 1.17), 2.48
    camera.location = Vector(target) + view
    camera.data.ortho_scale = framing
    for part in bust:
        stage.collection.objects.link(part)
    stage.render.filepath = str(dest / (file + ".png"))
    bpy.ops.render.render(write_still=True)
    for part in bust:
        stage.collection.objects.unlink(part)
