"""Export edited model collections from the open .blend without regenerating the artwork."""

import sys
from pathlib import Path

import bpy

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from mesh_parts import export_model

original_scene = bpy.context.scene
for group in bpy.data.collections:
    filename = group.get("game_model")
    if not filename:
        continue
    scene = next((sc for sc in bpy.data.scenes if group.name in sc.collection.children), original_scene)
    bpy.context.window.scene = scene
    # The orchard displays the animals as instances of otherwise unlinked collections.
    temporary = group.name not in scene.collection.children
    if temporary:
        scene.collection.children.link(group)
    try:
        export_model(group, ART.parent / "assets" / "models" / (filename + ".glb"))
    finally:
        if temporary:
            scene.collection.children.unlink(group)
bpy.context.window.scene = original_scene
