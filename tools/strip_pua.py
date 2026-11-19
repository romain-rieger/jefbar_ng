"""Retire la zone à usage privé (U+E000–U+F8FF) des polices texte pour laisser la place aux icônes Phosphor.
usage : python3 strip_pua.py police.ttf [...]   (nécessite fonttools)"""
import sys
from fontTools.ttLib import TTFont
from fontTools import subset

for f in sys.argv[1:]:
    font = TTFont(f)
    keep = [c for c in font.getBestCmap() if not (0xE000 <= c <= 0xF8FF)]
    opts = subset.Options()
    opts.layout_features = ["*"]
    opts.name_IDs = ["*"]
    opts.notdef_outline = True
    opts.glyph_names = True
    sub = subset.Subsetter(opts)
    sub.populate(unicodes=keep)
    sub.subset(font)
    font.save(f)
