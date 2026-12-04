"""Generate the editable winter scenes and the GLBs used by the game."""

import sys
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from mesh_parts import export_model, linear
from winter_fest import film
from winter_landscape import GARDENS, SKY, backdrop, garden
from winter_plants import cap, flowers, grass, hoof_marks, snowball


def collection(title, file):
    scene = bpy.data.scenes.new(title)
    group = bpy.data.collections.new(title)
    scene.collection.children.link(group)
    group["game_model"] = file
    bpy.context.window.scene = scene
    scene["sky_srgb"] = "#" + SKY.upper()
    scene.world = bpy.data.worlds.get("Winter daylight") or bpy.data.worlds.new("Winter daylight")
    scene.world.color = linear(SKY)[:3]
    return group


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scratch = bpy.context.scene
    for i, (key, title) in enumerate(GARDENS.items(), 16):
        garden(collection(f"{i:02} · {title}", key), key, i)
    backdrop(collection("Das Winterdorf", "winter_kulisse"))
    group = collection("Die Schneedecke", "snow_cap")
    group["game_parts"] = True
    for i in range(3):
        cap(group, i)
    snowball(collection("Die Schneekugel", "snowball"))
    hoof_marks(collection("Scharrspuren", "hoof_scrape"))
    group = collection("Reifgras", "winter_grass")
    group["game_parts"] = True
    for i in range(3):
        grass(group, "grass", i)
    grass(collection("Hoher Reifhafer", "winter_grass_tall"), "tall grass")
    grass(collection("Winterstoppeln", "winter_stubble"), "stubble")
    for key, title in [
        ("christmas_rose", "Christrose"),
        ("snowdrop", "Schneeglöckchen"),
        ("winter_heath", "Schneeheide"),
    ]:
        flowers(collection(title, key), key)
    group = collection("Zum Winterfest", "winterfest")
    group["game_parts"] = True
    group["game_animation"] = "Zum Winterfest"
    film(group, bpy.context.scene)
    bpy.data.scenes.remove(scratch)
    for scene in bpy.data.scenes:
        bpy.context.window.scene = scene
        group = scene.collection.children[0]
        export_model(group, ART.parent / "assets/models" / (group["game_model"] + ".glb"))
    bpy.context.window.scene = bpy.data.scenes["20 · Der Winterhof"]
    for area in bpy.context.screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.overlay.show_overlays = False
            space.shading.color_type = "VERTEX"
            space.shading.light = "STUDIO"
            space.region_3d.view_distance = 34
            space.region_3d.view_rotation = Vector((0.12, -0.9, 0.85)).to_track_quat("Z", "Y")
            space.region_3d.view_perspective = "ORTHO"
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(ART / "Winter.blend"), compress=True)


if __name__ == "__main__":
    main()
