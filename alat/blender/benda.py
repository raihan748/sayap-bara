"""16 benda padat: tegak ke +y, titik asal di dasar, ukuran sekitar 1 meter. Koordinat game seperti musuh.py."""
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
    R.cincin((0, 0, 0), 1.0, .085, BATU_, 32, 6, BATU, licin=False)
    R.cincin((0, 0, .08), 1.0, .025, MATA, 32, 3, pijar=1.0)
    R.cincin((0, 0, -.08), 1.0, .025, MATA, 32, 3, pijar=1.0)
    for k in range(8):
        a = k / 8 * math.tau + math.pi / 2
        c, s = math.cos(a), math.sin(a)
        P = lambda r, t, z=0.0: (c * r - s * t, s * r + c * t, z)
        R.lempeng([P(1.04, -.13), P(1.14, -.11), P(1.3 if k else 1.42, 0), P(1.14, .11), P(1.04, .13)], (0, 0, .13), EMAS)
        R.bola(P(1.0, 0, .09), .055, MERAH, 7, 4)
        a2 = a + math.pi / 8
        for g in (-1, 1):
            R.pipa([(math.cos(a2 + g * u) * r, math.sin(a2 + g * u) * r, 0) for u, r in ((.2, 1.07), (.07, 1.13), (.0, 1.2), (.06, 1.22))], [.04, .032, .022, 0], BATU_TUA, 4)


def menara(R):
    R.rangkai(lingkar([(.3, 0), (.24, .1), (.17, .14), (.13, .66), (.19, .7), (.19, .74)], 8, math.pi / 8), BATU_, BATU)
    for k in range(4):
        a = k / 4 * math.tau + math.pi / 4
        R.pipa([(math.cos(a) * .15, .74, math.sin(a) * .15), (math.cos(a) * .15, .92, math.sin(a) * .15)], .022, KAYU_TUA_, 5, KAYU)
    R.bola((0, .83, 0), (.085, .11, .085), MATA, 8, 6, pijar=1.0)
    R.rangkai(lingkar([(.27, .91), (.13, .99), (.14, 1.01), (.05, 1.08), (0, 1.18)], 8, math.pi / 8), MERAH)
    R.cincin((0, .42, 0), .155, .025, EMAS, 8, 4, tegak=False)
    R.lempeng([(-.045, .2, .16), (.045, .2, .16), (.045, .34, .15), (0, .38, .15), (-.045, .34, .15)], (0, 0, .03), HITAM)


def orang(R):
    for s in (-1, 1):
        R.pipa([(s * .08, 0, .02), (s * .07, .42, 0)], [.045, .065], HITAM, 6)
        R.pipa([(s * .16, .72, 0), (s * .24, .55, .03), (s * .23, .4, .08)], [.045, .035, .03], BATA, 5)
    R.rangkai(lingkar([(.17, .26), (.11, .5)], 8), MERAH)
    R.pipa([(0, .46, 0), (0, .62, 0), (0, .76, 0)], [.11, .14, .09], TULANG, 8)
    R.bola((0, .87, 0), .11, BATA, 9, 6)
    R.rangkai(lingkar([(.24, .92), (.09, 1.0), (0, 1.05)], 10), EMAS, JERAMI)
    mata(R, .04, .88, .1, .015, HITAM)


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


BENDA = [(f.__name__, f) for f in (tombak, kristal, batu, stupa, candi, pohon, akar, lentera, tulang, gong, peti, telur, gerbang, menara, orang, perahu)]

if __name__ == "__main__":
    ekspor("benda", BENDA, .35)
