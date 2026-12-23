"""Alat bersama untuk membuat model Sayap Bara di Blender 4.2 dan mengekspornya ke .sbm.

Sumbu Blender: x kanan, -y depan, z atas. Sumbu game: x kanan, y atas, z depan.
Titik (x, y, z) Blender menjadi (x, z, -y) di game.
"""
import math
import os
import struct
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

AKAR = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUMBER = os.path.join(AKAR, "model", "sumber")
JADI = os.path.join(AKAR, "model", "jadi")

# nomor lapisan tekstur rincian; harus sama dengan sb_gambar/src/tekstur.rs
POLOS, RUMPUT, BATU, TANAH, HUTAN, SAWAH, SISIK, KAYU, JERAMI, UKIRAN, TENUN = -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9


def bersih():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def linear(h):
    """Warna #rrggbb menjadi linear."""
    h = h.lstrip("#")
    return tuple(pow(int(h[i:i + 2], 16) / 255, 2.2) for i in (0, 2, 4))


def campur(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def halus(a, b, x):
    t = min(1.0, max(0.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


class Rakit:
    """Merakit mesh sedikit demi sedikit. Tiap muka membawa warna, bahan, dan pijar."""

    def __init__(self):
        self.bm = bmesh.new()
        self.warna = self.bm.loops.layers.float_color.new("warna")
        self.uv = self.bm.loops.layers.uv.new("uv")
        self.bahan = self.bm.faces.layers.int.new("bahan")
        self.pijar = self.bm.faces.layers.float.new("pijar")

    def muka(self, titik, warna, bahan=POLOS, pijar=0.0, uv=None, licin=False):
        v = [p if isinstance(p, bmesh.types.BMVert) else self.bm.verts.new(p) for p in titik]
        f = self.bm.faces.new(v)
        f[self.bahan], f[self.pijar], f.smooth = bahan, pijar, licin
        for k, l in enumerate(f.loops):
            c = warna[k] if isinstance(warna, list) else warna
            l[self.warna] = (*c, 1.0)
            if uv:
                l[self.uv].uv = uv[k]
        return f

    def uv_kotak(self, muka, skala=1.0):
        """UV dari arah muka, dalam meter."""
        for f in muka:
            f.normal_update()
            n = f.normal
            for l in f.loops:
                p = l.vert.co
                if abs(n.z) > 0.8:
                    l[self.uv].uv = (p.x * skala, p.y * skala)
                elif abs(n.x) > abs(n.y):
                    l[self.uv].uv = (p.y * skala, p.z * skala)
                else:
                    l[self.uv].uv = (p.x * skala, p.z * skala)

    def kotak(self, pusat, ukuran, warna, bahan=POLOS, pijar=0.0, putar=0.0, tirus=1.0, lereng=0.0, alas=False):
        """Balok. `tirus` mengecilkan sisi atas, `lereng` membuat tepi miring kecil di atas."""
        x, y, z = (u / 2 for u in ukuran)
        m = Matrix.Translation(pusat) @ Matrix.Rotation(putar, 4, "Z")
        T = lambda a, b, c: self.bm.verts.new(m @ Vector((a, b, c)))
        lingkar = [[T(a * x, b * y, -z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]]
        if lereng:
            lingkar.append([T(a * x * tirus, b * y * tirus, z - lereng) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
            lingkar.append([T(a * (x * tirus - lereng), b * (y * tirus - lereng), z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
        else:
            lingkar.append([T(a * x * tirus, b * y * tirus, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
        M = []
        for a, b in zip(lingkar, lingkar[1:]):
            for i in range(4):
                M.append(self.muka([a[i], a[(i + 1) % 4], b[(i + 1) % 4], b[i]], warna, bahan, pijar))
        M.append(self.muka(lingkar[-1], warna, bahan, pijar))
        if alas:
            M.append(self.muka(lingkar[0][::-1], warna, bahan, pijar))
        self.uv_kotak(M)
        return M

    def tabung(self, titik, jari, sisi, warna, bahan=POLOS, tutup=False, licin=True, ulang=1.0):
        """Tabung mengikuti titik. `jari` satu angka atau daftar, `warna` satu warna atau fungsi(t)."""
        P = [Vector(p) for p in titik]
        jari = jari if isinstance(jari, (list, tuple)) else [jari] * len(P)
        sebelum, panjang, M = None, 0.0, []
        acuan = Vector((1, 0, 0)) if abs((P[-1] - P[0]).normalized().x) < 0.8 else Vector((0, 0, 1))
        for i, p in enumerate(P):
            arah = (P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)]).normalized()
            a = arah.cross(acuan).normalized()
            b = arah.cross(a)
            if i:
                panjang += (p - P[i - 1]).length
            ring = [self.bm.verts.new(p + (a * math.cos(k / sisi * math.tau) + b * math.sin(k / sisi * math.tau)) * jari[i]) for k in range(sisi)]
            w = warna(i / (len(P) - 1)) if callable(warna) else warna
            if sebelum:
                r0, w0, l0 = sebelum
                for k in range(sisi):
                    q = (k + 1) % sisi
                    u0, u1 = k / sisi * ulang, (k + 1) / sisi * ulang
                    M.append(self.muka([r0[k], r0[q], ring[q], ring[k]], [w0, w0, w, w], bahan, uv=[(u0, l0), (u1, l0), (u1, panjang), (u0, panjang)], licin=licin))
            sebelum = (ring, w, panjang)
        if tutup:
            M.append(self.muka(sebelum[0], sebelum[1], bahan))
        return M

    def jadi(self, nama, balik=True):
        me = bpy.data.meshes.new(nama)
        if balik:
            bmesh.ops.recalc_face_normals(self.bm, faces=self.bm.faces)
        self.bm.to_mesh(me)
        self.bm.free()
        o = bpy.data.objects.new(nama, me)
        bpy.context.scene.collection.objects.link(o)
        return o


def terapkan(o):
    """Terapkan semua modifier."""
    dg = bpy.context.evaluated_depsgraph_get()
    dg.update()
    me = bpy.data.meshes.new_from_object(o.evaluated_get(dg), preserve_all_data_layers=True, depsgraph=dg)
    o.modifiers.clear()
    o.data = me
    return o


def gabung(nama, daftar):
    bpy.ops.object.select_all(action="DESELECT")
    for o in daftar:
        o.select_set(True)
    bpy.context.view_layer.objects.active = daftar[0]
    bpy.ops.object.join()
    daftar[0].name = nama
    return daftar[0]


def arah_belahan(n, acak):
    """n arah merata di belahan bola +z, berbobot kosinus."""
    k = np.arange(n) + 0.5
    r, t = np.sqrt(k / n), k * 2.399963 + acak
    return np.stack([r * np.cos(t), r * np.sin(t), np.sqrt(1 - r * r)], 1)


def celah(titik, normal, pohon, jauh, n=24, lantai=None):
    """Seberapa terbuka tiap titik ke langit, 0..1."""
    hasil = np.ones(len(titik))
    D = [Vector(d) for d in arah_belahan(n, 0.3)]
    for i, (p, m) in enumerate(zip(titik, normal)):
        m = Vector(m)
        if m.length < 1e-6:
            continue
        q = m.to_track_quat("Z", "Y")
        asal, kena = Vector(p) + m * jauh * 0.012, 0.0
        for d in D:
            a = q @ d
            _, _, _, s = pohon.ray_cast(asal, a, jauh)
            if s is not None:
                kena += 1 - 0.6 * s / jauh
            elif lantai is not None and a.z < -0.02 and (asal.z - lantai) / -a.z < jauh:
                kena += 0.55 * (1 - (asal.z - lantai) / -a.z / jauh)
        hasil[i] = max(0.0, 1 - kena / n)
    return hasil


def urai(o, gelap=None, tulang=None, normal=None):
    """Ambil titik unik siap ekspor. `gelap(P,N)` memberi celah, `normal(P,N)` mengganti arah permukaan."""
    me = o.data
    me.calc_loop_triangles()
    nl = len(me.loops)
    tri = np.empty(len(me.loop_triangles) * 3, np.int32)
    me.loop_triangles.foreach_get("loops", tri)
    v = np.empty(nl, np.int32)
    me.loops.foreach_get("vertex_index", v)
    P = np.empty(len(me.vertices) * 3, np.float64)
    me.vertices.foreach_get("co", P)
    m = np.array(o.matrix_world)
    P = P.reshape(-1, 3) @ m[:3, :3].T + m[:3, 3]
    N = np.empty(nl * 3, np.float64)
    me.corner_normals.foreach_get("vector", N)
    N = N.reshape(-1, 3)
    W = np.ones((nl, 4))
    if "warna" in me.color_attributes:
        a = me.color_attributes["warna"]
        w = np.empty(len(a.data) * 4, np.float32)
        a.data.foreach_get("color", w)
        w = w.reshape(-1, 4)
        W = w if a.domain == "CORNER" else w[v]
        W = W.astype(np.float64)
    U = np.zeros((nl, 2))
    if me.uv_layers.active:
        u = np.empty(nl * 2, np.float32)
        me.uv_layers.active.data.foreach_get("uv", u)
        U = u.reshape(-1, 2).astype(np.float64)
    bahan, pijar = np.full(nl, -1.0), np.zeros(nl)
    muka = np.empty(nl, np.int32)
    for f in me.polygons:
        muka[f.loop_start:f.loop_start + f.loop_total] = f.index
    for nama, isi in (("bahan", bahan), ("pijar", pijar)):
        if nama in me.attributes:
            a = me.attributes[nama]
            if a.domain == "FACE":
                isi[:] = np.array([d.value for d in a.data])[muka]
            elif a.domain == "POINT":
                isi[:] = np.array([d.value for d in a.data])[v]
    PL = P[v]
    if normal is not None:
        N = normal(PL, N)
    kunci = np.concatenate([np.round(PL, 4), np.round(N, 2), np.round(W[:, :3], 3), np.round(U, 4), bahan[:, None], np.round(pijar[:, None], 2)], 1)
    _, pertama, balik = np.unique(kunci, axis=0, return_index=True, return_inverse=True)
    idx = balik.reshape(-1)[tri]
    # susun ulang menurut urutan pemakaian, lebih ramah GPU dan lebih kecil saat dikompres
    urut, ke = np.unique(idx, return_index=True)
    urut = urut[np.argsort(ke)]
    peta = np.empty(len(pertama), np.int64)
    peta[urut] = np.arange(len(urut))
    L = pertama[urut]
    d = dict(nama=o.name, P=PL[L], N=N[L], W=W[L, :3], U=U[L], bahan=bahan[L], pijar=pijar[L], I=peta[idx])
    d["C"] = gelap(d["P"], d["N"]) if gelap else np.ones(len(L))
    if tulang:
        d["T"], d["B"] = tulang(o, v[L])
    return d


def tulis(berkas, daftar, tulang=()):
    """`tulang`: (nama, nomor induk atau -1, posisi Blender)."""
    os.makedirs(JADI, exist_ok=True)
    k = lambda P: np.stack([P[:, 0], P[:, 2], -P[:, 1]], 1)
    b8 = lambda x: np.clip(np.round(x), -127, 127).astype(np.int8)
    u8 = lambda x: np.clip(np.round(x * 255), 0, 255).astype(np.uint8)
    keluar = [b"SBM1", struct.pack("<II", len(daftar), len(tulang))]
    for nama, induk, p in tulang:
        keluar.append(nama.encode()[:8].ljust(8, b"\0") + struct.pack("<i3f", induk, p[0], p[2], -p[1]))
    for d in daftar:
        P, N = k(d["P"]), k(d["N"])
        assert len(P) < 65536, d["nama"]
        kecil = P.min(0)
        besar = np.maximum(P.max(0) - kecil, 1e-6) / 65535
        us = max(1e-6, np.abs(d["U"]).max()) / 32767
        keluar.append(d["nama"].encode()[:24].ljust(24, b"\0"))
        keluar.append(struct.pack("<III3f3ff", 1 if "T" in d else 0, len(P), len(d["I"]), *kecil, *besar, us))
        posisi = np.zeros((len(P), 4), np.uint16)
        posisi[:, :3] = np.round((P - kecil) / besar)
        posisi[:, 3] = np.round(d["bahan"] + 1)
        n = np.zeros((len(P), 4), np.int8)
        n[:, :3] = b8(N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9) * 127)
        n[:, 3] = b8(np.clip(d["pijar"], 0, 1) * 127)
        # warna disimpan sebagai akar supaya warna gelap tidak pecah
        w = np.concatenate([u8(np.sqrt(np.clip(d["W"], 0, 1))), u8(d["C"][:, None])], 1)
        keluar += [posisi.tobytes(), n.tobytes(), w.tobytes(), np.round(d["U"] / us).astype(np.int16).tobytes()]
        if "T" in d:
            keluar += [d["T"].astype(np.uint8).tobytes(), d["B"].astype(np.uint8).tobytes()]
        i = d["I"].astype(np.uint16).tobytes()
        keluar.append(i + b"\0" * (-len(i) % 4))
        print(f"  {d['nama']:14} {len(P):5} titik {len(d['I']) // 3:5} segitiga  tinggi {P[:, 1].max():.1f} m")
    isi = b"".join(keluar)
    with open(os.path.join(JADI, berkas), "wb") as f:
        f.write(isi)
    print(f"  -> {berkas} {len(isi) / 1024:.0f} KB")


def simpan_webp(nama, piksel, mutu):
    """`piksel`: larik (tinggi, lebar, 4) warna layar 0..1; baris pertama = v 0, sama dengan urutan unggah ke GPU."""
    os.makedirs(JADI, exist_ok=True)
    h, w = piksel.shape[:2]
    im = bpy.data.images.new(nama, w, h, alpha=True)
    im.pixels.foreach_set(piksel[::-1].astype(np.float32).ravel())
    s = bpy.context.scene
    f = s.render.image_settings
    f.file_format, f.color_mode, f.quality = "WEBP", "RGBA", mutu
    s.view_settings.view_transform = "Standard"
    jalan = os.path.join(JADI, nama + ".webp")
    im.save_render(jalan)
    print(f"  -> {nama}.webp {os.path.getsize(jalan) / 1024:.0f} KB")


def pohon_bvh(daftar):
    V, F = [], []
    for o in daftar:
        n = len(V)
        V += [o.matrix_world @ p.co for p in o.data.vertices]
        F += [[n + i for i in f.vertices] for f in o.data.polygons]
    return BVHTree.FromPolygons(V, F)


def simpan(nama):
    """Simpan .blend supaya bisa disunting tangan."""
    os.makedirs(SUMBER, exist_ok=True)
    bpy.context.preferences.filepaths.save_version = 0
    # ruang kerja lain menyimpan folder Dokumen pemilik komputer di dalam berkas
    bpy.data.batch_remove([w for w in bpy.data.workspaces if w != bpy.context.workspace])
    # gambar yang tertanam mengingat jalur lengkap asalnya
    for i in bpy.data.images:
        i.filepath = "//" + i.name
        for q in i.packed_files:
            q.filepath = i.filepath
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(SUMBER, nama + ".blend"), compress=True)
