"""Amfiter: badan ular pendek tanpa kaki, sayap lebar berbulu bulat."""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bara as b

V = b.V
b.N = [V(0, .3, 2.5), V(0, .75, 3.3), V(0, 1.3, 3.95), V(0, 1.85, 4.55), V(0, 2.2, 5.2), V(0, 2.3, 5.95)]
b.EK = b.rantai_ekor(.98, .03, .6, .35)
b.PROFIL = [(-11.5, .04, .04, .04), (-10, .15, .16, .14), (-8, .30, .32, .28), (-6, .46, .49, .45), (-4.3, .60, .64, .60), (-3, .70, .74, .72), (-1.9, .74, .80, .80),
            (-.6, .72, .80, .80), (.8, .82, .88, .96), (1.9, .82, .90, .98), (2.7, .66, .74, .74), (3.6, .48, .54, .52), (4.8, .40, .45, .41), (5.7, .38, .42, .38), (6.2, .40, .38, .35)]
b.bentuk_sayap((.65, .65, 1.6), (2.7, .95, 1.0), (4.9, 1.05, 2.7), [(9.4, .85, 1.9), (9.8, .8, -1.4), (8.0, .76, -4.2), (4.6, .72, -5.6)], (.6, .25, -3.2), [-.16, -.18, -.16], .8, .75, .4)
b.KAKI_D[5] = b.KAKI_B[5] = False
b.KS, b.TK, b.DURI_H, b.EKS = .98, .45, .55, .9
b.MOTIF = "mega"
b.susun()
b.pas_duduk()


def helai(R, p, arah, L, w, bb, v):
    """Selembar bulu berujung bulat."""
    d = arah.normalized()
    s = V(-d.z, 0, d.x).normalized() * w
    a = p - d * L * .45
    b.lembar(R, [a - s * .5, p + d * L * .15 - s, p + d * L * .5 - s * .7, p + d * L * .62, p + d * L * .5 + s * .7, p + d * L * .15 + s, a + s * .5],
             bb, b.SAYAP, b.R_SAYAP, [(v, .70), (v, .80), (v + .02, .90), (v + .05, .93), (v + .08, .90), (v + .1, .80), (v + .1, .70)])


def bulu(R, q):
    n = 6 if q else 3
    for s, nm in ((1, "L"), (-1, "R")):
        m = lambda p: b.cermin(p, s)
        for f in range(3):
            for i in range(n):
                u = (i + .5) / n
                p = b.panel(f, u, 1)
                helai(R, m(p), m(p - b.SW), 1.7, .42 if q else .7, [(f"g{f}{nm}", 1 - u), (f"g{f + 1}{nm}", u)], .12 + .25 * f + .03 * i)
        for i in range(n):
            u = (i + .5) / n * .9
            p = b.dalam_(u, 1)
            helai(R, m(p), m(V(p.x * .1, 0, -1)), 1.6, .46 if q else .75, [("g3" + nm, 1 - u), ("hip", u)], .2 + .08 * i)
    # jambul bulu di kepala
    h = b.N[5]
    for x, y, z in ((0, 1.7, -1.5), (.55, 1.25, -1.6), (-.55, 1.25, -1.6), (.9, .6, -1.5), (-.9, .6, -1.5)):
        u = h + V(x, y, z)
        a = h + V(x * .3, .3, -.1)
        t = a.lerp(u, .65)
        b.lembar(R, [a, t + V(-.18, .1, 0), u, t + V(.18, -.1, 0)], [("head", 1)], b.SAYAP, b.R_SAYAP, [(.4, .75), (.45, .88), (.5, .93), (.55, .88)])


b.HIAS = [bulu]
b.buat("amfiter")
