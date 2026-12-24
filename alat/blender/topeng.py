"""Pasukan Topeng: pahatan `sitopeng.py` dengan topeng merah, naga hijau laut, dan jatah segitiga musuh kecil."""
import os

PASUKAN = True
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "sitopeng.py"), encoding="utf-8") as f:
    exec(compile(f.read(), "sitopeng.py", "exec"))
if __name__ == "__main__":
    jalankan("topeng", LAPIS, KLIPS, 1024, 512, PANDANG(3.2, .15))
