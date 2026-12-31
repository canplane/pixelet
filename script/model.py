#!/usr/bin/env python3
# Makes the decor models that are pixelet's own, each a glb in asset/content/decor/<kind>/, and
# the one skin they share, asset/content/decor/skin.png. Run `make ingest-asset` afterward (asset/README.md).
#
#   ./script/model.py
#
# A glb unit is a world unit, 1.9 m at Seoul, +Y up and the origin at the middle of the base.
# A model is the same each time it is made: every number is drawn from its own name.

import json
import math
import os
import random
import struct
import zlib

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../asset/content/decor")

# ---- the skin: a row a swatch, dark to light along it ----

SHADE_CNT = 16
SQUARE_PX = 16
SKIN = {
    "bark": ((52, 43, 35), (112, 97, 80)),
    "pine_bark": ((66, 42, 32), (142, 96, 72)),
    "zelkova": ((30, 40, 18), (104, 118, 52)),
    "maple": ((40, 44, 18), (134, 128, 56)),
    "ginkgo": ((74, 60, 20), (178, 146, 56)),
    "pine": ((22, 33, 20), (76, 94, 52)),
    "rubber": ((14, 14, 15), (44, 44, 46)),
    "metal": ((70, 72, 75), (190, 192, 196)),
    "glass": ((10, 13, 16), (52, 62, 70)),
    "headlight": ((170, 176, 182), (244, 246, 248)),
    "taillight": ((84, 10, 10), (176, 24, 20)),
    "white": ((150, 151, 152), (232, 233, 232)),
    "black": ((12, 13, 15), (48, 50, 54)),
    "silver": ((92, 95, 99), (168, 171, 175)),
    "gray": ((44, 47, 51), (96, 100, 105)),
    "orange": ((124, 58, 14), (214, 112, 32)),
    "blue": ((22, 40, 72), (52, 84, 136)),
}


def png(path):
    rows = []
    for dark, light in SKIN.values():
        line = b"".join(
            bytes(round(a + (b - a) * k / (SHADE_CNT - 1)) for a, b in zip(dark, light)) * SQUARE_PX
            for k in range(SHADE_CNT)
        )
        rows += [b"\0" + line] * SQUARE_PX

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    hdr = struct.pack(">IIBBBBB", SHADE_CNT * SQUARE_PX, len(SKIN) * SQUARE_PX, 8, 2, 0, 0, 0)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", hdr))
        f.write(chunk(b"IDAT", zlib.compress(b"".join(rows), 9)) + chunk(b"IEND", b""))


def uv(swatch, shade):
    """The middle of a swatch's square at `shade`, from 0, dark, to 1."""
    k = min(max(round(shade * (SHADE_CNT - 1)), 0), SHADE_CNT - 1)
    return ((k + 0.5) / SHADE_CNT, (list(SKIN).index(swatch) + 0.5) / len(SKIN))


# ---- vectors ----


def add(a, b, k=1.0):
    return tuple(x + y * k for x, y in zip(a, b))


def sub(a, b):
    return add(a, b, -1.0)


def cross(a, b):
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def unit(a):
    n = math.sqrt(dot(a, a)) or 1.0
    return tuple(x / n for x in a)


def tangents(n):
    """Two directions across `n`."""
    u = unit(cross(n, (0.0, 1.0, 0.0) if abs(n[1]) < 0.9 else (1.0, 0.0, 0.0)))
    return u, cross(n, u)


# ---- a mesh ----


