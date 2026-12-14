#!/usr/bin/env python3
"""Regenerate the bundled (subsetted + gzipped) fallback fonts.

Glyph embeds two fonts purely as glyph fallbacks for TUIs (spinners,
status icons, box drawing...). Shipping the upstream files verbatim
would add ~3.9 MB to every binary; instead we subset them to the ranges
a terminal actually emits and gzip the result (~0.9 MB embedded).
Glyph outlines and hinting of retained glyphs are preserved verbatim;
dropping a glyph only affects codepoints outside the ranges below
(system fonts can still fill those gaps at runtime).

Requires: fontTools (`pip install fonttools`).

Upstream sources (SHA256 of the files downloaded for the current assets):
  * Noto Sans Symbols 2 (SIL OFL 1.1)
    https://fonts.gstatic.com/s/notosanssymbols2/v25/I_uyMoGduATTei9eI8daxVHDyfisHr71ypM.ttf
    sha256 f56f4b90e7653ee69d88593c337bd9bb3cad6e4c0d1b4ef55bf0424ec8cc7c95
  * Symbols Nerd Font Mono (Nerd Fonts; see
    assets/fonts/SymbolsNerdFontMono-LICENSE.txt)
    https://github.com/ryanoasis/nerd-fonts/raw/master/patched-fonts/NerdFontsSymbolsOnly/SymbolsNerdFontMono-Regular.ttf
    sha256 fe471e538392f51910faab985fa8e192a39dd3426125edd15b71b3680df0e749

Usage: subset-bundled-fonts.py <noto.ttf> <nerd.ttf>   (paths or URLs)
Writes assets/fonts/*.ttf.gz next to this script's repository root.
"""
import gzip
import subprocess
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / "assets" / "fonts"

# (output name, unicode ranges to keep, extra subset options)
FONTS = [
    (
        "NotoSansSymbols2-Regular.ttf.gz",
        # Combining marks, punctuation/arrows/math/technical/box/
        # geometric/misc/dingbats/Braille (U+2000-2BFF), emoticons and
        # coloured-square blocks, octants/sextants. Dropped: Latin,
        # Linear B, musical notation, pictographs already provided by
        # egui's bundled Noto Emoji, I Ching hexagrams.
        "U+0300-036F,U+2000-2BFF,U+1F600-1F64F,U+1F7E0-1F7EB,U+1FB00-1FBFF",
        ["--drop-tables+=vhea,vmtx"],
    ),
    (
        "SymbolsNerdFontMono-Regular.ttf.gz",
        # Complete BMP: powerline, all Private Use Area icon sets that
        # live in the BMP (Font Awesome, devicons, codicons, octicons,
        # seti, weather, linux...). The single SMP set, Material Design
        # (~6.9k glyphs in U+F0000+), is left to a system Nerd Font.
        "U+2000-2FFF,U+E000-F8FF",
        [],
    ),
]


def fetch(path_or_url: str, dest: Path) -> Path:
    if path_or_url.startswith(("http://", "https://")):
        print(f"downloading {path_or_url}")
        urllib.request.urlretrieve(path_or_url, dest)
    else:
        dest = Path(path_or_url)
    return dest


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    for (out_name, unicodes, extra), src in zip(FONTS, sys.argv[1:]):
        font_path = fetch(src, OUT_DIR / "tmp-src.ttf")
        raw = OUT_DIR / "tmp-subset.ttf"
        cmd = [
            sys.executable, "-m", "fontTools.subset", str(font_path),
            f"--output-file={raw}", f"--unicodes={unicodes}", *extra,
        ]
        print("+", " ".join(cmd))
        subprocess.run(cmd, check=True)
        # Deterministic gzip (no name/timestamp) so rebuilds are stable.
        with open(raw, "rb") as fin, open(OUT_DIR / out_name, "wb") as fout:
            with gzip.GzipFile(filename="", mode="wb", compresslevel=9,
                               mtime=0, fileobj=fout) as gz:
                gz.write(fin.read())
        raw.unlink()
        print("wrote", OUT_DIR / out_name)
    tmp = OUT_DIR / "tmp-src.ttf"
    if tmp.exists():
        tmp.unlink()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
