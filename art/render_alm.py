"""Photograph the exported GLBs with their live props for the five map medallions."""

import argparse
import math
import random
import sys
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from alm_layouts import MEADOWS
from mesh_parts import linear

MODELS = ART.parent / "assets" / "models"
CARDS = [
    ((0, 0, 0.24), (2.8, -13, 13.2), 11.1),
    ((-0.35, 0.15, 0.65), (5.5, -12.5, 9), 10.8),
    ((5.22, 0.62, 0.39), (8, -12, 10.6), 10.0),
    ((1.1, 1.35, 1.12), (4.5, -13, 10.9), 10.7),
    ((14.60, -8.50, 1.18), (5, -13, 9.3), 12.2),
]


def import_model(name):
    previous = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(MODELS / (name + ".glb")))
    return sorted(set(bpy.data.objects) - previous, key=lambda o: o.name)


class Stage:
    def __init__(self):
        self.meshes = {}

    def place(self, name, x, z, size=1, angle=0, h=0):
        if name not in self.meshes:
            objects = import_model(name)
            self.meshes[name] = next(o.data for o in objects if o.type == "MESH")
            for obj in objects:
                bpy.data.objects.remove(obj, do_unlink=True)
        obj = bpy.data.objects.new(name, self.meshes[name])
        bpy.context.scene.collection.objects.link(obj)
        obj.location = (x, -z, h)
        obj.scale = (size,) * 3
        obj.rotation_euler.z = angle
        return obj


def markers(objects):
    graph = bpy.context.evaluated_depsgraph_get()
    points = {}
    for node in objects:
        if node.type != "EMPTY":
            continue
        kind = node.name.split(".")[0]
        matrix = node.evaluated_get(graph).matrix_world
        x, y, _ = matrix.translation
        rx, ry, _ = matrix.to_scale()
        angle = matrix.to_euler().z
        if kind == "Kuh":
            route = sorted(
                (child for child in node.children if child.name.startswith("Kuhweg.")),
                key=lambda child: child.name,
            )
            if route:
                delta = route[0].evaluated_get(graph).matrix_world.translation - matrix.translation
                angle = math.atan2(delta.x, -delta.y)
        points.setdefault(kind, []).append((x, -y, rx, ry, angle))
    return points


def dress(file, number):
    stage = Stage()
    points = markers(import_model(file))
    stage.place("alm_kulisse", 0, 0)
    rng = random.Random(274 + number)
    for x, z, _, _, angle in points.get("Kuh", []):
        stage.place("cow", x, z, angle=angle)
    for x, z, _, _, _ in points.get("Heuballen", []):
        stage.place("hay_bale", x, z, angle=-0.42)
    for x, z, _, _, _ in points.get("Latsche", []):
        for dx, dz in [(0, 0), (0.02, 0.36), (-0.035, -0.34)]:
            stage.place("scrub", x + dx, z + dz, angle=rng.random() * 6, h=0.205)
    for x, z, r, _, _ in points.get("Distel", []):
        stage.place("thistle", x, z, size=r)
    for x, z, r, _, _ in points.get("Blumen", []):
        for i in range(14):
            a = i * 2.39996
            rad = math.sqrt((i + 0.4) / 14) * r * 0.90
            stage.place(
                ["gentian_blue", "gentian_blue", "edelweiss", "gentian_violet"][i % 4],
                x + rad * math.cos(a),
                z + rad * math.sin(a),
                rng.uniform(0.91, 1.21),
                rng.uniform(0, 6),
            )
    trees = points.get("Baum", []) + points.get("Blumen", []) + points.get("Distel", [])
    rectangles = points.get("Block", []) + points.get("Bach", []) + points.get("Steg", [])
    _, _, w, d, _ = points["Weide"][0]
    tall = points.get("HohesGras", [])
    for col in range(round(2 * w)):
        for row in range(round(2 * d)):
            x = -w + col + 0.5 + rng.uniform(-0.19, 0.19)
            z = -d + row + 0.5 + rng.uniform(-0.19, 0.19)
            if any((x - cx) ** 2 + (z - cz) ** 2 < (r + 0.15) ** 2 for cx, cz, r, _, _ in trees):
                continue
            if any(abs(x - cx) < rx + 0.15 and abs(z - cz) < rz + 0.15 for cx, cz, rx, rz, _ in rectangles):
                continue
            kind = ("alm_grass", "alm_matgrass", "alm_mantle")[
                (col * 5 + row * 7 + row // 2 + col // 3) % 3
            ]
            if any(abs(x - cx) < rx and abs(z - cz) < rz for cx, cz, rx, rz, _ in tall):
                kind = "alm_grass_tall"
            stage.place(kind, x, z, rng.uniform(0.85, 1.13), rng.uniform(0, math.tau))
    return points


def light(target, offset, width, resolution):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 36
    scene.cycles.use_denoising = False
    scene.world = bpy.data.worlds.new("Alpine air")
    scene.world.use_nodes = True
    sky = scene.world.node_tree.nodes.get("Background")
    sky.inputs["Color"].default_value = linear("d5e6ef")
    sky.inputs["Strength"].default_value = 0.60
    sun = bpy.data.lights.new("Late morning sun", "SUN")
    sun.energy = 3.0
    sun.angle = math.radians(14)
    sun.color = (1, 0.902, 0.753)
    obj = bpy.data.objects.new("Sun", sun)
    scene.collection.objects.link(obj)
    obj.rotation_euler = Vector((0.54, 0.48, -1)).to_track_quat("-Z", "Y").to_euler()
    cam = bpy.data.cameras.new("Map camera")
    cam.type = "ORTHO"
    cam.ortho_scale = width
    cam.clip_end = 160
    eye = bpy.data.objects.new("Map camera", cam)
    scene.collection.objects.link(eye)
    point = Vector((target[0], -target[1], target[2]))
    eye.location = point + Vector(offset)
    eye.rotation_euler = (point - eye.location).to_track_quat("-Z", "Y").to_euler()
    scene.camera = eye
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.render.resolution_x, scene.render.resolution_y = resolution
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    return scene


def photograph(path):
    bpy.context.scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def parade(frame, directory):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    m = MEADOWS[-1]
    points = dress(m.file, 10)
    figures = import_model("almabtrieb")
    x, z, *_ = points["Tor"][0]
    anchor = bpy.data.objects.new("Procession at the gate", None)
    bpy.context.scene.collection.objects.link(anchor)
    anchor.location = (x, -z, 0)
    for o in figures:
        if o.parent is None:
            o.parent = anchor
    scene = light((x, z - 0.32, 0.91), (8.2, -4.3, 3.8), 9.95, (904, 452))
    scene.render.fps = 24
    scene.render.use_persistent_data = len(frame) > 1
    for fr in frame:
        scene.frame_set(fr)
        photograph(directory / f"parade-{fr:03d}.png")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--parade", nargs="+", type=int, metavar="FRAME")
    parser.add_argument("--output", type=Path, default=ART.parent / "assets" / "ui")
    parser.add_argument("--garden", type=int, choices=range(6, 11), action="append")
    options = parser.parse_args(sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else [])
    options.output.mkdir(exist_ok=True, parents=True)
    if options.parade:
        parade(options.parade, options.output)
        return
    for number in options.garden or range(6, 11):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        dress(MEADOWS[number - 6].file, number)
        light(*CARDS[number - 6], (520, 200))
        photograph(options.output / f"garden{number}.png")


if __name__ == "__main__":
    main()
