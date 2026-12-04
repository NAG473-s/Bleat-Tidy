"""Rebuild the editable coastal gardens, individual models and the animated Hallig departure."""

import sys
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from coast_boat import film
from coast_landscape import MODELS, SKY, coast_backdrop, garden
from coast_props import coast_flower, gull, sluice_gate, sward, wrack
from mesh_parts import export_model, linear


def collection(title, file):
    scene = bpy.data.scenes.new(title)
    group = bpy.data.collections.new(title)
    group["game_model"] = file
    scene.collection.children.link(group)
    bpy.context.window.scene = scene
    scene.world = bpy.data.worlds.get("Sea sky") or bpy.data.worlds.new("Sea sky")
    scene.world.color = linear(SKY)[:3]
    scene["sky_srgb"] = "#" + SKY.upper()
    return scene, group


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scratch = bpy.context.scene
    for i, (key, title) in enumerate(MODELS.items(), 11):
        _, group = collection(f"{i:02} · {title}", key)
        garden(group, key, i)
    _, group = collection("Watt und Leuchtturm", "kueste_kulisse")
    coast_backdrop(group)
    _, group = collection("Silbermöwe", "gull")
    group["game_parts"] = True
    gull(group, False, "01 Resting gull")
    gull(group, True, "02 Flying gull")
    for file, title in [
        ("coast_grass", "Salzwiesengras"),
        ("coast_grass_tall", "Hohes Salzwiesengras"),
    ]:
        _, group = collection(title, file)
        sward(group, file.endswith("tall"))
    for file, title in [
        ("marram", "Strandhafer"),
        ("sea_lavender", "Strandflieder"),
        ("sea_aster", "Strandaster"),
    ]:
        _, group = collection(title, file)
        coast_flower(group, file)
    _, group = collection("Blasentang", "seaweed")
    wrack(group)
    _, group = collection("Hubtor", "sluice_gate")
    sluice_gate(group)
    scene, group = collection("Der Kutter legt ab", "kutter")
    group["game_parts"] = True
    group["game_animation"] = "Der Kutter legt ab"
    film(group, scene)
    bpy.data.scenes.remove(scratch)
    for scene in bpy.data.scenes:
        bpy.context.window.scene = scene
        group = scene.collection.children[0]
        export_model(
            group, ART.parent / "assets" / "models" / (group["game_model"] + ".glb")
        )
    bpy.context.window.scene = bpy.data.scenes["11 · Der Strand"]
    bpy.ops.object.select_all(action="DESELECT")
    for area in bpy.context.screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.overlay.show_overlays = False
            space.shading.color_type = "VERTEX"
            space.shading.light = "STUDIO"
            space.shading.show_cavity = True
            space.region_3d.view_distance = 30
            space.region_3d.view_rotation = Vector((0.12, -0.9, 0.85)).to_track_quat(
                "Z", "Y"
            )
            space.region_3d.view_perspective = "ORTHO"
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(ART / "Kueste.blend"), compress=True)


if __name__ == "__main__":
    main()
