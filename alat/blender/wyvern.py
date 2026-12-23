"""Wyvern: tanpa kaki depan, ramping, leher panjang, sayap besar runcing."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bara as b

b.N = [b.V(0, .35, 2.5), b.V(0, 1.15, 3.4), b.V(0, 2.2, 4.0), b.V(0, 3.3, 4.55), b.V(0, 4.15, 5.35), b.V(0, 4.3, 6.4)]
b.EK = b.rantai_ekor(1.34, .05)
b.PROFIL = [(-14.6, .03, .03, .03), (-12, .09, .10, .09), (-9, .17, .19, .16), (-6.5, .26, .29, .25), (-4.3, .38, .42, .37), (-3, .52, .57, .52), (-1.9, .66, .72, .68),
            (-.6, .56, .66, .62), (.8, .78, .84, .96), (1.9, .82, .90, 1.02), (2.7, .58, .72, .72), (3.6, .36, .44, .41), (4.8, .29, .34, .31), (5.7, .27, .31, .28), (6.7, .30, .30, .28)]
b.bentuk_sayap((.6, .65, 1.5), (3.7, 1.15, 1.3), (7.3, 1.2, 3.4), [(16.4, .9, -2.4), (11.0, .85, -2.8), (7.0, .8, -3.8), (3.2, .75, -3.9)], (.45, .25, -2.8), [.36, .36, .32], .85, .9, 1.0)
b.KAKI_D[5] = False
b.KAKI_B[4] = .46
b.KS, b.TK, b.DURI_H, b.EKS = .88, 1.15, .65, 1.15
b.MOTIF = "liris"
b.susun()
b.pas_duduk()


def sengat(R, q):
    """Mata tombak di ujung ekor."""
    o = b.EK[9]
    bb = b.bobot_badan(o.z - 1)
    for s in (1, -1):
        b.lembar(R, [o + b.V(0, 0, -.6), o + b.V(.75 * s, 0, -2.2), o + b.V(0, .1, -4.0)], bb, uv=[(.2, .5), (.8, .9), (.5, 1)])
        b.lembar(R, [o + b.V(0, 0, -.6), o + b.V(0, .55 * s, -2.0), o + b.V(0, .1, -4.0)], bb, uv=[(.2, .5), (.8, .9), (.5, 1)])


b.HIAS = [sengat]
b.buat("wyvern")
