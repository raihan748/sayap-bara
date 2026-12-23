"""Kolosal: gemuk, kepala besar, sayap pendek tebal, lempeng punggung, gada di ujung ekor."""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bara as b

V = b.V
b.N = [V(0, .35, 2.5), V(0, .7, 3.25), V(0, 1.05, 3.85), V(0, 1.35, 4.4), V(0, 1.55, 4.9), V(0, 1.6, 5.4)]
b.EK = b.rantai_ekor(1.0, .04)
b.PROFIL = [(-11.5, .18, .18, .18), (-10, .26, .26, .24), (-8, .42, .44, .40), (-6, .66, .68, .62), (-4.3, .96, .96, .92), (-3, 1.30, 1.30, 1.20), (-1.9, 1.62, 1.55, 1.50),
            (-.6, 1.66, 1.60, 1.62), (.8, 1.80, 1.62, 1.80), (1.9, 1.72, 1.55, 1.76), (2.7, 1.34, 1.34, 1.40), (3.6, 1.00, 1.04, 1.02), (4.8, .80, .82, .76), (5.7, .66, .68, .62)]
b.bentuk_sayap((1.25, 1.15, 1.4), (2.9, 1.75, .6), (4.5, 1.75, 1.8), [(7.6, 1.45, .9), (7.0, 1.4, -1.3), (5.5, 1.35, -2.7), (3.4, 1.3, -3.2)], (1.2, .7, -2.6), [.16, .16, .16], 1.7, 1.6, .8)
b.KAKI_D = [(1.35, -.6, 1.75), (1.85, -1.55, 1.2), (1.75, -2.4, 1.75), V(1.8, -2.9, 1.95), .66, True]
b.KAKI_B = [(1.2, -.5, -1.75), (1.8, -1.55, -1.0), (1.7, -2.25, -2.1), V(1.75, -2.9, -1.8), .84, True]
b.KS, b.TK, b.DURI_H, b.EKS = 1.45, .6, 0, 0
b.MOTIF = "ceplok"
b.susun()
b.pas_duduk()


def lempeng(R, q):
    """Tiga lajur lempeng tebal di punggung."""
    n = 12 if q else 7
    for i in range(n):
        z = -6.8 + 11.6 * i / (n - 1)
        if 1.3 < z < 3.3:
            continue
        p = min(b.GARIS, key=lambda g: abs(g.z - z))
        r = b.profil(z)
        bb = b.bobot_badan(z)
        besar = .35 + r[0] * .55
        for miring, k in ((0, 1.0), (.8, .7), (-.8, .7)):
            d = V(math.sin(miring), math.cos(miring), 0)
            s = V(math.cos(miring), -math.sin(miring), 0)
            o = V(p.x, p.y, z) + V(math.sin(miring) * r[0], math.cos(miring) * r[1], 0) * .96
            L, w = besar * k, besar * k * .62
            alas = [o + V(0, 0, L * .7), o + s * w, o + V(0, 0, -L * .7), o - s * w]
            puncak = o + d * L * .95 + V(0, 0, -L * .55)
            for j in range(4):
                b.lembar(R, [alas[j], alas[(j + 1) % 4], puncak], bb, uv=[(.1, .15), (.9, .15), (.5, .75 if j % 2 else .6)])


def gada(R, q):
    """Bonggol berduri di ujung ekor."""
    o = b.EK[9] + V(0, 0, -.3)
    bb = [("tail8", 1)]
    R.bola(o, (.85, .65, 1.0), bb, b.PUTIH, b.KULIT, (10, 7) if q else (6, 4))
    for d in (V(1, .2, 0), V(-1, .2, 0), V(0, 1, 0), V(.7, .1, -.8), V(-.7, .1, -.8), V(0, .2, -1)):
        d = d.normalized()
        s = d.orthogonal().normalized() * .28
        t = d.cross(s)
        u = o + d * 1.75
        for a, c in ((s, t), (t, -s), (-s, -t), (-t, s)):
            b.lembar(R, [o + d * .5 + a, o + d * .5 + c, u], bb, uv=[(.1, .5), (.9, .5), (.5, 1)])


b.HIAS = [lempeng, gada]
b.buat("kolosal")
