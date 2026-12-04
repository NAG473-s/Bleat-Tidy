"""Rebuild the editable alpine scenes and export the corresponding game models."""

import sys
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from alm_landscape import SKY, backdrop, garden
from alm_layouts import MEADOWS
from alm_parade import animate
from alm_props import alpine_sward, cow, flower, hay, scrub
from animal_poses import pasture_poses
from mesh_parts import export_model, linear


def make_scene(title, filename):
    scene = bpy.data.scenes.new(title)
    group = bpy.data.collections.new(title)
    group["game_model"] = filename
    scene.collection.children.link(group)
    bpy.context.window.scene = scene
    scene.world = bpy.data.worlds.get("Alpine sky") or bpy.data.worlds.new("Alpine sky")
    scene.world.color = linear(SKY)[:3]
    scene["sky_srgb"] = "#" + SKY.upper()
    return scene, group


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scratch = bpy.context.scene
    for number, meadow in enumerate(MEADOWS, 6):
        scene, group = make_scene(f"{number:02} · {meadow.name}", meadow.file)
        garden(group, meadow, 829 + number)
    _, group = make_scene("Bergkulisse", "alm_kulisse")
    backdrop(group)
    for title, model in [
        ("Almgras", "alm_grass"),
        ("Borstgras", "alm_matgrass"),
        ("Frauenmantel", "alm_mantle"),
        ("Hohe Almgräser", "alm_grass_tall"),
    ]:
        _, group = make_scene(title, model)
        alpine_sward(group, model)
    for festive in (False, True):
        _, group = make_scene("Festkuh" if festive else "Weidekuh", "cow_festive" if festive else "cow")
        legs, head, bell, _ = cow(group, festive)
        if not festive:
            pasture_poses(
                group, [(leg, tuple(leg.location)) for leg in legs], head, (0, -0.33, 0.79), bell=bell
            )
            # The pasture cow is 2.7 m from nose to tail at the game’s native scale.
            for obj in group.objects:
                obj.location *= 1.45
                obj.scale *= 1.45
    _, group = make_scene("Heuballen", "hay_bale")
    hay(group)
    for file, title in [
        ("gentian_blue", "Blauer Enzian"),
        ("gentian_violet", "Violetter Enzian"),
        ("edelweiss", "Edelweiß"),
    ]:
        _, group = make_scene(title, file)
        flower(group, file)
    _, group = make_scene("Latschenkiefer", "scrub")
    scrub(group)
    scene, group = make_scene("Almabtrieb", "almabtrieb")
    group["game_parts"] = True
    group["game_animation"] = "Almabtrieb"
    animate(group, scene)
    bpy.data.scenes.remove(scratch)
    for scene in bpy.data.scenes:
        bpy.context.window.scene = scene
        bpy.context.view_layer.update()
        group = scene.collection.children[0]
        export_model(group, ART.parent / "assets" / "models" / (group["game_model"] + ".glb"))
    bpy.context.window.scene = bpy.data.scenes["06 · Die Almwiese"]
    bpy.ops.object.select_all(action="DESELECT")
    for area in bpy.context.screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.overlay.show_overlays = False
            space.shading.color_type = "VERTEX"
            space.shading.light = "STUDIO"
            space.shading.show_cavity = True
            space.region_3d.view_distance = 30
            space.region_3d.view_rotation = Vector((0.12, -0.9, 0.85)).to_track_quat("Z", "Y")
            space.region_3d.view_perspective = "ORTHO"
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(ART / "Alm.blend"), compress=True)


if __name__ == "__main__":
    build()
