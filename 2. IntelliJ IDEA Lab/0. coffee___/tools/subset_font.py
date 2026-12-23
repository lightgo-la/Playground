"""Shrinks Noto Sans KR to what the web app needs: python tools/subset_font.py <full NotoSansKR[wght].ttf>

Keeps Latin, the 2,350 common Hangul syllables (KS X 1001) and weights 400 to 700.
Needs fonttools. Full font: https://github.com/google/fonts/tree/main/ofl/notosanskr
"""
import sys
from io import BytesIO
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

OUTPUT = Path(__file__).parent.parent / "app/webApp/src/webMain/composeResources/font/NotoSansKR.ttf"

hangul = {bytes([a, b]).decode("euc-kr") for a in range(0xB0, 0xC9) for b in range(0xA1, 0xFF)}
latin = {chr(c) for c in [*range(0x20, 0x7F), *range(0xA0, 0x100)]} | set("–—‘’“”•…←→°℃×・")

options = subset.Options()
options.layout_features = ["kern", "ccmp", "locl", "mark", "mkmk"]
options.name_IDs = ["*"]
options.notdef_outline = True
options.hinting = False

font = TTFont(sys.argv[1])
subsetter = subset.Subsetter(options)
subsetter.populate(unicodes=[ord(c) for c in hangul | latin])
subsetter.subset(font)
smaller = BytesIO()
font.save(smaller)
smaller.seek(0)
instancer.instantiateVariableFont(TTFont(smaller), {"wght": (400, 700)}).save(OUTPUT)
print(f"{OUTPUT.name}: {OUTPUT.stat().st_size // 1024} KB")