class Mesh:
    """A mesh whose vertices each ride one joint: 0, the model's own, or a part's that turns."""

    def __init__(self):
        self.v, self.i = [], []
        # Where each part's joint stands, from joint 1 on, and the joint each vertex rides.
        self.joints, self.vertex_joints = [], []
        self.joint = 0

    def vertex(self, p, n, t):
        self.v.append((*p, *unit(n), *t))
        self.vertex_joints.append(self.joint)
        return len(self.v) - 1

    def tube(self, line, radii, sides, swatch):
        """A bent tube along `line`, its shade streaked around it."""
        rings = []
        for k, p in enumerate(line):
            a, b = line[max(k - 1, 0)], line[min(k + 1, len(line) - 1)]
            u, w = tangents(unit(sub(b, a)))
            ring = []
            for s in range(sides):
                t = 2 * math.pi * s / sides
                n = add(tuple(x * math.cos(t) for x in u), w, math.sin(t))
                ring.append(self.vertex(add(p, n, radii[k]), n, uv(swatch, 0.35 + 0.45 * ((s * 5) % 3) / 2)))
            rings.append(ring)
        for lo, hi in zip(rings, rings[1:]):
            for s in range(sides):
                a, b, c, d = lo[s], lo[(s + 1) % sides], hi[(s + 1) % sides], hi[s]
                self.face((a, b, c))
                self.face((a, c, d))

    def face(self, triangle):
        """A triangle, wound to face the way its vertices' normals do."""
        a, b, c = (self.v[k] for k in triangle)
        n = cross(sub(b[:3], a[:3]), sub(c[:3], a[:3]))
        self.i += triangle if dot(n, add(add(a[3:6], b[3:6]), c[3:6])) >= 0 else (triangle[0], triangle[2], triangle[1])

    def quad(self, points, swatch, shades, n=None):
        """A flat face of four points in turn, its normal away from the model's middle."""
        if n is None:
            n = unit(cross(sub(points[1], points[0]), sub(points[2], points[0])))
            mid = tuple(sum(p[k] for p in points) / 4 for k in range(3))
            if dot(n, (mid[0], mid[1] - 0.35, mid[2] * 0.4)) < 0:
                n = tuple(-x for x in n)
        idxs = [self.vertex(p, n, uv(swatch, s)) for p, s in zip(points, shades)]
        self.face((idxs[0], idxs[1], idxs[2]))
        self.face((idxs[0], idxs[2], idxs[3]))

    def disc(self, c, r, side, swatch, shade, spokes=0):
        """A disc across X at `c`, facing `side`, every other of its slices dark by `spokes`."""
        n, cnt = (side, 0.0, 0.0), 20
        for k in range(cnt):
            a, b = (2 * math.pi * x / cnt for x in (k, k + 1))
            dark = shade - (0.5 if spokes and k % (cnt // spokes) >= cnt // spokes // 2 else 0)
            triangle = [c, add(c, (0, math.cos(a) * r, math.sin(a) * r)), add(c, (0, math.cos(b) * r, math.sin(b) * r))]
            self.face(tuple(self.vertex(p, n, uv(swatch, dark)) for p in triangle))

    def glb(self, path):
        n = len(self.v)
        lanes = [
            b"".join(struct.pack(f"<{end - off}f", *v[off:end]) for v in self.v)
            for off, end in ((0, 3), (3, 6), (6, 8))
        ]
        lanes.append(struct.pack(f"<{len(self.i)}H", *self.i))
        if self.joints:
            lanes.append(b"".join(struct.pack("<4B", j, 0, 0, 0) for j in self.vertex_joints))
            lanes.append(struct.pack("<4f", 1, 0, 0, 0) * n)
            # A joint's inverse bind takes its place back, so at rest the mesh stands as made.
            lanes.append(b"".join(struct.pack("<16f", 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, -x, -y, -z, 1) for x, y, z in [(0, 0, 0), *self.joints]))
        views, off = [], 0
        for k, lane in enumerate(lanes):
            views.append({"buffer": 0, "byteOffset": off, "byteLength": len(lane)})
            if k < 6:
                views[-1]["target"] = 34963 if k == 3 else 34962
            off += len(lane)
        body = b"".join(lanes)
        body += b"\0" * (-len(body) % 4)
        axes = list(zip(*(v[:3] for v in self.v)))
        gltf = {
            "asset": {"version": "2.0", "generator": "pixelet script/model.py"},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": [{"mesh": 0}],
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2}, "indices": 3}]}],
            "buffers": [{"byteLength": len(body)}],
            "bufferViews": views,
            "accessors": [
                {"bufferView": 0, "componentType": 5126, "count": n, "type": "VEC3", "min": [min(a) for a in axes], "max": [max(a) for a in axes]},
                {"bufferView": 1, "componentType": 5126, "count": n, "type": "VEC3"},
                {"bufferView": 2, "componentType": 5126, "count": n, "type": "VEC2"},
                {"bufferView": 3, "componentType": 5123, "count": len(self.i), "type": "SCALAR"},
            ],
        }
        if self.joints:
            cnt = len(self.joints) + 1
            gltf["scenes"][0]["nodes"] = [0, 1]
            gltf["nodes"] = [{"mesh": 0, "skin": 0}, {"children": list(range(2, cnt + 1))}] + [{"translation": p} for p in self.joints]
            gltf["skins"] = [{"joints": list(range(1, cnt + 1)), "inverseBindMatrices": 6}]
            gltf["meshes"][0]["primitives"][0]["attributes"].update(JOINTS_0=4, WEIGHTS_0=5)
            gltf["accessors"] += [
                {"bufferView": 4, "componentType": 5121, "count": n, "type": "VEC4"},
                {"bufferView": 5, "componentType": 5126, "count": n, "type": "VEC4"},
                {"bufferView": 6, "componentType": 5126, "count": cnt, "type": "MAT4"},
            ]
        text = json.dumps(gltf, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        with open(path, "wb") as f:
            f.write(struct.pack("<III", 0x46546C67, 2, 28 + len(text) + len(body)))
            f.write(struct.pack("<II", len(text), 0x4E4F534A) + text)
            f.write(struct.pack("<II", len(body), 0x004E4942) + body)


# ---- a tree ----


def sphere_dirs(cnt):
    """`cnt` directions spread evenly (Fibonacci's)."""
    for k in range(cnt):
        y = 1 - 2 * (k + 0.5) / cnt
        r, t = math.sqrt(1 - y * y), k * math.pi * (3 - math.sqrt(5))
        yield (r * math.cos(t), y, r * math.sin(t))


def crown(m, rng, lobes, swatch, spray_size, spray_density):
    """Lobes of leaves: a dark core in each, and over it sprays of leaves, none within another
    lobe. A spray is shaded by how high and how far out it stands, as less light finds the
    inside, and lit as the crown's own round form is."""
    lo = min(c[1] - r[1] for c, r in lobes)
    hi = max(c[1] + r[1] for c, r in lobes)
    mid = tuple(sum(c[k] for c, _ in lobes) / len(lobes) for k in range(3))

    def inside(p, but):
        return any(
            k != but and sum(((p[a] - c[a]) / r[a]) ** 2 for a in range(3)) < 0.72
            for k, (c, r) in enumerate(lobes)
        )

    for k, (c, r) in enumerate(lobes):
        # The core, a ball of 5 by 8.
        rings = []
        for a in range(6):
            t = math.pi * a / 5
            ring = []
            for b in range(8):
                s = 2 * math.pi * b / 8
                d = (math.sin(t) * math.cos(s), math.cos(t), math.sin(t) * math.sin(s))
                p = tuple(c[x] + r[x] * d[x] * 0.84 for x in range(3))
                ring.append(m.vertex(p, d, uv(swatch, 0.12 + 0.16 * (p[1] - lo) / (hi - lo))))
            rings.append(ring)
        for up, down in zip(rings, rings[1:]):
            for b in range(8):
                q = up[b], up[(b + 1) % 8], down[(b + 1) % 8], down[b]
                if up is not rings[0]:
                    m.face((q[0], q[1], q[2]))
                if down is not rings[-1]:
                    m.face((q[0], q[2], q[3]))
        area = 4 * math.pi * ((r[0] * r[1] * 2 + r[0] * r[2]) / 3)
        for d in sphere_dirs(round(area * spray_density)):
            d = unit(add(d, tuple(rng.gauss(0, 0.12) for _ in range(3))))
            out = rng.uniform(0.84, 1.1)
            p = tuple(c[x] + r[x] * d[x] * out for x in range(3))
            if inside(p, k):
                continue
            n = unit(add(add(d, unit(sub(p, mid)), 0.8), (0, 0.25, 0)))
            tilt = unit(add(d, tuple(rng.gauss(0, 0.45) for _ in range(3))))
            u, w = tangents(tilt)
            t = rng.uniform(0, 2 * math.pi)
            a = add(tuple(x * math.cos(t) for x in u), w, math.sin(t))
            b = cross(tilt, a)
            size = spray_size * rng.uniform(0.7, 1.35)
            shade = 0.2 + 0.42 * (p[1] - lo) / (hi - lo) + 0.9 * (out - 0.84) + rng.gauss(0, 0.09)
            # A spray: a leaf's outline, drooping to its tip.
            idxs = [
                m.vertex(add(add(p, a, x * size), add(tuple(y * size * e for e in b), (0, -drop * size, 0))), n, uv(swatch, shade + lit))
                for x, y, drop, lit in ((-0.9, 0, 0.1, -0.06), (0, 0.5, -0.05, 0.05), (1.0, 0, 0.35, 0.1), (0, -0.5, 0, -0.04))
            ]
            m.face((idxs[0], idxs[1], idxs[2]))
            m.face((idxs[0], idxs[2], idxs[3]))


def broadleaf(rng, height, swatch, spread):
    """A street's broadleaf: a trunk that parts under a crown of lobes."""
    m = Mesh()
    fork = height * 0.32
    lean = rng.uniform(-0.06, 0.06), rng.uniform(-0.06, 0.06)
    trunk = [(lean[0] * k, fork * k / 3, lean[1] * k) for k in range(4)]
    m.tube(trunk, [0.13, 0.095, 0.085, 0.08], 7, swatch="bark")
    lobes = [((0, height * 0.76, 0), (spread * 0.62, height * 0.22, spread * 0.62))]
    cnt = 6
    for k in range(cnt):
        t = 2 * math.pi * (k + rng.uniform(-0.25, 0.25)) / cnt
        y = height * rng.uniform(0.48, 0.66)
        c = (math.cos(t) * spread * 0.52, y, math.sin(t) * spread * 0.52)
        r = spread * rng.uniform(0.42, 0.54)
        lobes.append((c, (r, r * rng.uniform(0.75, 0.95), r)))
        m.tube([trunk[-1], add(trunk[-1], sub(c, trunk[-1]), 0.8)], [0.055, 0.02], 4, swatch="bark")
    crown(m, rng, lobes, swatch, 0.19, 20)
    return m


def pine(rng, height, bend):
    """A red pine: a bare bent trunk and flat pads of needles at its limbs' ends."""
    m = Mesh()
    trunk = [(bend * math.sin(k * 0.9), height * 0.9 * k / 6, bend * 0.6 * math.sin(k * 1.3 + 1)) for k in range(7)]
    trunk[0] = (0.0, 0.0, 0.0)
    m.tube(trunk, [0.12, 0.1, 0.09, 0.075, 0.06, 0.045, 0.02], 7, swatch="pine_bark")
    lobes = [(add(trunk[-1], (0, 0.05, 0)), (0.5, 0.24, 0.5))]
    for k in range(7):
        s = trunk[3 + k // 2]
        t = k * 2.4 + rng.uniform(-0.3, 0.3)
        reach = (0.68 - 0.07 * k) * rng.uniform(0.85, 1.1)
        c = add(s, (math.cos(t) * reach, 0.16, math.sin(t) * reach))
        r = 0.42 - 0.022 * k
        lobes.append((c, (r, r * 0.42, r)))
        m.tube([s, add(s, sub(c, s), 0.7), add(c, (0, -0.05, 0))], [0.04, 0.03, 0.012], 4, swatch="pine_bark")
    crown(m, rng, lobes, "pine", 0.16, 34)
    return m


# ---- a car ----


def height_at(stops, z):
    for (a, x), (b, y) in zip(stops, stops[1:]):
        if z <= b:
            return x + (y - x) * max(z - a, 0) / (b - a)
    return stops[-1][1]


def wheel(m, x, z, r):
    """The arch a wheel stands in, and the wheel, a part about its own middle."""
    side = math.copysign(1.0, x)
    m.disc((x + side * 0.004, r, z), r * 1.17, side, "rubber", 0.0)
    m.joints.append((x, r, z))
    m.joint = len(m.joints)
    ring = []
    for k in range(20):
        t = 2 * math.pi * k / 20
        n = (0.0, math.cos(t), math.sin(t))
        ring.append([m.vertex((x + side * o, r + n[1] * r, z + n[2] * r), n, uv("rubber", 0.5)) for o in (-0.1, 0.012)])
    for a, b in zip(ring, ring[1:] + ring[:1]):
        m.face((a[0], a[1], b[1]))
        m.face((a[0], b[1], b[0]))
    m.disc((x + side * 0.012, r, z), r, side, "rubber", 0.6)
    m.disc((x + side * 0.016, r, z), r * 0.68, side, "metal", 0.85, spokes=5)
    m.joint = 0


def car(paint, length, width, belt, cabin, roof, axles, r=0.17):
    """A car, its nose to +Z. `belt` is how high its body stands along it, from the tail to the
    nose, each a share of its length from its middle; `cabin` where its glass begins and ends at
    the belt and at the roof, tail first; `roof` how high that is."""
    m = Mesh()
    w, half = width / 2, length / 2
    sill = 0.1
    # The body, sections from tail to nose, each from one sill over to the other.
    grid = []
    cnt = 24
    for k in range(cnt + 1):
        q = k / cnt * 2 - 1
        q = math.copysign(1 - (1 - abs(q)) ** 1.5, q) * 0.5
        end = max(abs(q) - 0.42, 0) / 0.08
        z, b = q * length, height_at(belt, q)
        x = w * (1 - 0.16 * end * end)
        low = sill + 0.05 * end
        top = b - 0.05 * end * end
        right = [(x * 0.93, low), (x, low + 0.07), (x * 1.0, (low + top) * 0.5), (x * 0.965, top - 0.035), (x * 0.9, top), (x * 0.45, top + 0.014), (0.0, top + 0.02)]
        grid.append([(px, py, z) for px, py in right] + [(-px, py, z) for px, py in reversed(right[:-1])])
    span = len(grid[0])
    idxs = []
    for a, section in enumerate(grid):
        row = []
        for b, p in enumerate(section):
            du = sub(grid[min(a + 1, cnt)][b], grid[max(a - 1, 0)][b])
            dv = sub(section[min(b + 1, span - 1)], section[max(b - 1, 0)])
            n = unit(cross(du, dv))
            if dot(n, (p[0], p[1] - 0.25, 0)) < 0:
                n = tuple(-x for x in n)
            if a in (0, cnt):
                n = unit(add(n, (0, 0, math.copysign(1, p[2]))))
            under = b in (0, span - 1)
            row.append(m.vertex(p, n, uv("rubber" if under else paint, 0.2 if under else 0.72)))
        idxs.append(row)
    for a in range(cnt):
        for b in range(span - 1):
            m.face((idxs[a][b], idxs[a][b + 1], idxs[a + 1][b + 1]))
            m.face((idxs[a][b], idxs[a + 1][b + 1], idxs[a + 1][b]))
    # The tail and the nose, and what is on them.
    for a, s in ((0, -1.0), (cnt, 1.0)):
        section, n = grid[a], (0.0, 0.0, s)
        z = section[0][2]
        for b in range(span // 2 - 1):
            m.quad([section[b], section[b + 1], section[span - 2 - b], section[span - 1 - b]], paint, [0.6] * 4, n)
        m.face(tuple(m.vertex(section[b], n, uv(paint, 0.6)) for b in (span // 2 - 1, span // 2, span // 2 + 1)))
        lo, hi, x = section[0][1], section[4][1], section[2][0]
        out = z + s * 0.004
        lamp = "headlight" if s > 0 else "taillight"
        for e in (-1, 1):
            m.quad([(e * x * 0.55, hi - 0.1, out), (e * x * 0.97, hi - 0.08, out), (e * x * 0.95, hi - 0.03, out), (e * x * 0.55, hi - 0.05, out)], lamp, [0.7, 1, 1, 0.8], n)
        m.quad([(-x * 0.9, lo, out), (x * 0.9, lo, out), (x * 0.94, lo + 0.07, out), (-x * 0.94, lo + 0.07, out)], "rubber", [0.3] * 4, n)
        plate = out + s * 0.006
        m.quad([(-0.13, lo + 0.09, plate), (0.13, lo + 0.09, plate), (0.13, lo + 0.145, plate), (-0.13, lo + 0.145, plate)], "white", [0.9] * 4, n)
        if s > 0:
            m.quad([(-x * 0.5, hi - 0.12, out), (x * 0.5, hi - 0.12, out), (x * 0.5, hi - 0.05, out), (-x * 0.5, hi - 0.05, out)], "rubber", [0.2] * 4, n)
    # The cabin: glass around, posts at its corners and between its doors, and the roof.
    tail, back, front, nose = (q * length for q in cabin)
    base_y = {z: height_at(belt, z / length) - 0.01 for z in (tail, back, front, nose)}
    wb, wr = w * 0.9, w * 0.72
    for s in (-1.0, 1.0):
        base = lambda z: (s * wb, height_at(belt, z / length) - 0.01, z)
        eave = lambda z: (s * wr, roof - 0.025, z)
        m.quad([base(tail), base(nose), eave(front), eave(back)], "glass", [0.3, 0.3, 0.8, 0.8])

        def post(z0, z1, wide):
            p = [base(z0 - wide), base(z0 + wide), eave(z1 + wide), eave(z1 - wide)]
            m.quad([add(x, (s * 0.004, 0.001, 0)) for x in p], paint, [0.55] * 4)

        post(tail + 0.03, back + 0.02, 0.035)
        post(nose - 0.02, front - 0.02, 0.022)
        middle = (back + front) / 2 - 0.03
        post(middle, middle, 0.02)
        rail = [eave(back), eave(front), (s * wr * 0.9, roof, front - 0.03), (s * wr * 0.9, roof, back + 0.03)]
        m.quad(rail, paint, [0.7] * 4, unit((s, 1.0, 0)))
        # The door's seams and the mirror.
        for z in (nose - 0.1, middle, tail + 0.18):
            b = height_at(belt, z / length)
            line = [(s * (w + 0.004), sill + 0.09), (s * (w + 0.004), (sill + b) * 0.5), (s * (w * 0.965 + 0.004), b - 0.035)]
            for (xa, ya), (xb, yb) in zip(line, line[1:]):
                m.quad([(xa, ya, z - 0.004), (xa, ya, z + 0.004), (xb, yb, z + 0.004), (xb, yb, z - 0.004)], "rubber", [0.2] * 4, (s, 0.1, 0))
        z, y = nose - 0.12, base_y[nose] + 0.05
        for dx, n in ((0, (0, 0, -1.0)), (1, (0, 0, 1.0))):
            zz = z + dx * 0.05
            m.quad([(s * wb, y, zz), (s * (w + 0.07), y, zz), (s * (w + 0.07), y + 0.065, zz), (s * wb, y + 0.065, zz)], paint, [0.5] * 4, n)
        m.quad([(s * wb, y + 0.065, z), (s * (w + 0.07), y + 0.065, z), (s * (w + 0.07), y + 0.065, z + 0.05), (s * wb, y + 0.065, z + 0.05)], paint, [0.7] * 4, (0, 1.0, 0))
        m.quad([(s * (w + 0.07), y, z), (s * (w + 0.07), y, z + 0.05), (s * (w + 0.07), y + 0.065, z + 0.05), (s * (w + 0.07), y + 0.065, z)], paint, [0.6] * 4, (s, 0, 0))
        for a in axles:
            wheel(m, s * w, a * length, r)
    for z0, z1, dir in ((nose, front, 1.0), (tail, back, -1.0)):
        m.quad([(-wb, base_y[z0], z0), (wb, base_y[z0], z0), (wr, roof - 0.025, z1), (-wr, roof - 0.025, z1)], "glass", [0.25, 0.25, 0.85, 0.85], unit((0, 0.8, dir)))
        m.quad([(-wr, roof - 0.025, z1), (wr, roof - 0.025, z1), (wr * 0.9, roof, z1 - dir * 0.03), (-wr * 0.9, roof, z1 - dir * 0.03)], paint, [0.7] * 4, unit((0, 1.0, dir)))
    m.quad([(-wr * 0.9, roof, back + 0.03), (wr * 0.9, roof, back + 0.03), (wr * 0.9, roof, front - 0.03), (-wr * 0.9, roof, front - 0.03)], paint, [0.75] * 4, (0, 1.0, 0))
    return m


def sedan(_, paint):
    return car(paint, 2.5, 0.97, [(-0.5, 0.44), (-0.36, 0.5), (0.18, 0.47), (0.42, 0.4), (0.5, 0.35)], (-0.36, -0.2, 0.05, 0.22), 0.76, (-0.3, 0.3))


def suv(_, paint):
    return car(paint, 2.45, 1.0, [(-0.5, 0.54), (0.2, 0.54), (0.42, 0.49), (0.5, 0.42)], (-0.48, -0.4, 0.06, 0.22), 0.89, (-0.3, 0.3), 0.19)


def hatchback(_, paint):
    return car(paint, 2.0, 0.86, [(-0.5, 0.48), (0.24, 0.48), (0.44, 0.42), (0.5, 0.36)], (-0.48, -0.36, 0.1, 0.3), 0.8, (-0.31, 0.32), 0.155)


MODELS = {
    "tree/zelkova_a": (broadleaf, 4.6, "zelkova", 1.03),
    "tree/zelkova_b": (broadleaf, 3.8, "zelkova", 0.98),
    "tree/maple_a": (broadleaf, 3.4, "maple", 0.95),
    "tree/maple_b": (broadleaf, 2.8, "maple", 0.88),
    "tree/ginkgo": (broadleaf, 4.9, "ginkgo", 0.8),
    "tree/pine_a": (pine, 4.7, 0.12),
    "tree/pine_b": (pine, 3.9, 0.17),
    "car/sedan_white": (sedan, "white"),
    "car/sedan_black": (sedan, "black"),
    "car/taxi": (sedan, "orange"),
    "car/suv_silver": (suv, "silver"),
    "car/suv_gray": (suv, "gray"),
    "car/hatchback_blue": (hatchback, "blue"),
}

if __name__ == "__main__":
    png(os.path.join(OUT, "skin.png"))
    for name, (make, *args) in MODELS.items():
        path = os.path.join(OUT, f"{name}.glb")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        m = make(random.Random(name), *args)
        m.glb(path)
        x, y, z = (max(a) - min(a) for a in list(zip(*m.v))[:3])
        print(f"{name}: {len(m.i) // 3} triangles, {x:.2f} by {z:.2f}, {y:.2f} high")
