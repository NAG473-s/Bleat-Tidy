"""Rebuild the editable orchard and lakeside scenes with Blender in background mode."""

import sys
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from mesh_parts import export_model, linear
from season_festivals import festival
from season_landscape import SPRING, SUMMER, backdrop, garden
from season_plants import dandelion, flower, lamb, raindrop, seed, turf
from season_props import props


def build(summer):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scratch = bpy.context.scene
    season = "summer" if summer else "spring"
    sky = "BFE3F0" if summer else "CDE4D2"
    world = bpy.data.worlds.new(season.title() + " daylight")
    world.color = linear(sky)[:3]

    def make(name):
        scene = bpy.data.scenes.new(name)
        scene.world = world
        scene["sky_srgb"] = "#" + sky
        group = bpy.data.collections.new(name)
        scene.collection.children.link(group)
        group["game_model"] = name
        bpy.context.window.scene = scene
        return group

    def export(group):
        export_model(
            group, ART.parent / "assets/models" / (group["game_model"] + ".glb")
        )

    for name in SUMMER if summer else SPRING:
        garden(make(name), name)
    backdrop(make(("sommer" if summer else "fruehling") + "_kulisse"), summer)
    grasses = make(season + "_grass")
    grasses["game_parts"] = True
    for i in range(3):
        turf(grasses, summer, "grass", i)
    turf(make(season + "_grass_tall"), summer, "tall")
    turf(make(season + "_stubble"), summer, "stubble")
    for name in (
        ("lavender", "cornflower", "poppy")
        if summer
        else ("tulip", "daffodil", "crocus")
    ):
        flower(make(name), name)
    if summer:
        props(make)
        turf(make("thorn_grass"), True, "thorn")
        # Freshly snipped woody stems remain among the cut blades.
        stubble = make("thorn_stubble")
        turf(stubble, True, "stubble")
        from mesh_parts import Part

        pruned = Part(stubble, "Snipped stems")
        for i in range(3):
            pruned.limb(
                (-0.14 + i * 0.12, 0.07 * i, 0),
                (-0.10 + i * 0.12, 0.07 * i, 0.074),
                0.018,
                0.011,
                "ac795e",
                5,
            )
        pruned.finish()
    else:
        dandelion(make("dandelion"))
        seed(make("dandelion_seed"))
        raindrop(make("raindrop"))
        nursery = make("lamb")
        lamb(nursery)
        export(
            nursery
        )  # The festival borrows the same model the player meets in the nursery.
    festival(make("flossfahrt" if summer else "maifest"), summer)
    bpy.data.scenes.remove(scratch)
    for scene in bpy.data.scenes:
        bpy.context.window.scene = scene
        group = next(c for c in scene.collection.children if "game_model" in c)
        export(group)
    bpy.context.window.scene = bpy.data.scenes["seegut" if summer else "maiwiese"]
    for area in bpy.context.screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.overlay.show_overlays = False
            space.shading.color_type = "VERTEX"
            space.region_3d.view_distance = 40
            space.region_3d.view_rotation = Vector((0.12, -0.9, 0.85)).to_track_quat(
                "Z", "Y"
            )
            space.region_3d.view_perspective = "ORTHO"
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(
        filepath=str(ART / ("Sommer.blend" if summer else "Fruehling.blend")),
        compress=True,
    )


if __name__ == "__main__":
    build(False)
    build(True)
