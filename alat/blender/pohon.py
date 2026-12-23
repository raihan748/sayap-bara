"""Pohon Arunika: batang dari modifier Skin, tajuk dari kartu daun yang gambarnya dirender di Blender."""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from umum import *

UBIN = 256  # satu gambar daun; atlas 2x2


# ------------------------------------------------------------ gambar daun
def daun(bm, lapis, asal, arah, atas, panjang, lebar, warna, lekuk=0.25, ruas=4):
    """Satu helai daun melengkung dengan tulang tengah."""
    arah, atas = arah.normalized(), atas.normalized()
    sisi = arah.cross(atas).normalized()
    atas = sisi.cross(arah)
    lalu = None
    for i in range(ruas + 1):
        t = i / ruas
        w = lebar * math.sin(math.pi * min(1, t * 0.94 + 0.05)) ** 0.8 * (1 - t * 0.35)
        p = asal + arah * panjang * t - atas * lekuk * panjang * t * t
        v = [bm.verts.new(p + sisi * w * s + atas * abs(s) * w * 0.35) for s in (-1, 0, 1)]
        if lalu:
            for k in (0, 1):
                f = bm.faces.new([lalu[k], lalu[k + 1], v[k + 1], v[k]])
                f.smooth = True
                for l in f.loops:
                    q = 0.80 if l.vert in (lalu[1], v[1]) else 1.0
                    l[lapis] = (warna[0] * q, warna[1] * q, warna[2] * q, 1)
        lalu = v


def render_ubin(nomor, isi):
    bersih()
    acak = random.Random(100 + nomor)
    bm = bmesh.new()
    lapis = bm.loops.layers.float_color.new("warna")
    isi(bm, lapis, acak)
    me = bpy.data.meshes.new("daun")
    bm.to_mesh(me)
    o = bpy.data.objects.new("daun", me)
    s = bpy.context.scene
    s.collection.objects.link(o)
    mat = bpy.data.materials.new("daun")
    mat.use_nodes = True
    n = mat.node_tree.nodes
    n.clear()
    warna, ao, kali, pancar, keluar = n.new("ShaderNodeVertexColor"), n.new("ShaderNodeAmbientOcclusion"), n.new("ShaderNodeMixRGB"), n.new("ShaderNodeEmission"), n.new("ShaderNodeOutputMaterial")
    warna.layer_name = "warna"
    ao.inputs["Distance"].default_value = 0.28
    ao.samples = 6
    kali.blend_type = "MULTIPLY"
    kali.inputs[0].default_value = 0.85
    h = mat.node_tree.links
    h.new(warna.outputs[0], kali.inputs[1])
    h.new(ao.outputs[0], kali.inputs[2])
    h.new(kali.outputs[0], pancar.inputs[0])
    h.new(pancar.outputs[0], keluar.inputs[0])
    me.materials.append(mat)
    kam = bpy.data.cameras.new("k")
    kam.type, kam.ortho_scale = "ORTHO", 2.0
    ko = bpy.data.objects.new("k", kam)
    ko.location = (0, 0, 5)
    s.collection.objects.link(ko)
    s.camera = ko
    s.render.engine = "CYCLES"
    s.cycles.samples, s.cycles.use_denoising, s.cycles.max_bounces = 20, False, 1
    s.render.resolution_x = s.render.resolution_y = UBIN
    s.render.film_transparent = True
    s.view_settings.view_transform = "Standard"
    s.render.image_settings.file_format, s.render.image_settings.color_mode = "PNG", "RGBA"
    jalan = os.path.join(bpy.app.tempdir, f"ubin{nomor}.png")
    s.render.filepath = jalan
    bpy.ops.render.render(write_still=True)
    g = bpy.data.images.load(jalan)
    a = np.array(g.pixels[:], np.float32).reshape(UBIN, UBIN, 4)
    return a


