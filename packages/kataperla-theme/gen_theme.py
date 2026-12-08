#!/usr/bin/env python3
"""Hasilkan semua aset tema Kataperla OS dari palette.json (palet hidup v1.0).

Keluaran (ditulis ke direktori OUT, default ./out):
  color-schemes  : KataperlaOnyxNight.colors, KataperlaBoneDay.colors (KDE Plasma)
  konsole        : Kataperla.profile, KataperlaOnyxNight.colorscheme
  wallpapers     : Kataperla-Onyx-Night, Kataperla-Bone-Day (SVG 3840x2160 + metadata)
  look-and-feel  : org.kataperla.desktop
Skrip gagal (exit 1) bila ada pasangan teks/latar di bawah ambang kontras WCAG.
Pakai: python3 gen_theme.py [--out DIR]
"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SF = sys.argv[sys.argv.index("--out") + 1] if "--out" in sys.argv else os.path.join(HERE, "out")
PALETTE = os.path.join(HERE, "palette.json")
pal = json.load(open(PALETTE, encoding="utf-8"))["palet"]
C = {name: hx for fam in pal.values() for name, hx in fam}
assert len(C) == 18, "palet harus 18 warna"

# Warna mesin (hanya terminal/diff; keputusan owner 6 Des 2026). Bukan bagian UI desktop.
MACHINE = {"green": "#8FA67E", "red": "#C96B60"}

def rgb(h): h = h.lstrip("#"); return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))
def lum(h):
    c = [x / 255 for x in rgb(h)]
    c = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c]
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
def contrast(a, b):
    x, y = sorted([lum(a), lum(b)], reverse=True); return (x + 0.05) / (y + 0.05)
def kde(h): return ",".join(map(str, rgb(h)))

SCHEMES = {
 "KataperlaOnyxNight": dict(title="Kataperla Onyx Night", sections={
   "Window":        dict(bg="Charcoal", alt="Ink",      fg="Bone", inactive="Concrete"),
   "View":          dict(bg="Ink",      alt="Charcoal", fg="Bone", inactive="Concrete"),
   "Button":        dict(bg="Graphite", alt="Charcoal", fg="Bone", inactive="Fog"),
   "Selection":     dict(bg="Cognac",   alt="Chocolate",fg="Bone", inactive="Cream"),
   "Tooltip":       dict(bg="Espresso", alt="Chocolate",fg="Cream",inactive="Sand"),
   "Complementary": dict(bg="Ink",      alt="Charcoal", fg="Bone", inactive="Concrete"),
   "Header":        dict(bg="Ink",      alt="Charcoal", fg="Fog",  inactive="Concrete"),
  }, link="Camel", visited="Dusty Rose", negative="Dusty Rose", neutral="Camel", positive="Sand",
  focus="Cognac", hover="Camel",
  wm=dict(activeBackground="Ink", activeForeground="Bone", inactiveBackground="Charcoal", inactiveForeground="Concrete")),
 "KataperlaBoneDay": dict(title="Kataperla Bone Day", sections={
   "Window":        dict(bg="Shell",    alt="Bone",     fg="Ink",  inactive="Graphite"),
   "View":          dict(bg="Bone",     alt="Shell",    fg="Ink",  inactive="Graphite"),
   "Button":        dict(bg="Bone",     alt="Fog",      fg="Ink",  inactive="Graphite"),
   "Selection":     dict(bg="Burgundy", alt="Oxblood",  fg="Shell",inactive="Blush"),
   "Tooltip":       dict(bg="Espresso", alt="Chocolate",fg="Cream",inactive="Sand"),
   "Complementary": dict(bg="Ink",      alt="Charcoal", fg="Bone", inactive="Concrete"),
   "Header":        dict(bg="Blush",    alt="Shell",    fg="Oxblood", inactive="Rosewood"),
  }, link="Burgundy", visited="Chocolate", negative="Burgundy", neutral="Chocolate", positive="Cognac",
  focus="Burgundy", hover="Rosewood",
  wm=dict(activeBackground="Blush", activeForeground="Oxblood", inactiveBackground="Shell", inactiveForeground="Rosewood")),
}

def check_scheme(name, s):
    errs = []
    for sec, v in s["sections"].items():
        need = 7 if sec in ("Window", "View") else 4.5   # teks badan AAA, kontrol/sorotan AA
        if contrast(C[v["fg"]], C[v["bg"]]) < need: errs.append(f"{name}/{sec} fg {v['fg']} on {v['bg']} < {need}")
        if contrast(C[v["inactive"]], C[v["bg"]]) < 3: errs.append(f"{name}/{sec} inactive {v['inactive']} on {v['bg']} < 3")
        if sec in ("View", "Window"):
            for k in ("link", "visited", "negative", "neutral", "positive"):
                if contrast(C[s[k]], C[v["bg"]]) < 4.5: errs.append(f"{name}/{sec} {k} {s[k]} on {v['bg']} < 4.5")
    w = s["wm"]
    if contrast(C[w["activeForeground"]], C[w["activeBackground"]]) < 7: errs.append(f"{name} WM active < 7")
    return errs

def color_scheme(name, s):
    out = [f"[General]\nColorScheme={name}\nName={s['title']}\nshadeSortColumn=true\n",
           "[KDE]\ncontrast=4\n",
           "[ColorEffects:Disabled]\nColor=56,56,56\nColorAmount=0\nColorEffect=0\nContrastAmount=0.65\nContrastEffect=1\nIntensityAmount=0.1\nIntensityEffect=2\n",
           "[ColorEffects:Inactive]\nChangeSelectionColor=true\nColor=112,111,110\nColorAmount=0.025\nColorEffect=2\nContrastAmount=0.1\nContrastEffect=2\nEnable=false\nIntensityAmount=0\nIntensityEffect=0\n"]
    for sec, v in s["sections"].items():
        out.append(f"[Colors:{sec}]\n" + "\n".join([
            f"BackgroundAlternate={kde(C[v['alt']])}", f"BackgroundNormal={kde(C[v['bg']])}",
            f"DecorationFocus={kde(C[s['focus']])}", f"DecorationHover={kde(C[s['hover']])}",
            f"ForegroundActive={kde(C[s['hover']])}", f"ForegroundInactive={kde(C[v['inactive']])}",
            f"ForegroundLink={kde(C[s['link']])}", f"ForegroundNegative={kde(C[s['negative']])}",
            f"ForegroundNeutral={kde(C[s['neutral']])}", f"ForegroundNormal={kde(C[v['fg']])}",
            f"ForegroundPositive={kde(C[s['positive']])}", f"ForegroundVisited={kde(C[s['visited']])}"]) + "\n")
    out.append("[WM]\n" + "\n".join(f"{k}={kde(C[v])}" for k, v in s["wm"].items()) + "\n")
    return "\n".join(out)

def konsole_scheme(night=True):
    if night:
        bg, bgi, fg, title = "Ink", "Charcoal", "Bone", "Kataperla Onyx Night"
        ansi = [("Color0", "Ink"), ("Color1", MACHINE["red"]), ("Color2", MACHINE["green"]), ("Color3", "Camel"),
                ("Color4", "Sand"), ("Color5", "Dusty Rose"), ("Color6", "Fog"), ("Color7", "Bone")]
        intense = [("Color0", "Graphite"), ("Color1", "#D98A80"), ("Color2", "#A9BD9A"), ("Color3", "Sand"),
                   ("Color4", "Cream"), ("Color5", "Blush"), ("Color6", "Bone"), ("Color7", "Bone")]
    else:
        bg, bgi, fg, title = "Bone", "Shell", "Ink", "Kataperla Bone Day"
        ansi = [("Color0", "Ink"), ("Color1", "#9E3B33"), ("Color2", "#4E6B3E"), ("Color3", "Cognac"),
                ("Color4", "Chocolate"), ("Color5", "Burgundy"), ("Color6", "Graphite"), ("Color7", "Fog")]
        intense = [("Color0", "Charcoal"), ("Color1", "#7E2B25"), ("Color2", "#3B5530"), ("Color3", "Chocolate"),
                   ("Color4", "Espresso"), ("Color5", "Oxblood"), ("Color6", "Charcoal"), ("Color7", "Concrete")]
    val = lambda x: kde(C.get(x, x))
    lines = [f"[General]\nDescription={title}\nOpacity=0.96\nBlur=true\n",
             f"[Background]\nColor={val(bg)}\n", f"[BackgroundIntense]\nColor={val(bgi)}\n",
             f"[Foreground]\nColor={val(fg)}\n", f"[ForegroundIntense]\nColor={val(fg)}\n"]
    for (k, v), (_, vi) in zip(ansi, intense):
        lines.append(f"[{k}]\nColor={val(v)}\n"); lines.append(f"[{k}Intense]\nColor={val(vi)}\n")
    return "\n".join(lines)

def wallpaper(night):
    bg, bg2, line, mono, dot = (("Ink", "Charcoal", "Cognac", "Bone", "Burgundy") if night
                                else ("Bone", "Shell", "Camel", "Oxblood", "Burgundy"))
    o = 0.06 if night else 0.08
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">
  <defs>
    <radialGradient id="g" cx="0.68" cy="0.38" r="0.9">
      <stop offset="0" stop-color="{C[bg2]}"/><stop offset="1" stop-color="{C[bg]}"/>
    </radialGradient>
  </defs>
  <rect width="3840" height="2160" fill="url(#g)"/>
  <g fill="none" stroke="{C[line]}" stroke-opacity="0.55">
    <circle cx="2620" cy="820" r="520" stroke-width="2"/>
    <circle cx="2620" cy="820" r="660" stroke-width="1" stroke-opacity="0.3"/>
    <line x1="0" y1="1335" x2="3840" y2="1335" stroke-width="1.5"/>
  </g>
  <text x="2620" y="900" text-anchor="middle" font-family="Cormorant Garamond, serif" font-size="200"
        letter-spacing="40" fill="{C[mono]}" fill-opacity="{0.9 if night else 0.85}">KATAPERLA</text>
  <text x="2620" y="1010" text-anchor="middle" font-family="JetBrains Mono, monospace" font-size="38"
        letter-spacing="18" fill="{C[line]}">PRACTICE MAKES PEARLS · EST. 2026</text>
  <circle cx="2620" cy="1335" r="14" fill="{C[dot]}"/>
  <text x="240" y="2010" font-family="Inter, sans-serif" font-size="30" letter-spacing="10"
        fill="{C[mono]}" fill-opacity="{o * 6}">OLD MONEY × STREETWEAR × JAPANDI</text>
</svg>
"""

