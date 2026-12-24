"""Benda padat dan tokoh: tegak ke +y, titik asal di dasar, ukuran sekitar 1 meter. Koordinat game seperti musuh.py."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from musuh import *


def lingkar(prof, n, putar=0.0, c=(0, 0, 0)):
    """Cincin-cincin untuk benda bubut: daftar (jari, tinggi)."""
    return [[(c[0], c[1] + y, c[2])] if r == 0 else [(c[0] + r * math.cos(k / n * math.tau + putar), c[1] + y, c[2] + r * math.sin(k / n * math.tau + putar)) for k in range(n)] for r, y in prof]


def tombak(R):
    R.pipa([(0, 0, 0), (0, .72, 0)], .028, KAYU_, 6, KAYU)
    R.rangkai([[(0, .68, 0)], [(-.1, .8, 0), (0, .8, .03), (.1, .8, 0), (0, .8, -.03)], [(0, 1.05, 0)]], TULANG)
    for y in (.02, .68):
        R.cincin((0, y, 0), .035, .016, EMAS, 8, 4, tegak=False)
    for s in (-1, 1):
        R.pipa([(0, .7, 0), (s * .13, .66, 0), (s * .15, .55, 0)], [.03, .025, 0], MERAH, 4)


def kristal(R):
    for x, z, t, r, mx, mz in ((0, 0, 1.05, .19, .02, 0), (-.22, .08, .62, .11, -.2, .05), (.21, -.05, .72, .12, .18, -.06), (.05, .22, .42, .09, .06, .17), (-.06, -.22, .5, .09, -.04, -.18)):
        R.rangkai(lingkar([(r * .8, 0)], 6, c=(x, 0, z)) + lingkar([(r, t * .72)], 6, c=(x + mx * .7, 0, z + mz * .7)) + [[(x + mx, t, z + mz)]], lambda u: campur(BIRU, PUTIH, u), pijar=.75)
    R.rangkai(lingkar([(.4, 0), (.3, .12), (0, .15)], 7), BATU_TUA, BATU)


def batu(R):
    g = (1 + 5 ** .5) / 2
    V = [Vector(v).normalized() for a in (-1, 1) for b in (-g, g) for v in ((0, a, b), (a, b, 0), (b, 0, a))]
    bm = R.bm
    baru = bmesh.ops.create_icosphere(bm, subdivisions=2, radius=1.0)["verts"]
    for v in baru:
        d = v.co.normalized()
        k = 1 + .22 * math.sin(d.x * 5.1 + d.y * 2.3) * math.sin(d.z * 4.3 - d.y * 3.7) + .1 * math.sin(d.x * 9 + d.z * 7)
        v.co = B((d.x * .55 * k, max(0.0, .34 + d.z * .46 * k), -d.y * .5 * k))
    muka = {f for v in baru for f in v.link_faces}
    for f in muka:
        f[R.bahan], f[R.pijar] = BATU, 0.0
        f.normal_update()
        for l in f.loops:
            l[R.warna] = (*(LUMUT if f.normal.z > .82 else BATU_), 1.0)
    R.uv_kotak(muka)


def stupa(R):
    R.balok((0, .07, 0), (.9, .14, .9), BATU_TUA, BATU)
    R.balok((0, .19, 0), (.74, .1, .74), BATU_, BATU)
    R.rangkai(lingkar([(.34, .24), (.37, .3), (.33, .44), (.2, .57), (.1, .61)], 12), BATU_, BATU)
    R.cincin((0, .3, 0), .36, .022, BATU_TUA, 12, 4, tegak=False)
    R.balok((0, .66, 0), (.18, .1, .18), BATU_TUA, BATU)
    R.rangkai(lingkar([(.075, .7), (.05, .78), (.065, .8), (.035, .9), (.045, .92), (0, 1.02)], 8), EMAS)


def candi(R):
    R.balok((0, .06, 0), (1.0, .12, 1.0), BATU_TUA, BATU)
    R.balok((0, .17, 0), (.84, .1, .84), BATU_, BATU)
    R.balok((0, .37, 0), (.54, .3, .54), BATU_, BATU)
    for p in range(4):
        a = p * math.pi / 2
        c, s = math.cos(a), math.sin(a)
        P = lambda x, y, z: (x * c + z * s, y, -x * s + z * c)
        R.balok(P(0, .34, .29), (.2, .28, .08), BATU_TUA, BATU, putar=a)
        R.lempeng([P(-.06, .22, .335), P(.06, .22, .335), P(.06, .38, .335), P(0, .43, .335), P(-.06, .38, .335)], P(0, 0, .02), MATA if p == 0 else HITAM, pijar=1.0 if p == 0 else 0)
        R.lempeng([P(-.14, .48, .33), P(0, .62, .33), P(.14, .48, .33)], P(0, 0, .06), BATU_TUA, BATU)
    y = .52
    for w, h in ((.66, .07), (.5, .13), (.54, .05), (.36, .12), (.4, .05), (.24, .1)):
        R.balok((0, y + h / 2, 0), (w, h, w), BATU_ if h > .09 else BATU_TUA, BATU)
        if h > .09:
            for dx in (-1, 1):
                for dz in (-1, 1):
                    R.rangkai(lingkar([(.04, 0), (.05, .04), (0, .11)], 6, c=(dx * w * .56, y, dz * w * .56)), BATU_, BATU)
        y += h
    R.rangkai(lingkar([(.11, y), (.13, y + .06), (.06, y + .12), (0, y + .24)], 8), EMAS)


def pohon(R):
    R.pipa([(0, 0, 0), (.04, .3, .02), (-.02, .58, 0), (0, .75, 0)], [.1, .07, .055, .03], KAYU_, 6, KAYU)
    for i, (x, y, z, r) in enumerate(((0, .86, 0, .27), (-.25, .7, .06, .19), (.27, .72, -.04, .2), (.04, .66, .22, .15))):
        R.bola((x, y, z), (r * 1.1, r * .72, r), DAUN if i % 2 == 0 else DAUN_TUA, 8, 5, licin=False)
        if i:
            R.pipa([(0, .5, 0), (x, y - .04, z)], [.04, .02], KAYU_, 4, KAYU)


def akar(R):
    for i, (a, t, r) in enumerate(((0, 1.0, .11), (2.2, .7, .085), (4.2, .55, .07), (5.3, .35, .055))):
        c, s = math.cos(a), math.sin(a)
        R.pipa([(c * .08, 0, s * .08), (c * .3, t * .5, s * .3), (c * .36 - s * .12, t * .86, s * .36 + c * .12), (c * .16 - s * .16, t, s * .16 + c * .16), (c * .08, t * .86, s * .08)], [r, r * .75, r * .5, r * .3, 0], KAYU_ if i % 2 == 0 else KAYU_TUA_, 6, KAYU)
        R.pipa([(c * .3, t * .5, s * .3), (c * .46, t * .62, s * .46)], [r * .3, 0], TULANG, 4)


def lentera(R):
    R.balok((0, .05, 0), (.36, .1, .36), KAYU_TUA_, KAYU, tirus=.85)
    R.rangkai(lingkar([(.14, .14), (.22, .3), (.22, .56), (.14, .72)], 6), MATA, pijar=1.0)
    for k in range(6):
        a = k / 6 * math.tau
        R.pipa([(math.cos(a) * r, y, math.sin(a) * r) for r, y in ((.14, .12), (.23, .3), (.23, .56), (.14, .74))], .018, KAYU_TUA_, 4, KAYU)
    R.rangkai(lingkar([(.32, .73), (.14, .85), (0, .92)], 6), MERAH)
    R.cincin((0, .96, 0), .05, .015, EMAS, 8, 4)
    R.pipa([(0, .1, 0), (0, .14, 0)], .1, EMAS, 6)


def tulang(R):
    """Rusuk raksasa yang menyembul dari tanah."""
    R.pipa([(0, .08, -.55), (0, .1, 0), (0, .08, .55)], .06, TULANG, 6)
    for z in (-.4, 0, .4):
        R.bola((0, .1, z), .1, TULANG, 7, 5)
        t = 1 - abs(z) * .6
        for s in (-1, 1):
            R.pipa([(s * .04, .1, z), (s * .34 * t, .34 * t, z), (s * .4 * t, .66 * t, z), (s * .2 * t, .95 * t, z + .04)], [.06, .052, .04, 0], TULANG, 6)


def gong(R):
    for s in (-1, 1):
        R.pipa([(s * .44, 0, 0), (s * .42, .9, 0)], .045, KAYU_TUA_, 6, KAYU)
        R.pipa([(s * .42, .9, 0), (s * .56, 1.02, 0), (s * .5, 1.1, 0)], [.05, .035, 0], EMAS, 5)
        R.balok((s * .44, .03, 0), (.14, .06, .34), KAYU_TUA_, KAYU)
        R.pipa([(s * .14, .88, 0), (s * .14, .74, 0)], .012, TULANG, 3)
    R.pipa([(-.48, .9, 0), (0, .94, 0), (.48, .9, 0)], .045, MERAH, 6)
    prof = [(.31, -.06), (.33, .04), (.27, .07), (.12, .07), (.08, .14), (0, .16)]
    R.rangkai([[(0, .45, z)] if r == 0 else [(r * math.cos(k / 14 * math.tau), .45 + r * math.sin(k / 14 * math.tau), z) for k in range(14)] for r, z in prof], lambda t: campur(KAYU_TUA_, EMAS, min(1, t * 1.6)))


def peti(R):
    R.balok((0, .2, 0), (.86, .4, .56), KAYU_, KAYU)
    R.rangkai([[(x, .4 + .22 * math.sin(i / 6 * math.pi), -.28 * math.cos(i / 6 * math.pi)) for i in range(7)] for x in (-.43, .43)], KAYU_, KAYU)
    for x in (-.3, .3):
        R.pipa([(x, .01, .295)] + [(x, .4 + .23 * math.sin(i / 6 * math.pi), .29 * math.cos(i / 6 * math.pi)) for i in range(7)] + [(x, .01, -.295)], .028, EMAS, 4, licin=False)
    R.pipa([(-.43, .4, .29), (.43, .4, .29)], .016, MATA, 4, pijar=1.0)
    R.balok((0, .36, .3), (.13, .16, .05), EMAS)
    R.bola((0, .36, .33), .025, HITAM, 5, 3)


def telur(R):
    R.rangkai(lingkar([(0, .08), (.2, .13), (.32, .3), (.33, .48), (.27, .7), (.15, .88), (0, .96)], 12), lambda t: campur(EMAS, TULANG, t), SISIK, licin=True)
    for y, r in ((.34, .335), (.62, .305)):
        R.pipa([(r * math.cos(a), y + (.05 if i % 2 else -.05), r * math.sin(a)) for i, a in ((i, i / 14 * math.tau) for i in range(15))], .016, MATA, 3, pijar=1.0)
    # sarang
    R.cincin((0, .1, 0), .34, .09, KAYU_, 12, 5, KAYU, tegak=False, licin=False)
    R.cincin((0, .05, 0), .42, .05, KAYU_TUA_, 10, 4, KAYU, tegak=False, licin=False)


def gerbang(R):
    """Cincin berjari-jari 1 menghadap +z, titik asal di tengah."""
    R.cincin((0, 0, 0), 1.0, .085, BATU_, 24, 5, BATU, licin=False)
    R.cincin((0, 0, .08), 1.0, .025, MATA, 24, 3, pijar=1.0)
    R.cincin((0, 0, -.08), 1.0, .025, MATA, 24, 3, pijar=1.0)
    for k in range(8):
        a = k / 8 * math.tau + math.pi / 2
        c, s = math.cos(a), math.sin(a)
        P = lambda r, t, z=0.0: (c * r - s * t, s * r + c * t, z)
        R.lempeng([P(1.04, -.13), P(1.14, -.11), P(1.3 if k else 1.42, 0), P(1.14, .11), P(1.04, .13)], (0, 0, .13), EMAS)
        R.bola(P(1.0, 0, .09), .055, MERAH, 6, 4)
        a2 = a + math.pi / 8
        for g in (-1, 1):
            R.pipa([(math.cos(a2 + g * u) * r, math.sin(a2 + g * u) * r, 0) for u, r in ((.2, 1.07), (.03, 1.16), (.06, 1.22))], [.04, .03, 0], BATU_TUA, 4)


def menara(R):
    R.rangkai(lingkar([(.3, 0), (.24, .1), (.17, .14), (.13, .66), (.19, .7), (.19, .74)], 8, math.pi / 8), BATU_, BATU)
    for k in range(4):
        a = k / 4 * math.tau + math.pi / 4
        R.pipa([(math.cos(a) * .15, .74, math.sin(a) * .15), (math.cos(a) * .15, .92, math.sin(a) * .15)], .022, KAYU_TUA_, 5, KAYU)
    R.bola((0, .83, 0), (.085, .11, .085), MATA, 8, 6, pijar=1.0)
    R.rangkai(lingkar([(.27, .91), (.13, .99), (.14, 1.01), (.05, 1.08), (0, 1.18)], 8, math.pi / 8), MERAH)
    R.cincin((0, .42, 0), .155, .025, EMAS, 8, 4, tegak=False)
    R.lempeng([(-.045, .2, .16), (.045, .2, .16), (.045, .34, .15), (0, .38, .15), (-.045, .34, .15)], (0, 0, .03), HITAM)


KULIT, KULIT_TUA, UBAN = linear("#cf9263"), linear("#c08558"), linear("#dcd6ce")
SOGAN, GADING, KEBAYA, LURIK = linear("#6a4026"), linear("#e8d6ae"), linear("#7f9cc0"), linear("#8c6a48")
NILA_KAIN, LUSUH, TAMBAL = linear("#2c3f6b"), linear("#c2ab84"), linear("#7d8a6a")


def badan(R, ring, n, warna, bahan=POLOS, tutup=(True, True)):
    """Kulit lonjong: ring = (y, jari x, jari z, geser x, geser z); `warna(k, i)` per bidang supaya bisa bermotif."""
    V = [[R.bm.verts.new(B((gx + rx * math.sin(k / n * math.tau), y, gz + rz * math.cos(k / n * math.tau)))) for k in range(n)] for y, rx, rz, gx, gz in ring]
    M = []
    for i, (a, b) in enumerate(zip(V, V[1:])):
        for k in range(n):
            q = (k + 1) % n
            w = warna(k, i) if callable(warna) else warna
            u = [(k * .09, ring[i][0]), ((k + 1) * .09, ring[i][0]), ((k + 1) * .09, ring[i + 1][0]), (k * .09, ring[i + 1][0])]
            M.append(R.muka([a[k], a[q], b[q], b[k]], w, bahan, uv=u, licin=True))
    for r, t, i in ((V[0][::-1], tutup[0], 0), (V[-1], tutup[1], len(ring) - 2)):
        if t:
            M.append(R.muka(r, warna(0, i) if callable(warna) else warna, bahan))
    bmesh.ops.recalc_face_normals(R.bm, faces=M)


def pita(R, titik, lebar, warna, tebal=.012):
    """Selendang: pita mengikuti titik; `warna(i)` per ruas."""
    P, l, M = [Vector(p) for p in titik], Vector(lebar) / 2, []
    V = []
    for i, p in enumerate(P):
        arah = (P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)]).normalized()
        t = arah.cross(l).normalized() * tebal / 2
        V.append([R.bm.verts.new(B(q)) for q in (p - l - t, p + l - t, p + l + t, p - l + t)])
    for i, (a, b) in enumerate(zip(V, V[1:])):
        for k in range(4):
            q = (k + 1) % 4
            M.append(R.muka([a[k], a[q], b[q], b[k]], warna(i)))
    M += [R.muka(V[0][::-1], warna(0)), R.muka(V[-1], warna(len(P) - 2))]
    bmesh.ops.recalc_face_normals(R.bm, faces=M)


def tangan(R, bahu, siku, tapak, lengan, kulit, r, sampai=1.0, sisi=6):
    """Lengan baju sampai sebagian hasta, lalu kulit dan telapak dengan ibu jari."""
    a, b, c = Vector(bahu), Vector(siku), Vector(tapak)
    m = b + (c - b) * sampai
    dalam = Vector((a.x * .55, a.y + .012, a.z))
    R.pipa([dalam, a, b, m], [r * .95, r * 1.18, r * .92, r * 1.02], lengan, sisi)
    R.pipa([b + (c - b) * max(0, sampai - .15), c], [r * .72, r * .6], kulit, sisi)
    R.bola(c, (r * .78, r * .9, r * .78), kulit, sisi, 4)


def wajah(R, c, r, kulit, rambut, tua):
    """Wajah lembut: alis, mata, hidung kecil, dan senyum tipis."""
    x, y, z = c
    rx, ry, rz = r
    R.bola(c, r, kulit, 12, 8)
    # permukaan muka pada (u, v) dalam satuan jari-jari
    P = lambda u, v, d=0.0: (x + rx * u, y + ry * v, z + rz * math.sqrt(max(0, 1 - u * u - v * v)) + d)
    R.bola(P(0, -.16, .002), (rx * .15, ry * .13, rz * .15), kulit, 6, 4)
    for s in (-1, 1):
        R.bola((x + s * rx * .98, y - ry * .05, z), (rx * .14, ry * .22, rz * .2), kulit, 6, 4)
        R.bola(P(s * .50, -.26, -.006), (rx * .20, ry * .14, rz * .10), campur(kulit, linear("#d2705a"), .45), 5, 3)
        if tua:
            # mata menyipit karena tersenyum
            R.pipa([P(s * .20, .06, .002), P(s * .29, .13, .003), P(s * .40, .14, .002), P(s * .50, .05, .001)], [.0035, .006, .006, .003], HITAM, 4)
            for q in (.02, -.06):
                R.pipa([P(s * .60, q + .05, 0), P(s * .70, q, 0)], [.003, .002], campur(kulit, HITAM, .35), 4)
        else:
            R.bola(P(s * .34, .04, -.004), (rx * .125, ry * .165, rz * .10), HITAM, 7, 4)
            R.bola(P(s * .34 + .045, .10, .007), rx * .04, PUTIH, 4, 3)
        naik = .02 if tua else .10
        R.pipa([P(s * .18, .31 + naik, .002), P(s * .34, .36, .003), P(s * .52, .28 - naik * .3, .001)], [.004, .0065, .003], rambut, 4)
    R.pipa([P(-.20, -.44, .001), P(-.08, -.50, .002), P(.08, -.50, .002), P(.20, -.44, .001)], [.003, .0055, .0055, .003], linear("#7a3b30"), 4)


def lentera_kecil(R, c, s):
    """Lentera tangan; `c` titik gantungnya."""
    x, y, z = c
    P = lambda r, h, n=6: [(x + r * s * math.cos(k / n * math.tau), y + h * s, z + r * s * math.sin(k / n * math.tau)) for k in range(n)]
    R.rangkai([P(.36, -1.42), P(.36, -1.32)], KAYU_TUA_, KAYU)
    R.rangkai([P(.24, -1.32), P(.31, -1.12), P(.31, -.72), P(.24, -.52)], MATA, pijar=1.0)
    for k in range(6):
        a = (k + .5) / 6 * math.tau
        R.pipa([(x + r * s * math.cos(a), y + h * s, z + r * s * math.sin(a)) for r, h in ((.30, -1.32), (.30, -.52))], .025 * s, KAYU_TUA_, 4, KAYU)
    R.rangkai([P(.46, -.52), P(.22, -.30), [(x, y - .2 * s, z)]], MERAH)
    R.cincin((x, y - .10 * s, z), .10 * s, .025 * s, EMAS, 8, 3)


def orang(R):
    """Warga: caping, baju lurik, sarung, dan lentera kecil."""
    for s in (-1, 1):
        R.pipa([(s * .055, .02, .01), (s * .055, .16, 0), (s * .06, .32, 0)], [.03, .034, .045], KULIT, 6)
        R.bola((s * .056, .02, .035), (.032, .022, .06), KULIT, 6, 4)
    kotak = lambda k, i: GADING if (k % 4 == 0) != (i % 3 == 1) else (MERAH if k % 4 != 2 else NILA_TUA)
    badan(R, [(.17, .125, .105, 0, 0), (.24, .125, .108, 0, 0), (.31, .122, .105, 0, 0), (.38, .118, .10, 0, 0), (.45, .112, .092, 0, 0)], 12, kotak)
    badan(R, [(.41, .128, .10, 0, 0), (.50, .108, .085, 0, 0), (.62, .125, .09, 0, .005), (.70, .11, .075, 0, .01), (.745, .045, .042, 0, .012)], 12, lambda k, i: GADING if k % 2 else LURIK, tutup=(True, False))
    R.pipa([(0, .72, .012), (0, .79, .018)], .036, KULIT, 7)
    tangan(R, (.115, .695, .01), (.17, .57, .03), (.155, .47, .13), LURIK, KULIT, .036, .55, 5)
    tangan(R, (-.115, .695, .01), (-.165, .56, 0), (-.16, .44, .04), LURIK, KULIT, .036, .55, 5)
    R.bola((0, .855, .025), (.078, .09, .08), KULIT, 9, 6)
    for s in (-1, 1):
        R.bola((s * .027, .858, .1), (.0095, .014, .007), HITAM, 5, 3)
    R.rangkai(lingkar([(.215, .885), (.205, .90), (.10, .965), (.035, 1.015), (0, 1.03)], 12, c=(0, 0, .015)), lambda t: campur(linear("#c79a52"), linear("#ecd59a"), t), JERAMI)
    R.cincin((0, .888, .015), .21, .008, KAYU_, 12, 3, tegak=False)
    lentera_kecil(R, (.158, .455, .14), .15)


def wulan(R):
    """Nenek Wulan: kebaya, jarik parang, selendang, sanggul dengan tusuk konde, tongkat."""
    for s in (-1, 1):
        R.bola((s * .05, .018, .055), (.036, .02, .068), KULIT_TUA, 8, 4)
        R.pipa([(s * .05 - .03, .034, .075), (s * .05, .045, .08), (s * .05 + .03, .034, .075)], .007, KAYU_TUA_, 4)
    # jarik: garis parang menyerong mengelilingi kain
    def parang(k, i):
        j = (k + i) % 5
        return GADING if j == 0 else (campur(SOGAN, HITAM, .45) if j == 1 else SOGAN)
    n = 9
    kain = []
    for q in range(n + 1):
        t = q / n
        kain.append((.022 + .43 * t, .112 + .022 * math.sin(t * 2.6) , .100 + .022 * math.sin(t * 2.6), 0, .012 - .02 * t))
    badan(R, kain, 20, parang)
    # wiru: lipatan di muka
    for q in range(3):
        pita(R, [(.012 + q * .017, y, z) for y, z in ((.44, .118 + q * .004), (.25, .134 + q * .004), (.028, .118 + q * .006))], (.017, 0, .004), lambda i, q=q: GADING if q % 2 == 0 else SOGAN, .008)
    # kebaya membungkuk ke depan
    keb = [(.385, .146, .136, 0, -.006), (.43, .139, .128, 0, -.006), (.51, .114, .100, 0, .0), (.60, .122, .102, 0, .018), (.675, .122, .092, 0, .036), (.72, .098, .070, 0, .050), (.75, .045, .044, 0, .062)]
    badan(R, keb, 16, lambda k, i: GADING if i == 0 else (campur(KEBAYA, PUTIH, .38) if (k * 3 + i * 5) % 11 == 0 else KEBAYA))
    # kutubaru dan tepi kerah
    pita(R, [(0, .735, .100), (0, .68, .130), (0, .60, .1235), (0, .52, .102)], (.055, 0, 0), lambda i: campur(MERAH, SOGAN, .35), .01)
    for s in (-1, 1):
        R.pipa([(s * .030, .756, .085), (s * .046, .71, .118), (s * .038, .62, .126), (s * .022, .52, .106), (s * .03, .44, .126), (s * .045, .385, .130)], .0085, GADING, 4)
    for y, z in ((.665, .140), (.60, .132), (.535, .112)):
        R.bola((0, y, z), .0095, EMAS, 4, 3)
    R.pipa([(0, .735, .06), (0, .79, .082)], [.036, .034], KULIT_TUA, 9)
    # tangan kanan di tongkat, tangan kiri memegang ujung selendang
    tangan(R, (.112, .69, .04), (.182, .575, .055), (.178, .555, .175), KEBAYA, KULIT_TUA, .037, .82)
    tangan(R, (-.112, .69, .04), (-.176, .57, .045), (-.072, .535, .150), KEBAYA, KULIT_TUA, .037, .80)
    R.cincin((.1782, .558, .152), .026, .006, EMAS, 8, 3)
    R.pipa([(.205, 0, .20), (.192, .30, .19), (.18, .56, .178), (.176, .66, .172), (.170, .70, .150), (.166, .69, .118)], [.013, .014, .016, .018, .019, .013], KAYU_, 7, KAYU)
    # selendang di bahu kiri, menjuntai di muka dan punggung
    sel = [(-.082, .50, -.100), (-.086, .60, -.076), (-.086, .69, -.044), (-.084, .742, .012), (-.082, .728, .092), (-.082, .66, .128), (-.080, .58, .128), (-.076, .50, .140), (-.074, .40, .146), (-.076, .31, .146)]
    pita(R, [(x, y + .02 - .19 * max(0, 1 - i / 2), z - .012 * max(0, 1 - i)) for i, (x, y, z) in enumerate(sel)], (.074, 0, .012), lambda i: EMAS if i in (0, 8) else (MERAH if i % 2 else campur(MERAH, HITAM, .3)), .014)
    for q in range(4):
        R.pipa([(-.104 + q * .0185, .312, .146), (-.104 + q * .0185, .275, .148)], [.005, .004], EMAS, 3)
    # kepala
    c = (0, .858, .108)
    wajah(R, c, (.077, .088, .080), KULIT_TUA, UBAN, True)
    R.bola((0, .878, .092), (.0845, .083, .080), UBAN, 12, 7)
    for s in (-1, 1):
        R.bola((s * .040, .925, .140), (.046, .030, .036), UBAN, 6, 4)
        R.pipa([(s * .03, .945, .150), (s * .066, .915, .128), (s * .082, .87, .085), (s * .055, .855, .025)], [.006, .010, .009, .004], campur(UBAN, HITAM, .22), 4)
        R.bola((s * .078, .825, .112), .0105, EMAS, 4, 3)
    R.bola((0, .862, -.002), (.060, .056, .046), UBAN, 9, 5)
    R.cincin((0, .862, -.008), .040, .013, campur(UBAN, HITAM, .18), 9, 3)
    R.pipa([(-.085, .905, -.008), (.075, .845, -.012)], [.005, .004], EMAS, 5)
    R.bola((-.090, .907, -.008), .0145, EMAS, 6, 4)
    for q in range(3):
        R.bola((.05 + q * .012, .895 - q * .014, .004 - q * .010), .0115, PUTIH, 5, 3)


def raka(R):
    """Raka kecil: udeng, baju lusuh bertambal, sarung kotak, lentera terangkat."""
    for s in (-1, 1):
        R.pipa([(s * .052, .022, .004), (s * .054, .12, .004), (s * .056, .20, .006), (s * .058, .32, 0)], [.026, .033, .031, .042], KULIT, 7)
        R.bola((s * .054, .021, .034), (.032, .023, .058), KULIT, 7, 4)
        for q in range(3):
            R.bola((s * .054 + (q - 1) * .018, .015, .088 - abs(q - 1) * .004), .0095, KULIT, 4, 3)
    # sarung kotak, digulung di pinggang
    def kotak(k, i):
        a, b = k % 4 == 0, i % 3 == 0
        return GADING if a and b else (campur(NILA_KAIN, GADING, .5) if a or b else (campur(NILA_KAIN, MERAH, .75) if (k // 4 + i // 3) % 2 else NILA_KAIN))
    badan(R, [(.165 + .275 * q / 8 + (.008 * math.sin(1.3) if q == 0 else 0), .126 - .016 * q / 8, .108 - .014 * q / 8, .004 * math.sin(q), .004) for q in range(9)], 20, kotak)
    R.cincin((0, .442, .002), .103, .019, campur(NILA_KAIN, MERAH, .4), 14, 3, tegak=False)
    R.bola((.035, .445, .108), (.030, .024, .020), campur(NILA_KAIN, GADING, .25), 8, 5)
    pita(R, [(.040, .44, .112), (.052, .38, .122), (.050, .32, .128)], (.036, 0, .004), lambda i: GADING if i else NILA_KAIN, .008)
    # baju lusuh, kebesaran, ada tambalan
    badan(R, [(.425, .124, .104, 0, 0), (.47, .118, .098, 0, .0), (.55, .110, .088, 0, .002), (.62, .112, .084, 0, .004), (.665, .096, .068, 0, .006), (.695, .044, .042, 0, .01)], 16, lambda k, i: campur(LUSUH, SOGAN, .30) if i == 0 or (k * 5 + i * 7) % 13 == 0 else LUSUH)
    R.lempeng([(-.078, .50, .078), (-.030, .495, .099), (-.026, .553, .092), (-.074, .558, .071)], (0, 0, .008), TAMBAL)
    for a, b in (((-.080, .53, .078), (-.066, .53, .087)), ((-.052, .492, .096), (-.050, .508, .094)), ((-.024, .53, .100), (-.036, .53, .096))):
        R.pipa([a, b], .0028, GADING, 4)
    R.pipa([(-.032, .692, .042), (0, .645, .086), (.032, .692, .042)], .007, SOGAN, 5)
    R.pipa([(0, .68, .012), (0, .73, .018)], [.034, .032], KULIT, 9)
    # tangan kanan mengangkat lentera, kiri sedikit terbuka
    tangan(R, (.100, .640, .008), (.186, .690, .050), (.190, .850, .105), LUSUH, KULIT, .034, .30)
    tangan(R, (-.100, .640, .008), (-.158, .530, .012), (-.178, .425, .060), LUSUH, KULIT, .034, .30)
    lentera_kecil(R, (.190, .845, .128), .165)
    # kepala besar anak-anak
    c = (0, .820, .024)
    wajah(R, c, (.092, .097, .090), KULIT, HITAM, False)
    R.bola((0, .834, .006), (.097, .096, .087), HITAM, 12, 6)
    for q in range(5):
        a = -.9 + q * .45
        R.pipa([(math.sin(a) * .084, .892, .014 + math.cos(a) * .074), (math.sin(a) * .088, .862, .020 + math.cos(a) * .082)], [.014, 0], HITAM, 5)
    # udeng: lilitan kain, simpul di muka, ujung segitiga naik
    motif = lambda k, i: EMAS if i == 0 else (campur(MERAH, HITAM, .15) if (k + i) % 4 else GADING)
    badan(R, [(.868, .100, .094, 0, .008), (.880, .104, .098, 0, .006), (.905, .103, .096, 0, .002), (.930, .094, .086, 0, -.002), (.944, .078, .070, 0, -.004)], 18, motif)
    R.lempeng([(-.030, .915, .095), (.030, .915, .095), (.052, .975, .080), (.004, 1.012, .066), (-.040, .968, .080)], (0, 0, .014), campur(MERAH, HITAM, .10))
    R.pipa([(-.040, .968, .086), (.004, 1.012, .073), (.052, .975, .086)], .0055, EMAS, 5)
    R.bola((0, .905, .108), (.022, .017, .014), MERAH, 8, 5)
    for s in (-1, 1):
        pita(R, [(s * .012, .905, .112), (s * .034, .892, .110), (s * .050, .868, .104)], (0, .020, .0), lambda i: EMAS if i else MERAH, .006)


def perahu(R):
    """Jukung bercadik; haluan ke +z."""
    lambung = [(-.75, .02, .34), (-.5, .13, .1), (0, .18, .04), (.5, .12, .1), (.8, .01, .4)]
    R.rangkai([[(0, y, z), (w * .75, y + .08, z), (w, .26 + z * z * .12, z), (-w, .26 + z * z * .12, z), (-w * .75, y + .08, z)] for z, w, y in lambung], KAYU_, KAYU)
    for s in (-1, 1):
        R.pipa([(s * .15, .27, .36), (s * .19, .27, -.36)], .015, MERAH, 4)
        R.pipa([(s * .55, .1, .5), (s * .55, .06, 0), (s * .55, .1, -.5)], .035, TULANG, 6)
        for z in (-.25, .25):
            R.pipa([(0, .27, z), (s * .36, .3, z), (s * .55, .08, z)], .018, KAYU_TUA_, 4, KAYU)
    R.pipa([(0, .2, .1), (0, 1.05, .1)], .022, KAYU_TUA_, 5, KAYU)
    R.lempeng([(0, 1.02, .08), (0, .42, -.5), (0, .38, .06)], (.015, 0, 0), TULANG)
    R.lempeng([(0, .96, .12), (0, .42, .56), (0, .42, .14)], (.015, 0, 0), MERAH)


def pelita(R):
    """Pelita terbang: kertas minyak bermotif tumpal, rangka bambu, sumbu menyala di mulut bawahnya."""
    KERTAS, KERTAS_TUA, BINGKAI = linear("#fff1cf"), linear("#f0b35a"), linear("#b8321c")
    n, prof = 10, [(.29, .02), (.355, .24), (.41, .52), (.40, .78), (.29, .97), (.12, 1.05), (0, 1.065)]
    ring = lambda r, y: [Vector((r * math.cos(k / n * math.tau), y, r * math.sin(k / n * math.tau))) for k in range(n)]
    P = [ring(*p) for p in prof[:-1]]
    ujung = Vector((0, prof[-1][1], 0))

    def kulit(titik, warna):
        """Satu muka kertas yang menghadap keluar."""
        M = [B(p) for p in titik]
        a, b, c = M[0], M[1], M[2]
        tengah = sum(M, Vector()) / len(M)
        luar = Vector((tengah.x, tengah.y, (tengah.z - .5) * .6))
        if (b - a).cross(c - a).dot(luar) < 0:
            M, warna = M[::-1], warna[::-1]
        R.muka(M, warna, licin=True)

    for i, (a, b) in enumerate(zip(P, P[1:])):
        for k in range(n):
            q = (k + 1) % n
            if i in (0, 3):
                # tumpal: segitiga merah berdiri di mulut dan menggantung di bahu
                s = (a[k].lerp(a[q], .5), b[k].lerp(b[q], .5))
                if i == 0:
                    kulit([a[k], a[q], s[1]], [BINGKAI] * 3)
                    kulit([a[k], s[1], b[k]], [KERTAS_TUA] * 3)
                    kulit([a[q], b[q], s[1]], [KERTAS_TUA] * 3)
                else:
                    kulit([b[k], s[0], b[q]], [BINGKAI] * 3)
                    kulit([a[k], s[0], b[k]], [KERTAS] * 3)
                    kulit([s[0], a[q], b[q]], [KERTAS] * 3)
            else:
                w = KERTAS if i < 4 else BINGKAI
                kulit([a[k], a[q], b[q], b[k]], [w] * 4)
    for k in range(n):
        kulit([P[-1][k], P[-1][(k + 1) % n], ujung], [BINGKAI, BINGKAI, EMAS])
    # titik di sambungan disatukan supaya kertasnya melengkung halus; warnanya milik tiap muka, jadi motifnya tetap tajam
    bmesh.ops.remove_doubles(R.bm, verts=R.bm.verts[:], dist=1e-4)
    # sisi dalam: menghadap ke api, selalu terang
    D = [[Vector((p.x * .96, p.y, p.z * .96)) for p in ring(*prof[j])] for j in (0, 2, 4)]
    for a, b in zip(D, D[1:]):
        for k in range(n):
            q = (k + 1) % n
            M = [B(p) for p in (a[k], a[q], b[q], b[k])]
            if (M[1] - M[0]).cross(M[2] - M[0]).dot(Vector((M[0].x, M[0].y, 0))) > 0:
                M = M[::-1]
            R.muka(M, KERTAS, pijar=.6, licin=True)
    M = [B(p) for p in D[-1]]
    f = R.muka(M, KERTAS, pijar=.6)
    f.normal_update()
    if f.normal.z > 0:
        f.normal_flip()
    # gelang bambu, kawat silang, dan sumbunya
    R.cincin((0, .02, 0), .29, .018, KAYU_, n, 3, tegak=False)
    for a in (0, math.pi / 2):
        c, s = math.cos(a) * .28, math.sin(a) * .28
        R.pipa([(-c, .02, -s), (c, .02, s)], .008, KAYU_TUA_, 3)
    R.pipa([(0, .0, 0), (0, .07, 0)], [.07, .06], KAYU_TUA_, 5)
    R.pipa([(0, .06, 0), (0, .15, 0), (0, .34, 0)], [.05, .085, 0], MATA, 5, pijar=1.0)
    # rumbai janur di empat sudut mulutnya
    for k in range(4):
        a = (k + .5) / 4 * math.tau
        c, s = math.cos(a) * .29, math.sin(a) * .29
        R.lempeng([(c - s * .05, .01, s + c * .05), (c + s * .05, .01, s - c * .05), (c * 1.04, -.09, s * 1.04)], (c * .02, 0, s * .02), EMAS if k % 2 else BINGKAI)


def peluru(R):
    """Pecahan arang yang dilontarkan musuh: runcing ke depan, retaknya membara. Berpusat di titik asal."""
    ARANG, ARANG_TUA = linear("#4a4252"), linear("#241f2c")
    for x, y, a, p, r in ((0, 0, 0, 1.0, .30), (.17, .08, .5, .62, .17), (-.16, .1, 2.4, .56, .16), (.02, -.18, 4.3, .66, .17)):
        c = Vector((x, y, -.12 * (a > 0)))
        ring = [c + Vector((math.cos(k / 5 * math.tau + a) * r * (1 + .22 * math.sin(k * 2.3 + a)), math.sin(k / 5 * math.tau + a) * r, .08 * math.sin(k * 1.7))) for k in range(5)]
        R.rangkai([[c - Vector((0, 0, p * .55))], ring, [c + Vector((x * .3, y * .3, p * .8))]], lambda t: campur(ARANG_TUA, ARANG, t), BATU)
    for k in range(3):
        a = k / 3 * math.tau + .4
        c, s = math.cos(a), math.sin(a)
        R.pipa([(c * .1, s * .1, .56), (c * .25, s * .25, .22), (c * .33, s * .31, .02), (c * .2, s * .2, -.3)], [0, .035, .05, 0], PUTIH, 3, pijar=1.0)


BENDA = [(f.__name__, f) for f in (tombak, kristal, batu, stupa, candi, pohon, akar, lentera, tulang, gong, peti, telur, gerbang, menara, orang, perahu, wulan, raka, pelita, peluru)]

if __name__ == "__main__":
    ekspor("benda", BENDA, .35)
