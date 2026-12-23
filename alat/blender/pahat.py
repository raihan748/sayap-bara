"""Memahat makhluk dan tokoh di Blender: bentuk halus dari bidang jarak, rincian dibakar ke tekstur, rangka dan geraknya ikut diekspor.

Satu model punya bagian (`rantai`, `elips`, `kotak`, ...). Tiap bagian menempel di satu tulang dan memakai satu bahan.
Bahan punya fungsi `rinci` (tinggi ukiran permukaan) dan `warna`. Sumbu Blender: x kanan, -y depan, z atas.
"""
import pyopenvdb as vdb
from mathutils import Euler, Quaternion

from umum import *

F = np.float32
_acak = np.random.default_rng(7).random(4096).astype(F)


def satuan(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)


def derau(P):
    """Derau halus 0..1."""
    P = np.asarray(P, F)
    i = np.floor(P)
    f = P - i
    f = f * f * f * (f * (f * 6 - 15) + 10)
    x, y, z = (i[:, k].astype(np.int64) for k in range(3))
    h = lambda a, b, c: _acak[((x + a) * 73856093 ^ (y + b) * 19349663 ^ (z + c) * 83492791) & 4095]
    fx, fy, fz = f.T
    g = lambda c: (h(0, 0, c) * (1 - fx) + h(1, 0, c) * fx) * (1 - fy) + (h(0, 1, c) * (1 - fx) + h(1, 1, c) * fx) * fy
    return g(0) * (1 - fz) + g(1) * fz


def awan(P, n=4):
    r, a, t = 0, .5, 0
    for k in range(n):
        r, t = r + a * derau(P * F(2 ** k) + F(17.3 * k)), t + a
        a *= .5
    return r / t


def gurat(P, n=3):
    """Punggung tajam 0..1, untuk urat dan kerut."""
    r, a, t = 0, .5, 0
    for k in range(n):
        r, t = r + a * (1 - np.abs(2 * derau(P * F(2 ** k) + F(9.1 * k)) - 1)), t + a
        a *= .5
    return r / t


def sel(P, goyang=.9):
    """Jarak ke inti sel terdekat dan kedua, untuk retakan, sisik, dan pori."""
    P = np.asarray(P, F)
    i = np.floor(P)
    f = P - i
    a = np.full(len(P), 9, F)
    b = a.copy()
    x, y, z = (i[:, k].astype(np.int64) for k in range(3))
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            for dz in (-1, 0, 1):
                h = ((x + dx) * 73856093 ^ (y + dy) * 19349663 ^ (z + dz) * 83492791)
                q = [d + .5 + goyang * (_acak[(h * m + 11 * m) & 4095] - .5) - f[:, k] for k, (d, m) in enumerate(((dx, 1), (dy, 31), (dz, 57)))]
                d = q[0] ** 2 + q[1] ** 2 + q[2] ** 2
                b = np.minimum(b, np.maximum(a, d))
                a = np.minimum(a, d)
    return np.sqrt(a), np.sqrt(b)


def smin(a, b, k):
    if k <= 0:
        return np.minimum(a, b)
    h = np.maximum(k - np.abs(a - b), 0) / k
    return np.minimum(a, b) - h * h * k * .25