def rumpun(warna, n, panjang, lebar, jari=0.62, bunga=None):
    """Seikat daun menghadap kamera, daun depan lebih terang."""
    def isi(bm, lapis, r):
        for k in range(n):
            a, d = r.random() * math.tau, jari * math.sqrt(r.random())
            z = (k / n) * 0.7
            # pangkal daun mundur melewati pusat supaya tengah rumpun tidak berlubang
            asal = Vector((math.cos(a) * (d - 0.3), math.sin(a) * (d - 0.3), z))
            keluar = Vector((math.cos(a), math.sin(a), 0)) * (0.35 + d) + Vector((r.uniform(-.6, .6), r.uniform(-.6, .6), r.uniform(0, .35)))
            c = campur(warna[0], warna[1], r.random() * 0.55 + 0.45 * k / n)
            if bunga and r.random() < bunga[2] * (0.35 + k / n):
                c = campur(bunga[0], bunga[1], r.random())
            p = panjang * r.uniform(0.7, 1.15)
            # tahan di dalam ubin supaya tidak terpotong
            ujung = asal + keluar.normalized() * p
            if max(abs(ujung.x), abs(ujung.y)) > 0.95:
                asal *= 0.95 / max(abs(ujung.x), abs(ujung.y)) * 0.9
            daun(bm, lapis, asal, keluar, Vector((r.uniform(-.5, .5), r.uniform(-.5, .5), 1)), p, lebar * r.uniform(.8, 1.2), c)
    return isi


def pelepah(bm, lapis, r):
    """Pelepah kelapa dari pangkal (bawah) ke ujung (atas) ubin."""
    tua, muda = linear("#4f7a22"), linear("#a3b83c")
    for i in range(58):
        t = i / 57
        y = -0.97 + 1.86 * t
        p = 0.60 * math.sin(math.pi * min(1, t * 0.86 + 0.16)) ** 0.7 * (1 - t * 0.25)
        for s in (-1, 1):
            arah = Vector((s, 0.62 + t * 0.9 + r.uniform(-.1, .1), r.uniform(-.25, .1)))
            daun(bm, lapis, Vector((0, y, r.random() * .05)), arah, Vector((0, 0, 1)), p * r.uniform(.88, 1.08), 0.028, campur(tua, muda, 0.25 + 0.5 * t + r.uniform(-.2, .2)), 0.1, 3)
    daun(bm, lapis, Vector((0, -0.99, 0.08)), Vector((0, 1, 0)), Vector((0, 0, 1)), 1.9, 0.026, linear("#c0a45a"), 0, 6)


def atlas():
    ubin = [
        render_ubin(0, rumpun((linear("#1f4a18"), linear("#6d9a34")), 190, 0.27, 0.085, .74)),
        render_ubin(1, rumpun((linear("#2b5a1e"), linear("#8aa23e")), 84, 0.42, 0.15, .70)),
        render_ubin(2, pelepah),
        render_ubin(3, rumpun((linear("#365a20"), linear("#6f8c34")), 260, 0.17, 0.062, .80, bunga=(linear("#b81c12"), linear("#ff5a24"), 0.9))),
    ]
    g = np.zeros((UBIN * 2, UBIN * 2, 4), np.float32)
    for k, u in enumerate(ubin):
        w, a = u[..., :3].copy(), u[..., 3]
        # lebarkan warna ke luar tepi daun supaya pengecilan tidak menarik warna hitam
        isi = a > 0.35
        for _ in range(24):
            tambah, jumlah = np.zeros_like(w), np.zeros(a.shape)
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                m = np.roll(isi, (dy, dx), (0, 1))
                tambah += np.roll(w, (dy, dx), (0, 1)) * m[..., None]
                jumlah += m
            baru = (~isi) & (jumlah > 0)
            w[baru] = tambah[baru] / jumlah[baru][:, None]
            isi |= baru
        w[~isi] = w[a > 0.35].mean(0)
        y, x = k // 2 * UBIN, k % 2 * UBIN
        g[y:y + UBIN, x:x + UBIN, :3], g[y:y + UBIN, x:x + UBIN, 3] = w, a
    bersih()
    im = bpy.data.images.new("daun", UBIN * 2, UBIN * 2, alpha=True)
    im.pixels.foreach_set(g.ravel())
    im.file_format, im.filepath_raw = "PNG", os.path.join(bpy.app.tempdir, "daun.png")
    im.save()
    simpan_webp("daun", g, 82)