def files():
    f = {}
    for name, s in SCHEMES.items():
        f[f"usr/share/color-schemes/{name}.colors"] = color_scheme(name, s)
    f["usr/share/konsole/KataperlaOnyxNight.colorscheme"] = konsole_scheme(True)
    f["usr/share/konsole/KataperlaBoneDay.colorscheme"] = konsole_scheme(False)
    f["usr/share/konsole/Kataperla.profile"] = ("[Appearance]\nColorScheme=KataperlaOnyxNight\nFont=JetBrains Mono,11,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\n\n"
                                         "[General]\nName=Kataperla\nParent=FALLBACK/\n")
    for wp, night in (("Kataperla-Onyx-Night", True), ("Kataperla-Bone-Day", False)):
        f[f"usr/share/wallpapers/{wp}/contents/images/3840x2160.svg"] = wallpaper(night)
        f[f"usr/share/wallpapers/{wp}/metadata.json"] = json.dumps(
            {"KPlugin": {"Id": wp, "Name": wp.replace("-", " "), "License": "CC-BY-SA-4.0",
                         "Authors": [{"Name": "Kataperla"}]}}, indent=1) + "\n"
    lnf = "usr/share/plasma/look-and-feel/org.kataperla.desktop"
    f[f"{lnf}/metadata.json"] = json.dumps({"KPackageStructure": "Plasma/LookAndFeel", "KPlugin": {
        "Id": "org.kataperla.desktop", "Name": "Kataperla", "Description": "Palet hidup Kataperla v1.0",
        "License": "CC-BY-SA-4.0", "Authors": [{"Name": "Kataperla"}]},
        "X-Plasma-MainScript": "defaults"}, indent=1) + "\n"
    f[f"{lnf}/contents/defaults"] = ("[kdeglobals][General]\nColorScheme=KataperlaOnyxNight\n\n"
                                     "[kdeglobals][KDE]\nwidgetStyle=Breeze\n\n"
                                     "[kdeglobals][Icons]\nTheme=breeze-dark\n\n"
                                     "[plasmarc][Theme]\nname=default\n\n"
                                     "[Wallpaper]\nImage=Kataperla-Onyx-Night\n")
    f["usr/share/kataperla/palette.json"] = open(PALETTE, encoding="utf-8").read()
    return f

def main():
    errs = [e for n, s in SCHEMES.items() for e in check_scheme(n, s)]
    for s in SCHEMES.values():
        for k in ("link", "visited", "negative", "neutral", "positive", "focus", "hover"):
            assert s[k] in C, s[k]
    if errs:
        print("KONTRAS GAGAL:\n  " + "\n  ".join(errs)); sys.exit(1)
    check = "--check" in sys.argv
    stale = []
    for rel, content in files().items():
        p = os.path.join(SF, rel)
        if check:
            if not os.path.exists(p) or open(p, encoding="utf-8").read() != content: stale.append(rel)
            continue
        os.makedirs(os.path.dirname(p), exist_ok=True)
        open(p, "w", encoding="utf-8", newline="\n").write(content)
    if check and stale:
        print("Aset tema belum diperbarui, jalankan gen_theme.py:\n  " + "\n  ".join(stale)); sys.exit(1)
    print(("Cek OK" if check else "Aset tema ditulis") + f": {len(files())} file, kontras lulus untuk {len(SCHEMES)} skema.")

if __name__ == "__main__":
    main()