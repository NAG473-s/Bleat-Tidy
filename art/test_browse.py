"""Check the Bevy browse poses and the visible plant remains in the exported GLBs."""

import math
import struct
import unittest

from test_alm import float_vectors, glb


def offset(doc, field):
    return doc["bufferViews"][field["bufferView"]].get("byteOffset", 0) + field.get(
        "byteOffset", 0
    )


def indices(doc, data, field, count):
    fmt = {5121: "B", 5123: "H", 5125: "I"}[field["componentType"]]
    return struct.unpack_from(f"<{count}{fmt}", data, offset(doc, field))


def apply_pose(doc, data, points, target):
    accessor = doc["accessors"][target]
    if "sparse" in accessor:
        sparse = accessor["sparse"]
        count = sparse["count"]
        vertices = indices(doc, data, sparse["indices"], count)
        start = offset(doc, sparse["values"])
        deltas = struct.iter_unpack("<fff", data[start : start + 12 * count])
    else:
        vertices = range(len(points))
        deltas = float_vectors(doc, data, target, 3)
    for i, delta in zip(vertices, deltas):
        points[i] = tuple(x + dx for x, dx in zip(points[i], delta))


def surface(points, triangles):
    area, top = 0, 0
    for i, j, k in zip(triangles[::3], triangles[1::3], triangles[2::3]):
        a, b, c = points[i], points[j], points[k]
        x, y, z = (v - u for u, v in zip(a, b))
        dx, dy, dz = (v - u for u, v in zip(a, c))
        face = math.hypot(y * dz - z * dy, z * dx - x * dz, x * dy - y * dx) / 2
        if face > 1e-8:  # Areas folded into a single attachment point no longer draw.
            area += face
            top = max(top, a[1], b[1], c[1])
    return area, top


class BrowseExport(unittest.TestCase):
    def test_small_eyelids_and_independent_ears_follow_the_grazing_head(self):
        pitch = 1.17
        for animal in ("sheep", "goat"):
            with self.subTest(animal=animal):
                doc, data = glb(animal)
                mesh = doc["meshes"][0]
                prim = mesh["primitives"][0]
                rest = float_vectors(doc, data, prim["attributes"]["POSITION"], 3)
                names = mesh["extras"]["targetNames"]
                occupied = set()
                for expression in ("Blink", "Ear left", "Ear right"):
                    samples = []
                    for name in (expression, expression + " grazing"):
                        deltas = [(0.0, 0.0, 0.0)] * len(rest)
                        apply_pose(
                            doc, data, deltas, prim["targets"][names.index(name)]["POSITION"]
                        )
                        samples.append(deltas)
                    raised, lowered = samples
                    moved = {i for i, d in enumerate(raised) if math.hypot(*d) > 0.001}
                    self.assertGreater(len(moved), 20)
                    self.assertTrue(occupied.isdisjoint(moved))
                    occupied |= moved
                    for (x, y, z), delta in zip(raised, lowered):
                        turned = (
                            x,
                            y * math.cos(pitch) - z * math.sin(pitch),
                            y * math.sin(pitch) + z * math.cos(pitch),
                        )
                        self.assertLess(math.dist(turned, delta), 1e-5)
                    if expression == "Blink":
                        for side in (-1, 1):
                            # The aperture spans about a fifth of the skull, including the lid rim.
                            eye = [rest[i] for i in moved if side * rest[i][0] > 0]
                            axis = [side * 0.625 * x - 0.781 * z for x, _, z in eye]
                            self.assertGreater(max(axis) - min(axis), 0.13)
                            self.assertLess(max(axis) - min(axis), 0.17)
                    else:
                        side = -1 if expression == "Ear left" else 1
                        self.assertTrue(all(rest[i][0] * side > 0.2 for i in moved))

    def test_only_the_swinging_diagonal_pair_lifts_its_soles(self):
        for animal in ("sheep", "goat"):
            with self.subTest(animal=animal):
                doc, data = glb(animal)
                mesh = doc["meshes"][0]
                prim = mesh["primitives"][0]
                rest = float_vectors(doc, data, prim["attributes"]["POSITION"], 3)
                for name in ("Lift left pair", "Lift right pair"):
                    key = mesh["extras"]["targetNames"].index(name)
                    raised = rest.copy()
                    apply_pose(doc, data, raised, prim["targets"][key]["POSITION"])
                    for (x, y, z), posed in zip(rest, raised):
                        if y < 0.012:
                            left_front_or_right_hind = (x < 0) == (z > 0)
                            if left_front_or_right_hind == (name == "Lift left pair"):
                                self.assertGreater(posed[1] - y, 0.075)
                            else:
                                self.assertAlmostEqual(posed[1], y)

    def test_food_unfolds_from_a_pin_inside_both_animals_lips(self):
        for name in ("sheep", "goat"):
            with self.subTest(asset=name):
                doc, data = glb(name)
                mesh = doc["meshes"][0]
                prim = mesh["primitives"][0]
                rest = float_vectors(doc, data, prim["attributes"]["POSITION"], 3)
                posed = rest.copy()
                key = mesh["extras"]["targetNames"].index("Mouthful")
                apply_pose(doc, data, posed, prim["targets"][key]["POSITION"])
                food = [(a, b) for a, b in zip(rest, posed) if math.dist(a, b) > 0.05]
                self.assertGreater(len(food), 12)
                self.assertLess(max(a[0] for a, _ in food) - min(a[0] for a, _ in food), 0.009)
                self.assertGreater(max(b[0] for _, b in food), 0.35)
                self.assertGreater(max(b[2] - a[2] for a, b in food), 0.32)

    def test_browsing_removes_three_layers_and_leaves_a_low_remnant(self):
        for name, height in [
            ("bramble", 0.11),
            ("thistle", 0.084),
            ("scrub", 0.10),
            ("seaweed", 0.055),
        ]:
            with self.subTest(plant=name):
                doc, data = glb(name)
                (mesh,) = doc["meshes"]
                (prim,) = mesh["primitives"]
                self.assertEqual(
                    mesh["extras"]["targetNames"], ["Tips", "Shoots", "Stems"]
                )
                points = float_vectors(doc, data, prim["attributes"]["POSITION"], 3)
                vertex_indices = doc["accessors"][prim["indices"]]
                triangles = indices(doc, data, vertex_indices, vertex_indices["count"])
                area, _ = surface(points, triangles)
                for target in prim["targets"]:
                    apply_pose(doc, data, points, target["POSITION"])
                    remaining, top = surface(points, triangles)
                    self.assertLess(remaining, 0.95 * area)
                    area = remaining
                self.assertGreater(area, 0.008)
                self.assertLess(top, height)

    def test_particles_use_the_four_meshes_in_bevys_order(self):
        doc, _ = glb("browse_clippings")
        self.assertEqual(
            [m["name"] for m in doc["meshes"]],
            [
                "01 Blackberry",
                "02 Pine needle pair",
                "03 Thistledown",
                "04 Wrack fork",
                "05 Dandelion stem",
                "06 Rose thorn cutting",
            ],
        )