# ------------------------------------------------------------ pohon
def batang(nama, ruas, warna, sasaran):
    """`ruas`: daftar (titik, induk, jari). Modifier Skin menyambung percabangannya dengan mulus."""
    me = bpy.data.meshes.new(nama)
    me.from_pydata([p for p, _, _ in ruas], [(i, a) for i, (_, a, _) in enumerate(ruas) if a is not None], [])
    o = bpy.data.objects.new(nama, me)
    bpy.context.scene.collection.objects.link(o)
    o.modifiers.new("kulit", "SKIN").use_smooth_shade = True
    for i, (_, _, r) in enumerate(ruas):
        me.skin_vertices[0].data[i].radius = (r, r)
    me.skin_vertices[0].data[0].use_root = True
    terapkan(o)
    d = o.modifiers.new("ringkas", "DECIMATE")
    d.ratio = min(1.0, sasaran / max(1, sum(len(f.vertices) - 2 for f in o.data.polygons)))
    terapkan(o)
    me = o.data
    for f in me.polygons:
        f.use_smooth = True
    a = me.color_attributes.new("warna", "FLOAT_COLOR", "CORNER")
    u = me.uv_layers.new(name="uv")
    for l in me.loops:
        p = me.vertices[l.vertex_index].co
        a.data[l.index].color = (*campur(warna[0], warna[1], halus(0, 5, p.z)), 1)
        u.data[l.index].uv = (math.atan2(p.y, p.x) * 0.35, p.z * 0.28)
    b = me.attributes.new("bahan", "INT", "FACE")
    for d in b.data:
        d.value = KAYU
    me.attributes.new("pijar", "FLOAT", "FACE")
    return o


