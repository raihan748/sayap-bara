"""14 musuh kecil dan 4 bos. Semua koordinat di sini koordinat game: x kanan, y atas, z depan (muka)."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from umum import *

NILA, NILA_TUA, UNGU = linear("#3b3566"), linear("#1d1a36"), linear("#6a4a8c")
MERAH, EMAS, TULANG = linear("#c8321f"), linear("#e2a83c"), linear("#e9dfc4")
TANAH_, BATA, BATU_, BATU_TUA = linear("#9a5a38"), linear("#b9653c"), linear("#8d877c"), linear("#57534d")
LUMUT, KAYU_, KAYU_TUA_, DAUN, DAUN_TUA = linear("#5f7a3a"), linear("#6b4a2e"), linear("#3f2b1c"), linear("#4f7a33"), linear("#2f5226")
ES, ES_TUA, PUTIH, BIRU = linear("#bfe6f2"), linear("#5f9cc4"), linear("#f4fbff"), linear("#3f7fd0")
MATA, MATA_HIJAU, MATA_BIRU, HITAM = linear("#ffb83a"), linear("#8dffb0"), linear("#8fe4ff"), linear("#14101c")
GURITA, GURITA_MUDA = linear("#7a2f4f"), linear("#c9707a")


def B(p):
    return Vector((p[0], -p[2], p[1]))


class Bentuk(Rakit):
    """Tiap bangun dasar tertutup, jadi arah mukanya bisa dihitung sendiri per bangun."""

    def rangkai(self, ring, warna, bahan=POLOS, pijar=0.0, licin=False, tutup=True):
        """Kulit mengikuti cincin-cincin titik; cincin berisi satu titik menjadi ujung runcing."""
        V = [[self.bm.verts.new(B(p)) for p in r] for r in ring]
        M, v = [], 0.0
        for i, (a, b) in enumerate(zip(V, V[1:])):
            wa, wb = (warna(i / (len(V) - 1)), warna((i + 1) / (len(V) - 1))) if callable(warna) else (warna, warna)
            n, dv = max(len(a), len(b)), (b[0].co - a[0].co).length
            for k in range(n):
                q = (k + 1) % n
                t = [a[k % len(a)], a[q % len(a)], b[q % len(b)], b[k % len(b)]]
                w = [wa, wa, wb, wb]
                u = [(k / 3, v), ((k + 1) / 3, v), ((k + 1) / 3, v + dv), (k / 3, v + dv)]
                if len(a) == 1:
                    t, w, u = t[1:], w[1:], u[1:]
                elif len(b) == 1:
                    t, w, u = t[:3], w[:3], u[:3]
                M.append(self.muka(t, w, bahan, pijar, uv=u, licin=licin))
            v += dv
        if tutup:
            for r, t in ((V[0], 0.0), (V[-1], 1.0)):
                if len(r) > 2:
                    f = self.muka(r if t else r[::-1], warna(t) if callable(warna) else warna, bahan, pijar)
                    self.uv_kotak([f])
                    M.append(f)
        bmesh.ops.recalc_face_normals(self.bm, faces=M)
        return M

    def bola(self, c, r, warna, sisi=10, ring=6, bahan=POLOS, pijar=0.0, licin=True):
        c = Vector(c)
        r = (r, r, r) if isinstance(r, (int, float)) else r
        R = []
        for i in range(ring + 1):
            a = -math.pi / 2 + math.pi * i / ring
            if i in (0, ring):
                R.append([c + Vector((0, r[1] * math.sin(a), 0))])
            else:
                R.append([c + Vector((r[0] * math.cos(a) * math.cos(k / sisi * math.tau), r[1] * math.sin(a), r[2] * math.cos(a) * math.sin(k / sisi * math.tau))) for k in range(sisi)])
        return self.rangkai(R, warna, bahan, pijar, licin)

    def pipa(self, titik, jari, warna, sisi=6, bahan=POLOS, pijar=0.0, licin=True):
        """Pipa mengikuti titik; jari 0 di ujung menjadi runcing."""
        P = [Vector(p) for p in titik]
        jari = jari if isinstance(jari, (list, tuple)) else [jari] * len(P)
        ref = Vector((0, 0, 1))
        R, a = [], None
        for i, p in enumerate(P):
            arah = (P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)]).normalized()
            if a is None:
                a = arah.orthogonal().normalized()
            a = (a - arah * a.dot(arah)).normalized()
            b = arah.cross(a)
            R.append([p] if jari[i] <= 0 else [p + (a * math.cos(k / sisi * math.tau) + b * math.sin(k / sisi * math.tau)) * jari[i] for k in range(sisi)])
        return self.rangkai(R, warna, bahan, pijar, licin)

    def lempeng(self, garis, tebal, warna, bahan=POLOS, pijar=0.0):
        """Segi banyak `garis` yang diberi tebal ke arah `tebal`."""
        t = Vector(tebal) / 2
        return self.rangkai([[Vector(p) - t for p in garis], [Vector(p) + t for p in garis]], warna, bahan, pijar)

    def balok(self, c, u, warna, bahan=POLOS, pijar=0.0, tirus=1.0, putar=0.0):
        c = Vector(c)
        x, y, z = (s / 2 for s in u)
        m = Matrix.Rotation(putar, 3, "Y")
        R = [[c + m @ Vector((a * x * k, h, b * z * k)) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for h, k in ((-y, 1.0), (y, tirus))]
        M = self.rangkai(R, warna, bahan, pijar)
        self.uv_kotak(M)
        return M

    def cincin(self, c, R_, r, warna, n=16, sisi=5, bahan=POLOS, pijar=0.0, tegak=True, licin=True):
        """Torus; `tegak` menghadap +z, kalau tidak rebah di bidang xz."""
        c = Vector(c)
        V = []
        for i in range(n):
            a = i / n * math.tau
            d = Vector((math.cos(a), math.sin(a), 0)) if tegak else Vector((math.cos(a), 0, math.sin(a)))
            s = Vector((0, 0, 1)) if tegak else Vector((0, 1, 0))
            rr = r[i % len(r)] if isinstance(r, (list, tuple)) else r
            V.append([c + d * R_ + (d * math.cos(k / sisi * math.tau) + s * math.sin(k / sisi * math.tau)) * rr for k in range(sisi)])
        return self.rangkai(V + V[:1], warna, bahan, pijar, licin, tutup=False)


def mata(R, x, y, z, r, warna=MATA):
    for s in (-1, 1):
        R.bola((s * x, y, z), r, warna, 6, 4, pijar=1.0)


def sayap(R, garis, tebal, warna, bahan=POLOS, pijar=0.0):
    """`garis` sisi kanan; sisi kiri cerminannya."""
    for s in (-1, 1):
        R.lempeng([(s * x, y, z) for x, y, z in garis], (0, tebal, 0), warna, bahan, pijar)


def taring(R, x, y, z, turun, r=.05):
    for s in (-1, 1):
        R.pipa([(s * x, y, z), (s * x * 1.05, y - turun, z + .03)], [r, 0], TULANG, 4)


def topeng(R, c, s, warna=MERAH, mt=MATA):
    """Topeng barong: wajah, mahkota, mata melotot, taring."""
    x, y, z = c
    R.bola((x, y, z), (.30 * s, .26 * s, .14 * s), warna, 10, 5)
    for k in range(-3, 4):
        a = k * .42
        p = (x + math.sin(a) * .28 * s, y + math.cos(a) * .24 * s, z)
        q = (x + math.sin(a) * .52 * s, y + math.cos(a) * .46 * s, z - .04 * s)
        R.pipa([p, q], [.07 * s, 0], EMAS, 4)
    for d in (-1, 1):
        R.bola((x + d * .12 * s, y + .05 * s, z + .12 * s), .075 * s, mt, 6, 4, pijar=1.0)
        R.pipa([(x + d * .15 * s, y - .13 * s, z + .12 * s), (x + d * .17 * s, y - .3 * s, z + .16 * s)], [.04 * s, 0], TULANG, 4)
    R.pipa([(x - .2 * s, y - .13 * s, z + .1 * s), (x, y - .16 * s, z + .17 * s), (x + .2 * s, y - .13 * s, z + .1 * s)], .04 * s, TULANG, 4)
    R.bola((x, y - .02 * s, z + .15 * s), (.07 * s, .05 * s, .06 * s), EMAS, 6, 4)


# --- musuh kecil ---

def bayang(R):
    R.bola((0, 0, -.05), (.3, .28, .52), NILA, 10, 7)
    sayap(R, [(.2, .05, .28), (.7, .22, .14), (1.18, .12, -.18), (.88, .08, -.22), (.82, .06, -.44), (.58, .06, -.28), (.46, .04, -.48), (.2, .02, -.3)], .05, NILA_TUA)
    topeng(R, (0, .05, .48), 1.0)
    for x, l in ((-.18, .8), (0, 1.05), (.18, .8)):
        R.pipa([(x * .5, 0, -.45), (x, -.06, -.75), (x * 1.6, .02, -l - .1)], [.1, .06, 0], UNGU, 4)


def kembar(R):
    for s in (-1, 1):
        R.bola((s * .42, 0, 0), (.17, .17, .34), UNGU, 8, 5)
        R.bola((s * .42, .06, .34), .15, NILA, 8, 5)
        R.pipa([(s * .42, .03, .46), (s * .42, -.04, .66)], [.06, 0], EMAS, 4)
        R.bola((s * .36, .1, .46), .045, MATA_BIRU, 5, 3, pijar=1.0)
        R.bola((s * .48, .1, .46), .045, MATA_BIRU, 5, 3, pijar=1.0)
        R.pipa([(s * .42, 0, -.25), (s * .5, -.02, -.6), (s * .38, 0, -.95)], [.09, .05, 0], NILA_TUA, 4)
    sayap(R, [(.55, .02, .2), (1.15, .2, .2), (1.02, .14, -.04), (1.1, .1, -.3), (.75, .08, -.16), (.55, 0, -.25)], .05, NILA_TUA)
    # tali cahaya yang mengikat keduanya
    R.pipa([(-.36, .02, 0), (-.18, -.14, 0), (0, -.18, 0), (.18, -.14, 0), (.36, .02, 0)], .035, MATA_BIRU, 4, pijar=1.0)
    R.bola((0, -.18, 0), .11, MATA_BIRU, 8, 5, pijar=1.0)


def pelontar(R):
    # tempayan tanah bermulut meriam
    prof = [(0, -.85), (.42, -.82), (.74, -.45), (.78, -.05), (.6, .32), (.34, .48), (.33, .62), (.46, .7), (.46, .82), (.3, .82), (.28, .62)]
    R.rangkai([[(0, y, 0)] if r == 0 else [(r * math.cos(k / 12 * math.tau), y, r * math.sin(k / 12 * math.tau)) for k in range(12)] for r, y in prof], lambda t: campur(TANAH_, BATA, t), BATU, licin=True)
    R.cincin((0, -.05, 0), .78, .07, EMAS, 14, 4, tegak=False)
    R.bola((0, .66, 0), (.27, .1, .27), MATA, 10, 4, pijar=1.0)
    R.pipa([(0, -.1, .55), (0, .08, .92)], [.26, .22], BATU_TUA, 8, BATU)
    R.cincin((0, .08, .92), .2, .06, EMAS, 10, 4)
    R.bola((0, .08, .9), (.15, .15, .06), MATA, 8, 4, pijar=1.0)
    mata(R, .34, .22, .62, .09)
    for k in range(3):
        a = k / 3 * math.tau + math.pi / 2
        R.pipa([(.5 * math.cos(a), -.65, .5 * math.sin(a)), (.85 * math.cos(a), -1.0, .85 * math.sin(a))], [.16, .1], TANAH_, 6)


def perisai(R):
    R.bola((0, .05, -.05), (.72, .5, .78), BATU_, 12, 6, BATU, licin=False)
    R.cincin((0, -.12, -.05), .72, .12, BATU_TUA, 14, 4, BATU, tegak=False, licin=False)
    for x, y, z in ((0, .55, -.05), (-.36, .43, .22), (.36, .43, .22), (-.36, .43, -.35), (.36, .43, -.35), (0, .4, .46), (0, .4, -.58)):
        R.balok((x, y, z), (.26, .14, .26), LUMUT, BATU, tirus=.55, putar=.78)
    # perisai muka berukir
    R.lempeng([(-.55, -.05, .72), (-.42, .38, .72), (0, .55, .72), (.42, .38, .72), (.55, -.05, .72), (0, -.32, .72)], (0, 0, .14), BATU_TUA, BATU)
    R.cincin((0, .12, .8), .2, .045, EMAS, 10, 4)
    R.bola((0, .12, .8), .09, MERAH, 6, 4)
    R.bola((0, -.36, .82), (.2, .17, .24), BATU_, 8, 5, BATU)
    mata(R, .11, -.3, 1.0, .055)
    for s in (-1, 1):
        for z in (.45, -.55):
            R.lempeng([(s * .5, -.18, z + .18), (s * 1.0, -.42, z + .08), (s * .95, -.45, z - .2), (s * .5, -.25, z - .15)], (0, .14, 0), BATU_TUA, BATU)
    # ekor bercelah cahaya: titik lemahnya
    R.bola((0, 0, -.82), (.16, .14, .1), MATA, 8, 4, pijar=1.0)


def penyelam(R):
    R.pipa([(0, 0, 1.1), (0, .03, .78), (0, 0, .3), (0, 0, -.4), (0, 0, -.75)], [0, .15, .24, .14, .05], NILA, 8)
    R.pipa([(0, .0, .92), (0, -.05, 1.22)], [.09, 0], EMAS, 5)
    mata(R, .11, .12, .76, .06, MATA)
    sayap(R, [(.15, 0, .4), (1.05, .04, -.55), (1.12, .05, -.95), (.62, .02, -.5), (.15, 0, -.25)], .06, UNGU)
    sayap(R, [(.3, .05, .2), (.9, .08, -.45), (.34, .06, -.08)], .06, MERAH)
    R.lempeng([(0, 0, -.55), (-.42, 0, -1.1), (0, 0, -.85), (.42, 0, -1.1)], (0, .05, 0), NILA_TUA)
    R.lempeng([(0, .12, .1), (0, .55, -.45), (0, .08, -.4)], (.05, 0, 0), MERAH)


def pengikat(R):
    R.cincin((0, .15, 0), .66, .14, BATU_TUA, 16, 5, BATU)
    R.cincin((0, .15, .02), .42, .06, EMAS, 10, 4)
    R.bola((0, .15, 0), (.3, .3, .2), NILA_TUA, 8, 5)
    R.bola((0, .15, .18), (.14, .17, .07), MATA, 8, 5, pijar=1.0)
    for k in range(8):
        a = k / 8 * math.tau
        d = (math.cos(a), math.sin(a))
        R.pipa([(d[0] * .76, .15 + d[1] * .76, 0), (d[0] * 1.02, .15 + d[1] * 1.02, 0)], [.1, 0], TULANG, 4)
    for x in (-.4, .4):
        for i in range(3):
            y = -.57 - i * .26
            R.cincin((x * (1 + i * .12), y, 0), .13, .036, BATU_, 7, 3, tegak=i % 2 == 0, licin=False)
        R.pipa([(x * 1.48, -1.22, 0), (x * 1.6, -1.42, 0), (x * 1.3, -1.45, 0)], [.07, .06, 0], EMAS, 4)


def penyanyi(R):
    # gong menghadap depan dengan pencu yang menyala
    prof = [(.62, -.12), (.66, .06), (.55, .14), (.26, .14), (.18, .28), (0, .31)]
    R.rangkai([[(0, 0, z)] if r == 0 else [(r * math.cos(k / 16 * math.tau), r * math.sin(k / 16 * math.tau), z) for k in range(16)] for r, z in prof], lambda t: campur(KAYU_TUA_, EMAS, min(1, t * 1.6)), licin=False)
    R.cincin((0, 0, .15), .42, .03, MATA, 16, 3, pijar=1.0)
    R.bola((0, 0, .31), .09, MATA, 8, 4, pijar=1.0)
    R.cincin((0, 0, -.02), .7, .07, MERAH, 16, 5)
    mata(R, .2, .3, .2, .06, MATA_HIJAU)
    for k, (y, p) in enumerate(((.5, 1.25), (.14, 1.1), (-.22, .9))):
        sayap(R, [(.62, y * .5, 0), (p, y + .12, -.14), (p - .06, y - .1, -.14), (.62, y * .5 - .18, 0)], .05, TULANG if k % 2 == 0 else UNGU)
    R.pipa([(0, -.68, 0), (0, -.92, -.04), (0, -1.05, -.05)], [.04, .1, 0], MERAH, 5)
    R.pipa([(0, .68, 0), (0, .98, 0)], [.08, 0], EMAS, 5)


def cermin(R):
    R.rangkai([[(0, -.88, 0)], [(-.45, 0, 0), (0, 0, .24), (.45, 0, 0), (0, 0, -.24)], [(0, .88, 0)]], lambda t: campur(ES_TUA, PUTIH, t), pijar=.35)
    for s in (-1, 1):
        R.pipa([(0, -1.0, 0), (s * .42, -.52, 0), (s * .62, 0, 0), (s * .42, .52, 0), (0, 1.0, 0)], .085, KAYU_, 6, KAYU)
        R.pipa([(s * .66, 0, 0), (s * .9, .12, 0), (s * .86, .34, 0)], [.08, .05, 0], EMAS, 4)
        R.pipa([(s * .5, -.42, 0), (s * .8, -.5, 0), (s * .84, -.3, 0)], [.07, .045, 0], EMAS, 4)
        R.pipa([(s * .5, .42, 0), (s * .76, .62, 0), (s * .66, .8, 0)], [.07, .045, 0], EMAS, 4)
    for y in (-1.02, 1.02):
        R.bola((0, y, 0), .13, MERAH, 8, 5)
    R.bola((0, .08, .25), (.09, .13, .05), MATA_BIRU, 8, 4, pijar=1.0)


def penelan(R):
    R.bola((0, 0, -.2), (.82, .8, .72), NILA_TUA, 12, 8)
    R.cincin((0, -.02, .46), .5, .15, UNGU, 14, 5)
    R.bola((0, -.02, .42), (.44, .44, .14), HITAM, 12, 5)
    R.bola((0, -.02, .5), .12, MATA, 8, 5, pijar=1.0)
    for k in range(12):
        a = k / 12 * math.tau
        x, y = math.cos(a), math.sin(a)
        R.pipa([(x * .45, y * .45 - .02, .57), (x * .24, y * .24 - .02, .66)], [.065, 0], TULANG, 4)
    mata(R, .42, .56, .34, .1, MERAH)
    for s in (-1, 1):
        R.pipa([(s * .55, .5, -.1), (s * .9, .85, -.25), (s * .75, 1.05, -.4)], [.15, .08, 0], UNGU, 5)
    R.pipa([(0, -.1, -.85), (0, .05, -1.15)], [.2, 0], UNGU, 6)


def ranjau(R):
    R.bola((0, 0, 0), .42, ES_TUA, 8, 5, licin=False)
    g = (1 + 5 ** .5) / 2
    arah = [Vector(v).normalized() for a in (-1, 1) for b in (-g, g) for v in ((0, a, b), (a, b, 0), (b, 0, a))]
    for i, d in enumerate(arah):
        a = d.orthogonal().normalized()
        b = d.cross(a)
        R.rangkai([[d * .3], [d * .56 + (a * math.cos(k / 4 * math.tau) + b * math.sin(k / 4 * math.tau)) * .15 for k in range(4)], [d * 1.05]], lambda t: campur(ES_TUA, PUTIH, t))
    for d in ((1, 1, 1), (-1, 1, 1), (1, -1, 1), (-1, -1, 1), (0, 0, 1.25)):
        R.bola(Vector(d).normalized() * .42, .085, MATA_BIRU, 6, 4, pijar=1.0)


def ubur(R):
    prof = [(.0, .9), (.4, .8), (.66, .55), (.76, .22), (.7, .08), (.56, .2), (0, .34)]
    R.rangkai([[(0, y, 0)] if r == 0 else [(r * math.cos(k / 14 * math.tau), y, r * math.sin(k / 14 * math.tau)) for k in range(14)] for r, y in prof], lambda t: campur(BIRU, UNGU, t), licin=True)
    R.cincin((0, .14, 0), .72, [.07, .04], MATA_BIRU, 12, 4, pijar=1.0, tegak=False)
    mata(R, .2, .42, .68, .08, MATA)
    for k in range(7):
        a = k / 7 * math.tau + .3
        c, s = math.cos(a), math.sin(a)
        P = [(c * (.55 + .12 * math.sin(i * 2.1 + k)), .14 - i * .22, s * (.55 + .12 * math.cos(i * 1.7 + k))) for i in range(6)]
        R.pipa(P, [.065, .055, .045, .035, .025, 0], UNGU if k % 2 else BIRU, 4)
        R.bola(P[3], .05, MATA_BIRU, 4, 3, pijar=1.0)


def topeng_(R):
    """Penunggang bertopeng di atas naga kecil."""
    R.pipa([(0, -.05, .7), (0, -.2, .3), (0, -.2, -.3), (0, -.12, -.75), (0, .05, -1.15)], [.14, .24, .2, .09, 0], NILA, 8, SISIK)
    R.pipa([(0, -.08, .6), (0, .12, .84), (0, .1, 1.05)], [.14, .16, .08], NILA, 8, SISIK)
    mata(R, .1, .19, .96, .045)
    for s in (-1, 1):
        R.pipa([(s * .08, .22, .84), (s * .2, .42, .62)], [.05, 0], EMAS, 4)
    sayap(R, [(.18, -.14, .28), (.72, .12, .22), (1.2, .1, -.2), (.82, .0, -.22), (.72, -.04, -.45), (.45, -.1, -.26), (.18, -.2, -.3)], .045, UNGU)
    R.pipa([(0, -.02, 0), (0, .38, -.02)], [.16, .13], HITAM, 7)
    topeng(R, (0, .56, .05), .72, TULANG, MERAH)
    for s in (-1, 1):
        R.pipa([(s * .12, .32, 0), (s * .2, .14, .26), (s * .1, .02, .46)], [.06, .045, .04], HITAM, 4)
        R.pipa([(s * .1, .02, -.02), (s * .28, -.2, .05), (s * .26, -.45, -.02)], [.08, .06, .03], HITAM, 4)
    R.lempeng([(-.14, .36, -.14), (.14, .36, -.14), (.24, .3, -.72), (0, .22, -.6), (-.24, .3, -.72)], (0, .04, 0), MERAH)


def pariinduk(R):
    R.bola((0, 0, .05), (.42, .2, .72), NILA, 12, 7)
    sayap(R, [(.3, .02, .62), (.8, .04, .34), (1.3, .02, -.16), (.82, .0, -.22), (.32, .0, -.55)], .1, NILA)
    sayap(R, [(.42, .09, .36), (.82, .09, .14), (1.0, .08, -.08), (.5, .09, -.1)], .03, UNGU)
    for s in (-1, 1):
        R.pipa([(s * .2, 0, .66), (s * .3, -.02, .96), (s * .18, -.02, 1.08)], [.1, .07, 0], NILA_TUA, 5)
    mata(R, .24, .13, .6, .07)
    R.pipa([(0, 0, -.6), (0, .02, -.95), (0, .06, -1.35), (0, .14, -1.65)], [.12, .06, .03, 0], NILA_TUA, 5)
    # kantong telur Bayang
    for x, z, r in ((0, .1, .17), (-.18, -.22, .12), (.18, -.22, .12), (0, -.42, .1), (0, .38, .1)):
        R.bola((x, .17, z), r, MATA_HIJAU, 6, 4, pijar=1.0)
        R.bola((x, -.17, z), r * .9, UNGU, 5, 3, pijar=.6)


def kawanan(R):
    """Satu gagak abu; belasan ekor terbang melingkar menjadi satu Kawanan. Bulu ujungnya masih membara."""
    ABU, ABU_TUA, BARA_ = linear("#5a5366"), linear("#2a2536"), linear("#ff8a34")
    R.pipa([(0, .02, .52), (0, .04, .34), (0, 0, .08), (0, -.02, -.24), (0, .02, -.5)], [.09, .15, .2, .13, .05], lambda t: campur(ABU, ABU_TUA, t), 6)
    R.bola((0, .1, .56), (.14, .14, .16), ABU_TUA, 6, 4)
    R.pipa([(0, .1, .66), (0, .07, .84), (0, 0, .95)], [.07, .045, 0], EMAS, 4)
    for s in (-1, 1):
        R.bola((s * .09, .15, .63), .04, MATA, 4, 2, pijar=1.0)
    # jambul abu yang tersapu ke belakang
    for x, t in ((-.04, .17), (.04, .22)):
        R.pipa([(x, .2, .54), (x * 1.6, .2 + t * .6, .4), (x * 2.0, .2 + t, .24)], [.035, .025, 0], ABU_TUA, 3)
    for s in (-1, 1):
        # lengan sayap, lalu bulu satu per satu
        R.pipa([(s * .12, .06, .16), (s * .45, .12, .26), (s * .8, .1, .16)], [.075, .055, .03], ABU, 4)
        for k in range(6):
            u = k / 5
            p = Vector((s * (.24 + .58 * u), .1, .2 + .05 * math.sin(u * 3.1)))
            q = p + Vector((s * (.02 + .42 * u * u), -.02, -.44 - .16 * math.sin(u * 3.1) + .3 * u * u))
            n = Vector(((q - p).z, 0, -(q - p).x)).normalized() * .062
            m = p.lerp(q, .62)
            R.muka([B(p - n * .8), B(m - n), B(m + n), B(p + n * .8)], [ABU, ABU_TUA, ABU_TUA, ABU])
            R.muka([B(m + n), B(m - n), B(q)], [ABU_TUA, ABU_TUA, BARA_], pijar=.55)
            R.muka([B(p + n * .8), B(m + n), B(m - n), B(p - n * .8)], [ABU, ABU_TUA, ABU_TUA, ABU])
            R.muka([B(q), B(m - n), B(m + n)], [BARA_, ABU_TUA, ABU_TUA], pijar=.55)
    for k in range(-2, 3):
        d = Vector((k * .09, .02, -.86 + abs(k) * .05))
        M = [B(p) for p in ((k * .02 - .03, .02, -.42), (d.x - .045, .02 + abs(k) * .01, d.z + .1), (d.x, .02, d.z), (d.x + .045, .02 + abs(k) * .01, d.z + .1), (k * .02 + .03, .02, -.42))]
        R.muka(M, ABU_TUA)
        R.muka(M[::-1], ABU_TUA)
    # retak bara di dada
    for s in (-1, 1):
        R.pipa([(s * .05, -.1, .34), (s * .11, -.14, .16), (s * .06, -.17, 0)], [.006, .02, 0], BARA_, 3, pijar=1.0)


# --- bos ---

def akarmurka(R):
    """Beringin raksasa berwajah; dasar di y = 0, tinggi sekitar 2."""
    def batang(k):
        r, y = k
        return [(r * (1 + .16 * math.sin(a * 5 + y * 6)) * math.cos(a), y, r * (1 + .16 * math.sin(a * 5 + y * 6)) * math.sin(a)) for a in [i / 18 * math.tau for i in range(18)]]
    R.rangkai([batang(k) for k in ((.56, 0), (.4, .2), (.33, .5), (.36, .8), (.34, 1.05), (.42, 1.28), (.2, 1.42))], lambda t: campur(KAYU_TUA_, KAYU_, t), KAYU)
    for k in range(9):
        a = k / 9 * math.tau + .35
        c, s = math.cos(a), math.sin(a)
        b = .25 * math.sin(k * 2.7)
        R.pipa([(c * .28, .42, s * .28), (c * .55, .16, s * .55), (math.cos(a + b) * .85, .08, math.sin(a + b) * .85), (math.cos(a + b * 1.6) * 1.15, .0, math.sin(a + b * 1.6) * 1.15)], [.15, .11, .07, 0], KAYU_, 7, KAYU)
    cabang = [(-.9, 1.62, .05), (.9, 1.66, 0), (-.55, 1.8, -.45), (.55, 1.82, -.4), (0, 1.9, .05), (-.4, 1.76, .42), (.42, 1.72, .4), (0, 1.66, -.62)]
    for i, p in enumerate(cabang):
        p = Vector(p)
        R.pipa([(0, 1.15, 0), (p.x * .45, 1.3 + .1 * (i % 3), p.z * .5), p], [.17, .11, .05], KAYU_, 7, KAYU)
        R.bola(p + Vector((0, .06, 0)), (.38, .24, .36), DAUN if i % 2 else DAUN_TUA, 10, 6, licin=False)
        R.bola(p + Vector((.16 * math.sin(i * 2), .2, .12 * math.cos(i * 3))), (.24, .15, .24), DAUN, 8, 5, licin=False)
    # akar gantung
    for k in range(14):
        a = k * 2.399
        rr = .55 + .35 * ((k * 7) % 5) / 5
        x, z = math.cos(a) * rr, math.sin(a) * rr * .7
        if z > .2 and abs(x) < .4:
            x += .5 if x >= 0 else -.5
        R.pipa([(x, 1.62, z), (x + .03, 1.2, z), (x - .02, .75 - .2 * (k % 3), z + .02)], [.035, .025, 0], KAYU_TUA_, 4, KAYU)
    # wajah
    R.pipa([(-.34, 1.06, .28), (-.18, 1.12, .42), (0, 1.0, .42), (.18, 1.12, .42), (.34, 1.06, .28)], [.03, .08, .07, .08, .03], KAYU_TUA_, 6, KAYU)
    mata(R, .16, .96, .37, .085)
    R.pipa([(0, .98, .4), (0, .74, .5)], [.05, .09], KAYU_, 6, KAYU)
    R.lempeng([(-.25, .58, .39), (-.1, .66, .41), (.1, .66, .41), (.25, .58, .39), (.14, .38, .4), (-.14, .38, .4)], (0, 0, .06), HITAM)
    R.lempeng([(-.17, .55, .43), (.17, .55, .43), (.1, .43, .43), (-.1, .43, .43)], (0, 0, .03), MERAH, pijar=1.0)
    for x in (-.15, -.05, .05, .15):
        R.pipa([(x, .66, .43), (x, .55, .46)], [.035, 0], TULANG, 4)
        R.pipa([(x * .8, .39, .43), (x * .8, .48, .46)], [.03, 0], TULANG, 4)
    for s in (-1, 1):
        R.pipa([(s * .3, .9, .2), (s * .62, .8, .42), (s * .78, .45, .62), (s * .72, .18, .8)], [.13, .09, .07, .04], KAYU_, 7, KAYU)
        for d in (-.14, 0, .14):
            R.pipa([(s * .72, .18, .8), (s * (.72 + d), .02, .98)], [.045, 0], KAYU_TUA_, 4, KAYU)


def watumurka(R):
    """Dwarapala batu candi: jongkok berisi, gada di tangan."""
    R.balok((0, -.02, 0), (.78, .56, .5), BATU_, BATU, tirus=1.18)
    R.balok((0, -.35, 0), (.84, .14, .56), BATU_TUA, BATU)
    R.lempeng([(-.2, -.4, .3), (.2, -.4, .3), (.13, -.82, .34), (-.13, -.82, .34)], (0, 0, .06), MERAH, BATU)
    R.bola((0, -.12, .2), (.32, .24, .16), BATU_, 10, 6, BATU)
    R.cincin((0, -.35, .29), .09, .03, EMAS, 10, 4)
    R.pipa([(-.36, .22, .22), (0, .0, .34), (.36, .22, .22)], .045, EMAS, 5)
    R.bola((0, .1, .3), .07, MATA_HIJAU, 8, 4, pijar=1.0)
    # kepala bertaring, rambut ikal, anting
    R.bola((0, .5, .07), (.27, .25, .24), BATU_, 12, 8, BATU)
    R.balok((0, .6, .28), (.4, .07, .1), BATU_TUA, BATU)
    mata(R, .11, .52, .28, .062)
    R.bola((0, .46, .31), (.07, .07, .07), BATU_, 8, 5, BATU)
    R.pipa([(-.17, .39, .26), (0, .36, .31), (.17, .39, .26)], .035, HITAM, 5)
    taring(R, .11, .4, .31, .13, .035)
    for k in range(9):
        a = -1.9 + k * .475
        R.bola((math.sin(a) * .26, .52 + math.cos(a) * .24, .03), .09, BATU_TUA, 7, 4, BATU, licin=False)
    for k, (w, y) in enumerate(((.34, .76), (.24, .86), (.14, .95))):
        R.balok((0, y, .05), (w, .1, w), EMAS if k == 1 else BATU_TUA, BATU, tirus=.8)
    R.pipa([(0, .98, .05), (0, 1.1, .05)], [.06, 0], EMAS, 6)
    for s in (-1, 1):
        R.cincin((s * .3, .43, .08), .07, .025, EMAS, 10, 4)
        R.balok((s * .5, .24, 0), (.3, .26, .36), BATU_TUA, BATU, tirus=.8)
        R.bola((s * .52, .4, 0), (.15, .09, .17), LUMUT, 8, 4, BATU, licin=False)
        R.pipa([(s * .56, .18, 0), (s * .72, -.1, .06), (s * .68, -.34, .26)], [.14, .11, .12], BATU_, 8, BATU, licin=False)
        R.cincin((s * .7, -.22, .17), .12, .03, EMAS, 10, 4, tegak=False)
        R.balok((s * .68, -.4, .32), (.24, .2, .22), BATU_, BATU)
        R.pipa([(s * .24, -.38, 0), (s * .5, -.55, .2), (s * .46, -.9, .14)], [.18, .15, .11], BATU_, 8, BATU, licin=False)
        R.balok((s * .46, -.95, .2), (.3, .12, .42), BATU_TUA, BATU, tirus=.8)
        # retakan menyala
        R.pipa([(s * .12, .26, .29), (s * .2, .1, .31), (s * .14, -.04, .34), (s * .26, -.18, .29)], [.008, .022, .018, 0], MATA_HIJAU, 3, pijar=1.0)
    R.pipa([(.68, -.75, .36), (.68, -.3, .38), (.72, .25, .36), (.76, .55, .34)], [.05, .07, .13, .16], BATU_TUA, 8, BATU, licin=False)
    R.bola((.77, .63, .34), .14, BATU_, 8, 5, BATU, licin=False)
    R.cincin((.74, .38, .35), .15, .035, EMAS, 12, 4, tegak=False)


def penelankapal(R):
    R.bola((0, .42, -.2), (.56, .58, .52), GURITA, 18, 12, SISIK)
    R.bola((0, .08, .08), (.52, .32, .42), GURITA, 14, 8, SISIK)
    for x, y, z, r in ((-.3, .82, -.05, .09), (.25, .9, -.2, .11), (.42, .62, -.35, .08), (-.45, .55, -.4, .1), (0, .98, -.3, .07)):
        R.bola((x, y, z), r, GURITA_MUDA, 7, 4)
    for s in (-1, 1):
        R.bola((s * .36, .3, .24), (.15, .15, .1), TULANG, 10, 6)
        R.bola((s * .36, .3, .33), (.06, .11, .03), MATA, 8, 5, pijar=1.0)
        R.pipa([(s * .14, .42, .3), (s * .36, .5, .32), (s * .56, .4, .18)], [.05, .08, .03], GURITA, 6)
    for k in range(8):
        a = math.pi / 2 + (k + .5) / 8 * math.tau
        c, s = math.cos(a), math.sin(a)
        g = 1 if k % 2 else -1
        jalur = [(.3, .0, 0), (.6, -.25, 0), (.85, -.55, .08 * g), (1.08, -.7, .16 * g), (1.25, -.55, .2 * g), (1.2, -.38, .16 * g)]
        P = [(c * r - s * t, y, s * r + c * t) for r, y, t in jalur]
        R.pipa(P, [.17, .14, .11, .08, .045, 0], lambda t: campur(GURITA, GURITA_MUDA, t), 8)
        for i in range(1, 4):
            p = Vector(P[i])
            R.bola(p + Vector((0, .11 - i * .015, 0)), .04, MATA_HIJAU if i == 2 else GURITA_MUDA, 5, 3, pijar=.8 if i == 2 else 0)
    # bangkai kapal di mulutnya
    lambung = [(-.78, .02, .02), (-.55, .13, .14), (-.15, .18, .2), (.3, .16, .18), (.62, .08, .14), (.82, .02, .05)]
    R.rangkai([[(x, -.1 - d * .9, .56), (x, -.1 - d * .3, .56 + w), (x, -.04 + (x * x) * .12, .56 + w), (x, -.04 + (x * x) * .12, .56 - w), (x, -.1 - d * .3, .56 - w)] for x, w, d in lambung], KAYU_, KAYU)
    for x in (-.45, -.2, .05, .3):
        R.pipa([(x, -.04, .72), (x, -.28, .7)], .018, KAYU_TUA_, 4)
    for x, h, m in ((-.3, .52, -.1), (.28, .38, .16)):
        R.pipa([(x, -.04, .58), (x + m, h - .08, .62)], [.035, .02], KAYU_TUA_, 6, KAYU)
        R.pipa([(x + m * .7 - .2, h * .55, .62), (x + m * .7 + .2, h * .62, .62)], .016, KAYU_TUA_, 4)
        R.lempeng([(x + m * .7 - .18, h * .53, .63), (x + m * .7 + .17, h * .6, .63), (x + m * .5 + .12, h * .26, .66), (x + m * .5, h * .33, .66), (x + m * .5 - .14, h * .18, .66)], (0, 0, .015), TULANG)
    R.bola((.62, .1, .6), .065, MATA, 6, 4, pijar=1.0)
    for s in (-1, 1):
        R.pipa([(s * .3, -.12, .3), (s * .55, -.3, .66), (s * .5, -.04, .78), (s * .42, .06, .62)], [.14, .1, .06, 0], GURITA, 8)


def kidungbeku(R):
    gaun = [(.68, -1.0), (.6, -.85), (.4, -.55), (.24, -.2), (.17, .08)]
    R.rangkai([[(r * (1 + (.14 if i % 2 else -.06) * (1 - n / 5)) * math.cos(i / 20 * math.tau), y, r * (1 + (.14 if i % 2 else -.06) * (1 - n / 5)) * math.sin(i / 20 * math.tau) * .8) for i in range(20)] for n, (r, y) in enumerate(gaun)], lambda t: campur(ES_TUA, PUTIH, t))
    for i in range(14):
        a = i / 14 * math.tau
        c, s = math.cos(a), math.sin(a) * .8
        R.rangkai([[(c * .55, -.72, s * .55)], [(c * .72 - s * .07, -.96, s * .72 + c * .07), (c * .8, -.96, s * .8), (c * .72 + s * .07, -.96, s * .72 - c * .07)], [(c * .86, -1.14 - .08 * (i % 2), s * .86)]], ES)
    R.bola((0, .16, 0), (.2, .24, .15), ES, 12, 8)
    R.cincin((0, -.02, 0), .18, .035, MATA_BIRU, 14, 4, pijar=1.0, tegak=False)
    R.bola((0, .5, .02), (.16, .19, .15), PUTIH, 12, 8)
    mata(R, .06, .53, .15, .033, MATA_BIRU)
    R.bola((0, .41, .15), (.045, .06, .025), HITAM, 8, 4)
    # rambut panjang
    for x in (-.14, -.05, .05, .14):
        R.pipa([(x * .8, .62, -.05), (x * 1.6, .35, -.2), (x * 2.4, -.05, -.3), (x * 2.0, -.45, -.45)], [.07, .08, .05, 0], ES_TUA, 6)
    for k in range(-3, 4):
        a = k * .34
        t = .34 - abs(k) * .055
        d = Vector((math.sin(a), math.cos(a), 0))
        p = Vector((0, .56, .0)) + d * .13
        R.rangkai([[p], [p + d * .08 + Vector(v) for v in ((-.035, 0, 0), (0, 0, .035), (.035, 0, 0), (0, 0, -.035))], [p + d * t]], lambda u: campur(MATA_BIRU, PUTIH, u), pijar=.7)
    for s in (-1, 1):
        R.pipa([(s * .18, .28, 0), (s * .45, .2, .1), (s * .62, .38, .26), (s * .68, .56, .3)], [.065, .05, .04, .025], ES, 7)
        for d in (-.07, 0, .07):
            R.pipa([(s * .68, .56, .3), (s * (.74 + d), .7, .34)], [.018, 0], PUTIH, 4)
        R.bola((s * .2, .29, 0), (.09, .07, .08), PUTIH, 8, 5)
        # sayap kristal es di punggung
        for i, (x, y) in enumerate(((1.15, .85), (1.3, .4), (1.05, -.02))):
            a, b = Vector((s * .14, .2 - i * .08, -.16)), Vector((s * x, y, -.34))
            m = a.lerp(b, .6)
            R.rangkai([[a], [m + Vector(v) for v in ((0, .09, 0), (0, 0, .035), (0, -.09, 0), (0, 0, -.035))], [b]], lambda u: campur(ES_TUA, PUTIH, u), pijar=.15)
    for i in range(7):
        a = i / 7 * math.tau
        p = Vector((math.cos(a) * .85, -.35 + .2 * math.sin(i * 2.6), math.sin(a) * .6))
        R.rangkai([[p - Vector((0, .13, 0))], [p + Vector(v) for v in ((-.05, 0, 0), (0, 0, .05), (.05, 0, 0), (0, 0, -.05))], [p + Vector((0, .13, 0))]], MATA_BIRU, pijar=1.0)


DAFTAR = [("bayang", bayang), ("kembar", kembar), ("pelontar", pelontar), ("perisai", perisai), ("penyelam", penyelam), ("pengikat", pengikat),
          ("penyanyi", penyanyi), ("cermin", cermin), ("penelan", penelan), ("ranjau", ranjau), ("ubur", ubur), ("topeng", topeng_), ("pariinduk", pariinduk), ("kawanan", kawanan),
          ("akarmurka", akarmurka), ("watumurka", watumurka), ("penelankapal", penelankapal), ("kidungbeku", kidungbeku)]


def buat(nama, f):
    R = Bentuk()
    f(R)
    return R.jadi(nama, balik=False)


def ekspor(berkas, daftar, jauh, lantai=None):
    bersih()
    isi = []
    for nama, f in daftar:
        o = buat(nama, f)
        b = pohon_bvh([o])
        isi.append(urai(o, lambda P, N: .2 + .8 * celah(P, N, b, jauh, 20, lantai=lantai)))
    tulis(berkas + ".sbm", isi)
    simpan(berkas)


if __name__ == "__main__":
    ekspor("musuh", DAFTAR, .6)