def tangga(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def rgb(h):
    return np.array(linear(h), F)


def lebur(a, b, t):
    return a + (b - a) * np.asarray(t, F)[..., None]


def poros(arah, acuan=(0, 0, 1)):
    """Matriks 3x3: kolom z = arah."""
    z = satuan(np.array(arah, float))
    x = np.cross(acuan, z)
    if np.linalg.norm(x) < 1e-3:
        x = np.cross((0, 1, 0), z)
    x = satuan(x)
    return np.stack([x, np.cross(z, x), z], 1)


def putar(x=0, y=0, z=0):
    return np.array(Euler((x, y, z)).to_matrix())


class Bagian:
    def __init__(s, f, lo, hi, tulang, bahan, k, kurang, lokal):
        s.f, s.lo, s.hi, s.tulang, s.bahan, s.k, s.kurang, s.lokal = f, np.array(lo, F), np.array(hi, F), tulang, bahan, k, kurang, lokal


class Pahat:
    def __init__(s, nama):
        s.nama, s.p, s.tulang, s.no, s.bahan, s.tambahan = nama, [], [], {}, {}, []

    # ---------- rangka
    def sendi(s, nama, induk, pos):
        s.no[nama] = len(s.tulang)
        s.tulang.append((nama, s.no[induk] if induk else -1, tuple(float(x) for x in pos)))
        return nama

    # ---------- bentuk
    def fungsi(s, f, lo, hi, tulang, bahan, k=.03, kurang=False, lokal=None):
        t = tulang if callable(tulang) else (lambda P, n=s.no[tulang]: np.full(len(P), n))
        s.p.append(Bagian(f, lo, hi, t, bahan, k, kurang, lokal or (lambda P: np.concatenate([P, np.zeros((len(P), 2), F)], 1))))
        s.p[-1].semua = sorted({s.no[tulang]} if not callable(tulang) else tulang.semua)

    def rantai(s, titik, jari, tulang, bahan, k=.03, kurang=False, pipih=None):
        """Pipa berjari-jari berubah. `tulang` satu nama atau satu per ruas."""
        A = np.array(titik, F)
        r = np.array(jari if np.ndim(jari) else [jari] * len(A), F)
        n = len(A) - 1
        tl = [s.no[t] for t in (tulang if isinstance(tulang, (list, tuple)) else [tulang] * n)]
        pj = np.concatenate([[0], np.cumsum(np.linalg.norm(A[1:] - A[:-1], axis=1))])
        M = [poros(A[i + 1] - A[i], (.13, .21, .97)).astype(F) for i in range(n)]

        def ruas(P):
            D, I, Tt = np.full(len(P), 99, F), np.zeros(len(P), int), np.zeros(len(P), F)
            for i in range(n):
                ab = A[i + 1] - A[i]
                q = P - A[i]
                t = np.clip(q @ ab / max(ab @ ab, 1e-9), 0, 1)
                q = q - t[:, None] * ab
                if pipih is not None:
                    m, z = pipih
                    q = q + (q @ np.array(m, F))[:, None] * np.array(m, F) * F(z - 1)
                d = np.sqrt((q * q).sum(1)) - (r[i] + (r[i + 1] - r[i]) * t)
                g = d < D
                D[g], I[g], Tt[g] = d[g], i, t[g]
            return D, I, Tt

        def lokal(P):
            _, I, t = ruas(P)
            L = np.zeros((len(P), 5), F)
            for i in range(n):
                g = I == i
                if g.any():
                    q = (P[g] - A[i]) @ M[i]
                    L[g, 0], L[g, 1], L[g, 2] = q[:, 0], q[:, 1], pj[i] + t[g] * (pj[i + 1] - pj[i])
                    L[g, 3], L[g, 4] = np.arctan2(q[:, 1], q[:, 0]), r[i] + (r[i + 1] - r[i]) * t[g]
            return L
        tb = lambda P: np.array(tl)[ruas(P)[1]]
        tb.semua, tb.ruas = set(tl), (A, r, tl)
        s.fungsi(lambda P: ruas(P)[0], (A - r[:, None]).min(0), (A + r[:, None]).max(0), tb, bahan, k, kurang, lokal)

    def elips(s, c, r, tulang, bahan, k=.03, R=None, kurang=False):
        c, r = np.array(c, F), np.array(r if np.ndim(r) else [r] * 3, F)
        R = np.eye(3, dtype=F) if R is None else np.array(R, F)

        def f(P):
            q = (P - c) @ R
            a, b = np.linalg.norm(q / r, axis=1), np.linalg.norm(q / (r * r), axis=1)
            return a * (a - 1) / np.maximum(b, 1e-6)
        e = np.abs(R) @ r
        s.fungsi(f, c - e, c + e, tulang, bahan, k, kurang, lambda P: np.concatenate([(P - c) @ R, np.zeros((len(P), 2), F)], 1))

    def kotak(s, c, h, tulang, bahan, k=.02, R=None, bulat=.02, kurang=False):
        c, h = np.array(c, F), np.array(h, F)
        R = np.eye(3, dtype=F) if R is None else np.array(R, F)

        def f(P):
            q = np.abs((P - c) @ R) - h + F(bulat)
            return np.linalg.norm(np.maximum(q, 0), axis=1) + np.minimum(q.max(1), 0) - F(bulat)
        e = np.abs(R) @ h
        s.fungsi(f, c - e, c + e, tulang, bahan, k, kurang, lambda P: np.concatenate([(P - c) @ R, np.zeros((len(P), 2), F)], 1))

    def cincin(s, c, R1, r, tulang, bahan, k=.02, R=None, pipih=1.0, kurang=False):
        c = np.array(c, F)
        R = np.eye(3, dtype=F) if R is None else np.array(R, F)

        def f(P):
            q = (P - c) @ R
            return np.sqrt((np.sqrt(q[:, 0] ** 2 + q[:, 1] ** 2) - F(R1)) ** 2 + (q[:, 2] * F(pipih)) ** 2) - F(r)
        e = np.abs(R) @ np.array([R1 + r, R1 + r, r / pipih], F)
        s.fungsi(f, c - e, c + e, tulang, bahan, k, kurang, lambda P: np.concatenate([(P - c) @ R, np.zeros((len(P), 2), F)], 1))

    # ---------- bidang jarak
    def jarak(s, P, tepi=.02, rinci=True, siapa=False):
        P = np.asarray(P, F)
        d, m, b = np.full(len(P), 1, F), np.full(len(P), -1), np.full(len(P), 1, F)
        for i, p in enumerate(s.p):
            e = F(tepi + p.k)
            g = np.flatnonzero(((P > p.lo - e) & (P < p.hi + e)).all(1))
            if not len(g):
                continue
            x = p.f(P[g]).astype(F)
            if p.kurang:
                if p.bahan is not None:
                    kena = -x > d[g] - F(.004)
                    m[g[kena]] = i
                b[g] = np.maximum(b[g], -x)
                d[g] = -smin(-d[g], x, p.k)
            else:
                dekat = x < b[g]
                m[g[dekat]], b[g[dekat]] = i, x[dekat]
                d[g] = smin(d[g], x, p.k)
        if rinci:
            for i in np.unique(m):
                if i < 0 or not s.p[i].bahan:
                    continue
                g = np.flatnonzero((m == i) & (np.abs(d) < tepi * 2 + .05))
                f = s.bahan[s.p[i].bahan][0]
                if len(g) and f:
                    d[g] -= f(P[g], s.p[i].lokal(P[g])).astype(F)
        return (d, m) if siapa else d

    def arah(s, P, e, rinci=True):
        e = F(e)
        N = 0
        for k in ((1, -1, -1), (-1, -1, 1), (-1, 1, -1), (1, 1, 1)):
            k = np.array(k, F)
            N = N + k * s.jarak(P + k * e, .02, rinci)[:, None]
        return satuan(N)

    def _potong(s, f, P, n=400000):
        return np.concatenate([f(P[i:i + n]) for i in range(0, len(P), n)])

    def jaring(s, langkah):
        """Permukaan rinci sebagai mesh Blender."""
        lo = np.min([p.lo for p in s.p if not p.kurang], 0) - .05
        hi = np.max([p.hi for p in s.p if not p.kurang], 0) + .05
        B = 8
        nb = np.ceil((hi - lo) / langkah / B).astype(int)
        g = np.stack(np.meshgrid(*[np.arange(n) for n in nb], indexing="ij"), -1).reshape(-1, 3)
        r = B * langkah
        dc = s._potong(lambda P: s.jarak(P, r * 1.2, False), lo + (g + .5) * r)
        padat = np.repeat(np.repeat(np.repeat(np.where(dc < 0, -1, 1).astype(F).reshape(nb), B, 0), B, 1), B, 2)
        aktif = g[np.abs(dc) < r * .87 + .06]
        o = np.stack(np.meshgrid(*[np.arange(B)] * 3, indexing="ij"), -1).reshape(-1, 3)
        for i in range(0, len(aktif), 700):
            G = (aktif[i:i + 700, None] * B + o).reshape(-1, 3)
            padat[G[:, 0], G[:, 1], G[:, 2]] = np.clip(s.jarak(lo + G * F(langkah), .03), -1, 1)
        kisi = vdb.FloatGrid(1.0)
        kisi.copyFromArray(padat)
        P, T, Q = kisi.convertToPolygons(0.0, 0.0)
        P = lo + np.asarray(P) * langkah
        muka = [tuple(q) for q in np.asarray(Q)] + [tuple(t) for t in np.asarray(T)]
        me = bpy.data.meshes.new(s.nama)
        me.from_pydata(P.tolist(), [], muka)
        me.validate()
        ob = bpy.data.objects.new(s.nama, me)
        bpy.context.scene.collection.objects.link(ob)
        n = np.empty(len(me.polygons) * 3)
        c = n.copy()
        me.polygons.foreach_get("normal", n)
        me.polygons.foreach_get("center", c)
        pilih = np.random.default_rng(1).integers(0, len(me.polygons), 400)
        if (n.reshape(-1, 3)[pilih] * s.arah(c.reshape(-1, 3)[pilih], .01, False)).sum(1).mean() < 0:
            me.flip_normals()
        return ob

    def permukaan(s, P, N, halus_ao=1.0):
        """Warna, pijar, kasar, dan celah di titik-titik permukaan."""
        d, m = s.jarak(P, .03, False, True)
        ao, w = 0, 0
        for h, b in ((.02, 1), (.05, .8), (.12, .6), (.28, .4)):
            h *= halus_ao
            ao, w = ao + b * np.clip((h - s.jarak(P + N * F(h), h, False)) / h, 0, 1), w + b
        ao = np.clip(1 - 1.15 * ao / w, .08, 1)
        W, E, K = np.full((len(P), 3), .5, F), np.zeros(len(P), F), np.full(len(P), .8, F)
        for i in np.unique(m):
            if i < 0 or not s.p[i].bahan:
                continue
            g = m == i
            f, warna = s.bahan[s.p[i].bahan]
            L = s.p[i].lokal(P[g])
            c, e, k = warna(P[g], L, N[g], ao[g], f(P[g], L) if f else np.zeros(g.sum(), F))
            W[g], E[g], K[g] = c, e, k
        return np.clip(W, 0, 1), np.clip(E, 0, 1), np.clip(K, 0, 1), ao

    def bobot(s, P, lembut):
        """Empat tulang terdekat tiap titik."""
        D = np.full((len(P), len(s.tulang)), 9, F)
        for p in s.p:
            if p.kurang:
                continue
            if hasattr(p.tulang, "ruas"):
                A, r, tl = p.tulang.ruas
                for i, t in enumerate(tl):
                    ab = A[i + 1] - A[i]
                    q = P - A[i]
                    u = np.clip(q @ ab / max(ab @ ab, 1e-9), 0, 1)
                    D[:, t] = np.minimum(D[:, t], np.linalg.norm(q - u[:, None] * ab, axis=1) - (r[i] + (r[i + 1] - r[i]) * u))
            else:
                t = p.semua[0]
                D[:, t] = np.minimum(D[:, t], np.maximum(p.f(P.astype(F)), -.2))
        D = np.maximum(D, 0)
        w = np.exp(-((D - D.min(1, keepdims=True)) / lembut) ** 2 * 2)
        T = np.argsort(-w, 1)[:, :4]
        w = np.take_along_axis(w, T, 1)
        w[w < .03] = 0
        w = np.round(w / w.sum(1, keepdims=True) * 255)
        w[:, 0] += 255 - w.sum(1)
        return T.astype(np.uint8), w.astype(np.uint8)


# ---------- gerak
def kunci(t, daftar):
    """Nilai mulus lewat beberapa titik (waktu, nilai)."""
    for (a, x), (b, y) in zip(daftar, daftar[1:]):
        if t <= b:
            u = min(1, max(0, (t - a) / (b - a)))
            return x + (y - x) * u * u * (3 - 2 * u)
    return daftar[-1][1]


def klip(p, nama, lama, fps, f):
    """`f(t)` mengembalikan {tulang: (rx, ry, rz)} sudut Blender dalam radian; kunci 'geser' menggeser tulang pertama."""
    n = int(round(lama * fps)) + 1
    Q, G = np.zeros((n, len(p.tulang), 4)), np.zeros((n, 3))
    Q[:, :, 3] = 1
    for i in range(n):
        for t, r in f(i / (n - 1)).items():
            if t == "geser":
                G[i] = r
            elif t in p.no:
                q = Euler(r, "XYZ").to_quaternion() if len(r) == 3 else r
                Q[i, p.no[t]] = (q.x, q.y, q.z, q.w)
    return nama, fps, Q, G


def tulis_gerak(berkas, daftar):
    """Tempel rekaman gerak di ujung berkas model."""
    keluar = [b"GRK1", struct.pack("<I", len(daftar))]
    for nama, fps, Q, G in daftar:
        q = np.stack([Q[..., 0], Q[..., 2], -Q[..., 1], Q[..., 3]], -1)
        keluar.append(nama.encode()[:8].ljust(8, b"\0") + struct.pack("<If", len(Q), fps))
        keluar.append(np.round(q * 32767).astype(np.int16).tobytes())
        keluar.append(np.stack([G[:, 0], G[:, 2], -G[:, 1]], -1).astype(np.float32).tobytes())
    with open(os.path.join(JADI, berkas), "ab") as f:
        f.write(b"".join(keluar))


def rangka(p, ob, klips, T, B):
    """Rangka dan gerak yang sama di dalam berkas .blend."""
    arm = bpy.data.armatures.new(p.nama + "_rangka")
    a = bpy.data.objects.new(p.nama + "_rangka", arm)
    bpy.context.scene.collection.objects.link(a)
    bpy.context.view_layer.objects.active = a
    bpy.ops.object.mode_set(mode="EDIT")
    anak = {}
    for i, (_, k, q) in enumerate(p.tulang):
        anak.setdefault(k, []).append(q)
    for i, (n, k, q) in enumerate(p.tulang):
        e = arm.edit_bones.new(n)
        e.head = q
        u = anak.get(i, [None])[0]
        e.tail = u if u and (Vector(u) - Vector(q)).length > .02 else Vector(q) + Vector((0, 0, .06))
        if k >= 0:
            e.parent = arm.edit_bones[p.tulang[k][0]]
    bpy.ops.object.mode_set(mode="OBJECT")
    for i, (n, _, _) in enumerate(p.tulang):
        g = ob.vertex_groups.new(name=n)
        for s in range(4):
            for v in np.flatnonzero((T[:, s] == i) & (B[:, s] > 0)):
                g.add([int(v)], B[v, s] / 255, "ADD")
    m = ob.modifiers.new("rangka", "ARMATURE")
    m.object = a
    ob.parent = a
    a.animation_data_create()
    for nama, fps, Q, G in klips:
        act = bpy.data.actions.new(f"{p.nama}_{nama}")
        act.use_fake_user = True
        for i, (n, _, _) in enumerate(p.tulang):
            if np.abs(Q[:, i, :3]).max() < 1e-5:
                continue
            R = arm.bones[n].matrix_local.to_3x3().to_quaternion()
            q = [R.inverted() @ Quaternion((x[3], x[0], x[1], x[2])) @ R for x in Q[:, i]]
            for c in range(4):
                fc = act.fcurves.new(f'pose.bones["{n}"].rotation_quaternion', index=c)
                fc.keyframe_points.add(len(q))
                fc.keyframe_points.foreach_set("co", np.array([(j * 24 / fps + 1, v[c]) for j, v in enumerate(q)]).ravel())
        a.animation_data.action = act
    bpy.context.scene.render.fps = 24


# ---------- dari pahatan ke model game
def raster(U, tri, n):
    """Segitiga mana yang mengisi tiap piksel, dengan bobot sudutnya."""
    siapa, bob, tindih = np.full((n, n), -1), np.zeros((n, n, 3), F), set()
    X = U * n - .5
    for i, t in enumerate(tri):
        a, b, c = X[t]
        lo, hi = np.maximum(np.floor(np.minimum(np.minimum(a, b), c) - 1).astype(int), 0), np.minimum(np.ceil(np.maximum(np.maximum(a, b), c) + 1).astype(int), n - 1)
        if (hi < lo).any():
            continue
        x, y = np.meshgrid(np.arange(lo[0], hi[0] + 1), np.arange(lo[1], hi[1] + 1))
        D = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
        if abs(D) < 1e-9:
            continue
        v = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / D
        w = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / D
        u = 1 - v - w
        g = (u > -.02) & (v > -.02) & (w > -.02)
        dalam = (u > .06) & (v > .06) & (w > .06)
        lama = siapa[y[dalam], x[dalam]]
        if (lama >= 0).any():
            tindih.update((int(i), *(int(j) for j in np.unique(lama[lama >= 0]))))
        siapa[y[g], x[g]] = i
        bob[y[g], x[g]] = np.stack([u[g], v[g], w[g]], 1)
    return siapa, bob, tindih


def bagi_uv(ob, n):
    """Bentangkan UV; muka yang saling tindih dipisah menjadi pulau sendiri sampai habis."""
    me = ob.data
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=.004, area_weight=.6)
    for ke in range(4):
        bpy.ops.object.mode_set(mode="OBJECT")
        me.calc_loop_triangles()
        tl = np.empty(len(me.loop_triangles) * 3, int)
        me.loop_triangles.foreach_get("loops", tl)
        U = np.empty(len(me.loops) * 2, F)
        me.uv_layers.active.data.foreach_get("uv", U)
        tindih = raster(U.reshape(-1, 2), tl.reshape(-1, 3), n)[2]
        print("  tindih", len(tindih))
        if not tindih:
            return
        pilih = np.zeros(len(me.polygons), bool)
        pilih[[me.loop_triangles[i].polygon_index for i in tindih]] = True
        me.vertices.foreach_set("select", np.zeros(len(me.vertices), bool))
        me.edges.foreach_set("select", np.zeros(len(me.edges), bool))
        me.polygons.foreach_set("select", pilih)
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_mode(type="FACE")
        bpy.ops.uv.smart_project(angle_limit=(.7, .4, .12, .005)[ke], island_margin=.004, area_weight=0)
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.select_all(action="SELECT")
        bpy.ops.uv.average_islands_scale()
        bpy.ops.uv.pack_islands(margin=.004, rotate=True)
    bpy.ops.object.mode_set(mode="OBJECT")
    # sisa yang masih tindih: tiap segitiga mendapat petaknya sendiri di pita teratas
    me.calc_loop_triangles()
    tl = np.empty(len(me.loop_triangles) * 3, int)
    me.loop_triangles.foreach_get("loops", tl)
    tl = tl.reshape(-1, 3)
    U = np.empty(len(me.loops) * 2, F)
    me.uv_layers.active.data.foreach_get("uv", U)
    U = U.reshape(-1, 2)
    sisa = sorted(raster(U, tl, n)[2])
    if not sisa:
        return
    s = 1 / 56
    pita = math.ceil(len(sisa) / 56)
    U[:, 1] *= 1 - pita * s
    for i, j in enumerate(sisa):
        o = np.array((i % 56, 56 - pita + i // 56), F) * s
        U[tl[j]] = o + s * np.array(((.2, .2), (.8, .2), (.2, .8)), F)
    print("  petak sendiri", len(sisa))
    me.uv_layers.active.data.foreach_set("uv", U.ravel())


def lebarkan(G, isi, n=10):
    """Isi pinggiran pulau UV supaya tidak ada garis jahitan."""
    G, isi = G.copy(), isi.copy()
    for _ in range(n):
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            q = np.roll(isi, (dy, dx), (0, 1)) & ~isi
            G[q] = np.roll(G, (dy, dx), (0, 1))[q]
            isi |= q
    return G


def bakar(p, ob, n, eps):
    me = ob.data
    me.calc_loop_triangles()
    P = np.array([v.co for v in me.vertices], F)
    tl = np.empty(len(me.loop_triangles) * 3, int)
    me.loop_triangles.foreach_get("loops", tl)
    tl = tl.reshape(-1, 3)
    lv = np.empty(len(me.loops), int)
    me.loops.foreach_get("vertex_index", lv)
    U = np.empty(len(me.loops) * 2, F)
    me.uv_layers.active.data.foreach_get("uv", U)
    U = U.reshape(-1, 2)
    N = p._potong(lambda x: p.arah(x, .012, False), P)
    siapa, bob, _ = raster(U, tl, n)
    isi = siapa >= 0
    f, b = siapa[isi], bob[isi]
    v = lv[tl[f]]
    A = lambda X: (X[v] * b[:, :, None]).sum(1)
    q, n0 = A(P), satuan(A(N))
    # turunkan ke permukaan rinci
    for _ in range(3):
        q = q - n0 * np.clip(p._potong(lambda x: p.jarak(x, .05), q), -.04, .04)[:, None]
    nt = p._potong(lambda x: p.arah(x, eps), q)
    hasil = [p.permukaan(q[i:i + 300000], nt[i:i + 300000], p.ao) for i in range(0, len(q), 300000)]
    W, E, K, O = (np.concatenate(x) for x in zip(*hasil))
    # bingkai singgung yang sama dengan turunan layar di shader
    V, u = P[v], U[tl[f]]
    e1, e2, d1, d2 = V[:, 1] - V[:, 0], V[:, 2] - V[:, 0], u[:, 1] - u[:, 0], u[:, 2] - u[:, 0]
    fn = np.cross(e1, e2)
    D = np.maximum((fn * fn).sum(1), 1e-18)[:, None]
    g1, g2 = np.cross(e2, fn) / D, np.cross(fn, e1) / D
    gu, gv = g1 * d1[:, :1] + g2 * d2[:, :1], g1 * d1[:, 1:] + g2 * d2[:, 1:]
    rata = lambda g: g - n0 * (g * n0).sum(1, keepdims=True)
    gu, gv = rata(gu), rata(gv)
    s = 1 / np.maximum(np.sqrt(np.maximum((gu * gu).sum(1), (gv * gv).sum(1))), 1e-9)[:, None]
    Tg, Bg = gu * s, gv * s
    c = np.maximum((nt * n0).sum(1, keepdims=True), .3)
    m = nt / c - n0
    a, bb, cc, x, y = (Tg * Tg).sum(1), (Tg * Bg).sum(1), (Bg * Bg).sum(1), (m * Tg).sum(1), (m * Bg).sum(1)
    det = np.where(np.abs(a * cc - bb * bb) < 1e-6, 1e9, a * cc - bb * bb)
    nx, ny = np.clip((x * cc - y * bb) / det, -2, 2), np.clip((y * a - x * bb) / det, -2, 2)
    peta = np.zeros((n, n, 8), F)
    peta[isi] = np.concatenate([W ** (1 / 2.2), (.1 + .9 * E)[:, None], (nx * .25 + .5)[:, None], (ny * .25 + .5)[:, None], O[:, None], K[:, None]], 1)
    peta = lebarkan(peta, isi)
    kosong = peta[..., 3] < .05
    peta[kosong] = (.4, .4, .4, .1, .5, .5, 1, .8)
    return peta, N


def perbesar(z0, f, lebar=.03):
    """Bagian di atas `z0` dibesarkan `f` kali saat meringankan mesh dan membagi tekstur, lalu dikembalikan."""
    s = lambda z: 1 + (f - 1) * tangga(z0 - lebar, z0 + lebar, z)

    def maju(P):
        z = P[:, 2]
        return np.stack([P[:, 0] * s(z), P[:, 1] * s(z), np.where(z > z0, z0 + (z - z0) * f, z)], 1)

    def mundur(P):
        z = np.where(P[:, 2] > z0, z0 + (P[:, 2] - z0) / f, P[:, 2])
        return np.stack([P[:, 0] / s(z), P[:, 1] / s(z), z], 1)
    return maju, mundur


def dekatkan(c, jari, kuat):
    """Sama, tetapi memuai dari satu titik; hanya untuk pembagian tekstur."""
    c = np.array(c, F)
    return (lambda P: P + satuan(P - c * (1, 0, 1) - (0, .3, 0)) * kuat * np.exp(-((P - c) ** 2).sum(1) / jari ** 2)[:, None]), None


def panggang(p, segitiga, langkah, tekstur=1024, eps=.003, lembut=.05, besarkan=None, klips=(), berkas=None):
    """Pahatan -> mesh ringan, tekstur, rangka, gerak, berkas .blend."""
    bersih()
    ob = p.jaring(langkah)
    maju, mundur = besarkan or (None, None)

    def ubah(f):
        P = np.empty(len(ob.data.vertices) * 3, F)
        ob.data.vertices.foreach_get("co", P)
        ob.data.vertices.foreach_set("co", f(P.reshape(-1, 3)).astype(F).ravel())
        ob.data.update()
    if mundur:
        ubah(maju)
    m = ob.modifiers.new("ringan", "DECIMATE")
    ob.data.calc_loop_triangles()
    m.ratio = min(1, segitiga / len(ob.data.loop_triangles))
    m.use_collapse_triangulate = True
    terapkan(ob)
    if mundur:
        ubah(mundur)
    me = ob.data
    for f in me.polygons:
        f.use_smooth = True
    asli = np.empty(len(me.vertices) * 3, F)
    me.vertices.foreach_get("co", asli)
    if maju:  # bagian penting mendapat ruang tekstur lebih banyak
        ubah(maju)
    if not me.uv_layers:
        me.uv_layers.new(name="uv")
    bpy.context.view_layer.objects.active = ob
    ob.select_set(True)
    bagi_uv(ob, tekstur)
    me.vertices.foreach_set("co", asli)
    me.update()
    peta, N = bakar(p, ob, tekstur, eps)
    nama = berkas or p.nama
    simpan_webp(nama + "_warna", peta[..., :4], 84 if tekstur < 2048 else 76)
    if tekstur >= 2048:  # warna tajam, kemiringan cukup separuhnya
        peta = (peta[::2, ::2] + peta[1::2, ::2] + peta[::2, 1::2] + peta[1::2, 1::2]) / 4
    g = np.concatenate([np.concatenate([peta[..., 4], peta[..., 5]], 1), np.concatenate([peta[..., 6], peta[..., 7]], 1)], 0)
    simpan_webp(nama + "_arah", np.stack([g, g, g, np.ones_like(g)], -1), 70)
    P = asli.reshape(-1, 3)
    T, B = p.bobot(P, lembut)
    d = urai(ob, tulang=lambda o, v: (T[v], B[v]), normal=lambda PL, NL: p._potong(lambda x: p.arah(x, .012, False), PL.astype(F)))
    semua = [d]
    for f in p.tambahan:
        semua.append(f(p))
    nol = [x for x in semua if x is not None]
    n0, gab = 0, {}
    for x in nol:
        x["I"] = x["I"] + n0
        n0 += len(x["P"])
    for k in ("P", "N", "W", "U", "bahan", "pijar", "I", "C", "T", "B"):
        gab[k] = np.concatenate([x[k] for x in nol])
    gab["nama"] = p.nama
    tulis(nama + ".sbm", [gab], p.tulang)
    tulis_gerak(nama + ".sbm", klips)
    # bahan untuk .blend
    im = bpy.data.images.load(os.path.join(JADI, nama + "_warna.webp"))
    im.pack()
    mt = bpy.data.materials.new(p.nama)
    mt.use_nodes = True
    tx = mt.node_tree.nodes.new("ShaderNodeTexImage")
    tx.image = im
    kr, pt = mt.node_tree.nodes.new("ShaderNodeTexCoord"), mt.node_tree.nodes.new("ShaderNodeMapping")
    pt.inputs["Scale"].default_value[1] = -1  # berkas game membaca v dari atas
    mt.node_tree.links.new(kr.outputs["UV"], pt.inputs["Vector"])
    mt.node_tree.links.new(pt.outputs["Vector"], tx.inputs["Vector"])
    mt.node_tree.links.new(tx.outputs["Color"], mt.node_tree.nodes["Principled BSDF"].inputs["Base Color"])
    me.materials.append(mt)
    if klips:
        rangka(p, ob, klips, T, B)
    for i in bpy.data.images:
        i.filepath = "//" + os.path.basename(i.filepath)
    simpan(nama)


def intip(p, langkah, berkas, pandangan, ukuran=(900, 700), contoh=20, lembar=None):
    """Potret cepat pahatan dengan Cycles, sebelum dibakar."""
    bersih()
    ob = p.jaring(langkah)
    me = ob.data
    P = np.empty(len(me.vertices) * 3, F)
    me.vertices.foreach_get("co", P)
    P = P.reshape(-1, 3)
    N = p._potong(lambda x: p.arah(x, langkah * .6), P)
    W, E, K, O = (np.concatenate(x) for x in zip(*[p.permukaan(P[i:i + 300000], N[i:i + 300000], p.ao) for i in range(0, len(P), 300000)]))
    a = me.color_attributes.new("w", "FLOAT_COLOR", "POINT")
    a.data.foreach_set("color", np.concatenate([W * (.35 + .65 * O[:, None]), E[:, None]], 1).astype(F).ravel())
    r = me.attributes.new("k", "FLOAT", "POINT")
    r.data.foreach_set("value", K.astype(F))
    for f in me.polygons:
        f.use_smooth = True
    mt = bpy.data.materials.new("w")
    mt.use_nodes = True
    t, b = mt.node_tree, mt.node_tree.nodes["Principled BSDF"]
    q = t.nodes.new("ShaderNodeVertexColor")
    q.layer_name = "w"
    h = t.nodes.new("ShaderNodeAttribute")
    h.attribute_name = "k"
    t.links.new(q.outputs["Color"], b.inputs["Base Color"])
    t.links.new(q.outputs["Color"], b.inputs["Emission Color"])
    e = t.nodes.new("ShaderNodeMath")
    e.operation = "MULTIPLY"
    e.inputs[1].default_value = 4
    t.links.new(q.outputs["Alpha"], e.inputs[0])
    t.links.new(e.outputs[0], b.inputs["Emission Strength"])
    t.links.new(h.outputs["Fac"], b.inputs["Roughness"])
    me.materials.append(mt)
    for f in p.tambahan:
        x = f(p)
        mm = bpy.data.meshes.new("t")
        mm.from_pydata(x["P"].tolist(), [], x["I"].reshape(-1, 3).tolist())
        c = mm.color_attributes.new("w", "FLOAT_COLOR", "POINT")
        c.data.foreach_set("color", np.concatenate([x["W"], np.zeros((len(x["W"]), 1))], 1).astype(F).ravel())
        mm.materials.append(mt)
        bpy.context.scene.collection.objects.link(bpy.data.objects.new("t", mm))
    S = bpy.context.scene
    S.render.engine = "CYCLES"
    S.cycles.samples, S.cycles.use_denoising = contoh, True
    S.render.resolution_x, S.render.resolution_y = ukuran
    S.view_settings.view_transform = "AgX"
    dunia = bpy.data.worlds.new("d")
    dunia.use_nodes = True
    dunia.node_tree.nodes["Background"].inputs[0].default_value = (.42, .5, .66, 1)
    dunia.node_tree.nodes["Background"].inputs[1].default_value = .7
    S.world = dunia
    l = bpy.data.lights.new("s", "SUN")
    l.energy, l.angle, l.color = 4.2, .05, (1, .9, .76)
    lo = bpy.data.objects.new("s", l)
    lo.rotation_euler = (.85, .1, .75)
    S.collection.objects.link(lo)
    k = bpy.data.cameras.new("k")
    k.lens = 60
    ko = bpy.data.objects.new("k", k)
    S.collection.objects.link(ko)
    S.camera = ko
    foto = []
    for i, (dari, ke) in enumerate(pandangan):
        ko.location = dari
        ko.rotation_euler = (Vector(ke) - Vector(dari)).to_track_quat("-Z", "Y").to_euler()
        S.render.filepath = f"{berkas}_{i}.png"
        bpy.ops.render.render(write_still=True)
        foto.append(S.render.filepath)
    print("  potret", len(me.polygons), "muka", len(p.tulang), "tulang")