def kartu(R, p, luar, besar, ubin, warna, r, lengkung=0.18):
    """Kartu daun dua segitiga yang sedikit terlipat."""
    n = (luar + Vector((r.uniform(-.75, .75), r.uniform(-.75, .75), r.uniform(-.35, .75)))).normalized()
    a = n.cross(Vector((0, 0, 1)) if abs(n.z) < 0.9 else Vector((1, 0, 0))).normalized()
    b = n.cross(a)
    t = r.random() * math.tau
    a, b = a * math.cos(t) + b * math.sin(t), b * math.cos(t) - a * math.sin(t)
    s = besar / 2
    q = [p + a * x * s + b * y * s - n * lengkung * s * (x * y) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    u0, v0 = ubin % 2 * 0.5, ubin // 2 * 0.5
    e = 0.004
    uv = [(u0 + e, v0 + e), (u0 + .5 - e, v0 + e), (u0 + .5 - e, v0 + .5 - e), (u0 + e, v0 + .5 - e)]
    R.muka(q, warna, POLOS, uv=uv)


def tajuk(nama, gumpal, n, besar, ubin, rona, r, lembut=0.75):
    """Kartu daun di permukaan beberapa gumpalan. `gumpal`: (pusat, jari3)."""
    R = Rakit()
    bobot = [g[1][0] * g[1][1] + g[1][0] * g[1][2] for g in gumpal]
    for k in range(n):
        c, j = r.choices(gumpal, bobot)[0]
        z = r.uniform(-0.55, 1.0)
        a = k * 2.39996 + r.uniform(-.4, .4)
        d = Vector((math.cos(a) * math.sqrt(1 - z * z if abs(z) < 1 else 0), math.sin(a) * math.sqrt(max(0, 1 - z * z)), z))
        dalam = r.uniform(lembut, 1.0)
        p = Vector(c) + Vector((d.x * j[0], d.y * j[1], d.z * j[2])) * dalam
        kartu(R, p, d, besar * r.uniform(.82, 1.18), ubin, campur(rona[0], rona[1], halus(-.6, .9, z) * 0.7 + r.random() * 0.3), r)
    return R.jadi(nama, balik=False)


def siap(o, tengah, jari, kayu=None):
    """Normal tajuk dibuat membulat dan celahnya makin gelap ke dalam."""
    tengah, jari = np.array(tengah), np.array(jari)

    def normal(P, N):
        q = (P - tengah) / jari
        q[:, 2] += 0.35
        bulat = q / np.maximum(np.linalg.norm(q, axis=1, keepdims=True), 1e-6)
        return bulat

    def gelap(P, N):
        q = np.linalg.norm((P - tengah) / jari, axis=1)
        z = (P[:, 2] - tengah[2]) / jari[2]
        return np.clip(0.30 + 0.62 * np.clip(q, 0, 1.1) ** 1.6 + 0.16 * z, 0.18, 1.0)

    daun_ = urai(o, gelap, normal=normal)
    # lentur: makin tinggi dan makin luar makin bergoyang
    daun_["pijar"] = np.clip(0.25 + 0.75 * (daun_["P"][:, 2] / (tengah[2] + jari[2])), 0, 1)
    if kayu is None:
        return daun_
    b = urai(kayu, lambda P, N: np.clip(0.45 + 0.5 * halus_np(0.0, 1.4, P[:, 2]) - 0.45 * halus_np(tengah[2] - jari[2] * 1.1, tengah[2], P[:, 2]), 0.2, 1))
    n = len(b["P"])
    d = {k: np.concatenate([b[k], daun_[k]]) for k in ("P", "N", "W", "U", "bahan", "pijar", "C")}
    d["pijar"][:n] = 0
    d["I"] = np.concatenate([b["I"], daun_["I"] + n])
    return d


def halus_np(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


COKLAT = (linear("#40352b"), linear("#6f6152"))


def bercabang(r, tinggi, cabang, sebar, jari, naik=0.9, bengkok=0.35):
    """Rangka batang: tegak lalu terbagi. Mengembalikan ruas dan ujung-ujungnya."""
    R = [(Vector((0, 0, -0.5)), None, jari * 1.7), (Vector((0, 0, 0.5)), 0, jari * 1.05)]
    p = Vector((r.uniform(-.2, .2), r.uniform(-.2, .2), tinggi * 0.5))
    R.append((p, 1, jari * 0.8))
    p2 = Vector((r.uniform(-bengkok, bengkok), r.uniform(-bengkok, bengkok), tinggi))
    R.append((p2, 2, jari * 0.66))
    ujung = []
    for k in range(cabang):
        a = k / cabang * math.tau + r.uniform(-.4, .4)
        arah = Vector((math.cos(a), math.sin(a), naik + r.uniform(-.2, .3)))
        m = p2 + arah * sebar * 0.45
        R.append((m, 3, jari * 0.36))
        e = m + (arah + Vector((0, 0, r.uniform(-.1, .35)))) * sebar * 0.55
        R.append((e, len(R) - 1, jari * 0.16))
        ujung.append(e)
    return R, ujung


def rindang():
    r = random.Random(3)
    R, U = bercabang(r, 3.0, 5, 3.2, 0.34)
    g = [(e + Vector((0, 0, .5)), (2.3, 2.3, 1.75)) for e in U] + [(Vector((0, 0, 6.9)), (2.6, 2.6, 1.9))]
    tengah, jari = (0, 0, 5.4), (4.7, 4.7, 3.5)
    rona = ((.62, .74, .50), (1.0, 1.0, .82))
    a = siap(tajuk("t", g, 92, 3.0, 0, rona, r), tengah, jari, batang("b", R, COKLAT, 84))
    b = siap(tajuk("t", g, 30, 4.7, 0, rona, r, .6), tengah, jari, batang("b", R[:4], COKLAT, 18))
    return a, b


def jati():
    r = random.Random(8)
    R, U = bercabang(r, 6.0, 4, 2.3, 0.27, 1.5, .5)
    g = [(e, (1.7, 1.7, 1.7)) for e in U] + [(Vector((.1, 0, 10.6)), (1.9, 1.9, 2.2)), (Vector((-.2, .2, 7.4)), (2.4, 2.4, 1.4))]
    tengah, jari = (0, 0, 9.2), (3.3, 3.3, 4.0)
    rona = ((.60, .72, .42), (1.0, .98, .72))
    a = siap(tajuk("t", g, 90, 2.7, 1, rona, r), tengah, jari, batang("b", R, (linear("#6b5a48"), linear("#9a8468")), 80))
    b = siap(tajuk("t", g, 30, 4.2, 1, rona, r, .6), tengah, jari, batang("b", R[:4], (linear("#6b5a48"), linear("#9a8468")), 18))
    return a, b


def flamboyan():
    r = random.Random(21)
    R, U = bercabang(r, 2.3, 6, 4.0, 0.36, .55, .5)
    g = [(e + Vector((0, 0, .5)), (2.5, 2.5, .95)) for e in U] + [(Vector((0, 0, 5.4)), (3.2, 3.2, 1.15))]
    tengah, jari = (0, 0, 4.2), (6.0, 6.0, 2.6)
    rona = ((.75, .70, .62), (1.0, .95, .9))
    a = siap(tajuk("t", g, 112, 3.1, 3, rona, r), tengah, jari, batang("b", R, (linear("#5a4a3c"), linear("#8d7a66")), 72))
    b = siap(tajuk("t", g, 34, 5.0, 3, rona, r, .6), tengah, jari, batang("b", R[:4], (linear("#5a4a3c"), linear("#8d7a66")), 18))
    return a, b


def kelapa():
    def buat(n, ruas, sisi):
        r = random.Random(5)
        R = Rakit()
        P = [Vector((1.5 * (t * t) - .1, .3 * math.sin(t * 3), 9.4 * t - .4)) for t in [i / ruas for i in range(ruas + 1)]]
        R.tabung(P, [.34 if i == 0 else .22 - .07 * i / ruas for i in range(ruas + 1)], sisi, lambda t: campur(linear("#6e5b48"), linear("#a08b70"), t), KAYU, ulang=1)
        atas = P[-1]
        for k in range(n):
            a = k * 2.39996
            t = k / n
            naik = .95 - 1.35 * t
            datar = Vector((math.cos(a), math.sin(a), 0))
            arah = (datar + Vector((0, 0, naik))).normalized()
            L, lalu = 4.6 * r.uniform(.88, 1.1), None
            s = datar.cross(Vector((0, 0, 1)))
            c = campur((.62, .68, .46), (1.05, 1.0, .72), 1 - t)
            bagi = 3 if n > 9 else 2
            for i in range(bagi + 1):
                u = i / bagi
                p = atas + arah * L * u - Vector((0, 0, 1)) * L * .55 * u * u
                w = 1.02
                turun = Vector((0, 0, -.42 * w))
                q = (p - s * w + turun, p, p + s * w + turun)
                if lalu:
                    v0, v1 = .5 + (u - 1 / bagi) * .5, .5 + u * .5
                    R.muka([lalu[0], lalu[1], q[1], q[0]], c, uv=[(0, v0), (.25, v0), (.25, v1), (0, v1)], licin=True)
                    R.muka([lalu[1], lalu[2], q[2], q[1]], c, uv=[(.25, v0), (.5, v0), (.5, v1), (.25, v1)], licin=True)
                lalu = q
        if n > 9:
            for k in range(3):
                a = k * 2.1
                bmesh.ops.create_icosphere(R.bm, subdivisions=1, radius=.2, matrix=Matrix.Translation(atas + Vector((math.cos(a) * .3, math.sin(a) * .3, -.3))))
            for f in R.bm.faces:
                if all(l[R.warna][3] == 0 for l in f.loops):
                    f.smooth, f[R.bahan] = True, KAYU
                    for l in f.loops:
                        l[R.warna] = (*linear("#8a6a2c"), 1)
        o = R.jadi("k", balik=False)
        atas = np.array(atas)

        def normal(P, N):
            q = (P - atas) / 3.2
            q[:, 2] += .9
            q /= np.linalg.norm(q, axis=1, keepdims=True)
            daun_ = (P[:, 2] > 5.5) & (np.linalg.norm(P[:, :2] - atas[:2], axis=1) > .32)
            return np.where(daun_[:, None], q, N)
        d = urai(o, lambda P, N: np.clip(.4 + .6 * np.linalg.norm(P - atas, axis=1) / 2.4, .3, 1), normal=normal)
        d["pijar"] = np.where(d["bahan"] < 0, np.clip(.4 + np.linalg.norm(d["P"] - atas, axis=1) * .13, 0, 1), 0)
        return d
    return buat(15, 6, 7), buat(8, 2, 4)


def cemara():
    """Cemara gunung: tajuk bertingkat mengerucut."""
    r = random.Random(33)
    R = [(Vector((0, 0, -.5)), None, .42), (Vector((0, 0, .6)), 0, .27), (Vector((.12, .05, 6.0)), 1, .18), (Vector((0, 0, 12.0)), 2, .06)]
    g = [(Vector((0, 0, 2.4 + k * 1.62)), (j, j, .95)) for k, j in enumerate((2.55, 2.3, 1.95, 1.6, 1.2, .85, .5))]
    tengah, jari = (0, 0, 6.6), (3.0, 3.0, 6.6)
    rona = ((.42, .60, .44), (.78, .92, .70))
    a = siap(tajuk("t", g, 104, 2.05, 1, rona, r, .7), tengah, jari, batang("b", R, COKLAT, 40))
    b = siap(tajuk("t", g, 32, 3.2, 1, rona, r, .6), tengah, jari, batang("b", R[:3], COKLAT, 14))
    return a, b


def meranggas():
    """Pohon mati tanpa daun."""
    r = random.Random(12)
    R, U = bercabang(r, 3.4, 5, 3.0, .30, .95, .7)
    for e in list(U):
        i = next(k for k, q in enumerate(R) if q[0] == e)
        for s in (-1, 1):
            a = math.atan2(e.y, e.x) + s * .7
            R.append((e + Vector((math.cos(a) * 1.0, math.sin(a) * 1.0, r.uniform(.5, 1.3))), i, .03))
    w = (linear("#3a322d"), linear("#8a7d70"))
    f = lambda n: urai(batang("b", R if n > 100 else R[:9], w, n), lambda P, N: np.clip(.4 + .6 * halus_np(0, 2, P[:, 2]), .3, 1))
    return f(230), f(70)


def perdu():
    r = random.Random(14)
    g = [(Vector((0, 0, .75)), (1.35, 1.35, .95)), (Vector((.8, .3, .5)), (.9, .9, .7))]
    rona = ((.55, .70, .46), (.95, 1.0, .75))
    t = (0.2, .1, .7), (1.9, 1.7, 1.25)
    return siap(tajuk("t", g, 26, 1.35, 0, rona, r), *t), siap(tajuk("t", g, 9, 2.1, 0, rona, r, .5), *t)


def batu():
    def buat(sub, sasaran):
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=sub, radius=1.5)
        o = bpy.context.object
        o.scale = (1.25, 1.0, .85)
        bpy.ops.object.transform_apply(scale=True)
        t = bpy.data.textures.new("b", "VORONOI")
        t.noise_scale, t.distance_metric = 1.5, "DISTANCE"
        m = o.modifiers.new("d", "DISPLACE")
        m.texture, m.strength, m.mid_level = t, .75, .35
        d = o.modifiers.new("r", "DECIMATE")
        d.ratio = sasaran / (20 * 4 ** (sub - 1))
        terapkan(o)
        me = o.data
        a = me.color_attributes.new("warna", "FLOAT_COLOR", "CORNER")
        u = me.uv_layers.new(name="uv")
        for f in me.polygons:
            f.use_smooth = False
            for i in f.loop_indices:
                p = me.vertices[me.loops[i].vertex_index].co
                lumut = halus(.55, .95, f.normal.z)
                a.data[i].color = (*campur(linear("#7d7468"), linear("#6c7a3e"), lumut), 1)
                u.data[i].uv = (p.x * .5 + p.y * .3, p.z * .5 + p.y * .3)
        b = me.attributes.new("bahan", "INT", "FACE")
        for q in b.data:
            q.value = BATU
        return urai(o, lambda P, N: np.clip(.5 + .5 * halus_np(-.6, .9, P[:, 2]) + .1 * N[:, 2], .3, 1))
    return buat(4, 96), buat(2, 24)


if __name__ == "__main__":
    atlas()
    bersih()
    daftar = []
    for nama, f in (("rindang", rindang), ("jati", jati), ("kelapa", kelapa), ("flamboyan", flamboyan), ("cemara", cemara), ("meranggas", meranggas), ("perdu", perdu), ("batu", batu)):
        for k, d in enumerate(f()):
            d["nama"] = f"{nama}_{k}"
            daftar.append(d)
    tulis("pohon.sbm", daftar)
    simpan("pohon")
