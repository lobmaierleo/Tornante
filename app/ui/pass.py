"""Zeichnet den Hintergrund: ein Südtiroler Alpenpass als langes Panorama (4000 x 1000), jede Seite zeigt einen Ausschnitt.
Aufruf in ui/: python3 pass.py schreibt public/pass-dunkel.svg und public/pass-hell.svg.
python3 pass.py --webseite schreibt den hochformatigen Pass der Webseite."""
import json, math, pathlib, random, sys
W, H = 4000, 1000
DUNKEL = dict(himmel=("#0F171B", "#1B292D", "#34474A"), fern="#33454A", fels="#465559", licht="#5B6A6D", schatten="#344246", geroell="#40524F", wald2="#22392F", wald2b="#2B463A",
              alm=("#3F6B48", "#2A4C37"), almlicht="#4F7C52", strasse="#B9BDB2", mauer="#1D3428", wald="#14261F", vorn="#0E1A17", nebel="#5B7272", nd=.30)
HELL = dict(himmel=("#F3F7F7", "#E9F1F0", "#D9E6E3"), fern="#C6D5D6", fels="#CFCFC6", licht="#E9E6DB", schatten="#AEB5B1", geroell="#C3CCB9", wald2="#8FAF97", wald2b="#A0BDA4",
            alm=("#A9CB94", "#8DB583"), almlicht="#BBD8A2", strasse="#FBF8EE", mauer="#6F9470", wald="#5F8A6B", vorn="#B4CEB6", nebel="#F2F7F5", nd=.55)
def misch(a, b, x): return '#' + ''.join(f'{round(int(a[i:i+2], 16) * x + int(b[i:i+2], 16) * (1 - x)):02X}' for i in (1, 3, 5))
def wellen(keim, teile):
    r = random.Random(keim); p = [(f, a, r.uniform(0, 6.28)) for f, a in teile]
    return lambda x: sum(a * math.sin(x / 1000 * f + q) for f, a, q in p)
def pfad(pts): return "M" + "L".join(f"{x:.0f} {y:.0f}" for x, y in pts)
def flaeche(pts, fuell, unten=H): return f'<path fill="{fuell}" d="{pfad(pts)}L{pts[-1][0]:.0f} {unten}L{pts[0][0]:.0f} {unten}Z"/>'

def kurve(punkte):
    """Weiche Linie durch Stützpunkte"""
    def f(x):
        for (x0, y0), (x1, y1) in zip(punkte, punkte[1:]):
            if x <= x1:
                u = max(0, (x - x0) / (x1 - x0)); return y0 + (y1 - y0) * (.5 - .5 * math.cos(math.pi * u))
        return punkte[-1][1]
    return f
def massiv(r, mitte, breite, hoehe, basis, c):
    """Dolomitstock: breite Wand mit gestuften Türmen, Facetten je nach Richtung hell oder dunkel, darunter Schuttkegel"""
    pts, x, stufe, rest = [], mitte - breite / 2, .5, 0
    while x < mitte + breite / 2:
        d = abs(x - mitte) / (breite / 2); huelle = (1 - d ** 2.6) ** .8
        if rest <= 0: stufe, rest = r.uniform(.58, 1), r.uniform(40, 130)
        s = r.uniform(9, 24); rest -= s
        pts.append((x, basis(x) - hoehe * huelle * (stufe + r.uniform(-.045, .045)))); x += s
    fuss = lambda x: basis(x) + 70
    aus = f'<path fill="{c["fels"]}" d="{pfad(pts)}L{pts[-1][0]:.0f} {fuss(pts[-1][0]):.0f}L{pts[0][0]:.0f} {fuss(pts[0][0]):.0f}Z"/>'
    hell, dunkel = "", ""
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        h = fuss(x0) - min(y0, y1); lang = r.uniform(.5, 1); dx = r.uniform(-5, 9)
        q = f"M{x0:.0f} {y0:.0f}L{x1:.0f} {y1:.0f}L{x1+dx:.0f} {y1+h*lang:.0f}L{x0+dx+2:.0f} {y0+h*lang*r.uniform(.8,1):.0f}Z"
        if y1 < y0 - 3: hell += q
        elif y1 > y0 + 5 or r.random() < .22: dunkel += q
    aus += f'<path fill="{c["licht"]}" d="{hell}"/><path fill="{c["schatten"]}" d="{dunkel}"/>'
    # Waagrechte Bänder im Fels
    for a in (.38, .62):
        aus += f'<path fill="none" stroke="{c["licht"]}" stroke-width="2.5" opacity=".35" d="{pfad([(x, y + (fuss(x) - y) * a + r.uniform(-3, 3)) for x, y in pts[2:-2]])}"/>'
    kegel = "".join(f"M{x:.0f} {basis(x)-r.uniform(14,52):.0f}l{r.uniform(34,70):.0f} 110h{-r.uniform(80,130):.0f}Z" for x in [mitte - breite * .5 + breite * k / 11 for k in range(12)])
    return aus + f'<path fill="{c["geroell"]}" d="{kegel}"/>'
def baum(x, y, h): return f"M{x:.0f} {y-h:.0f}l{h*.2:.0f} {h*.5:.0f}h{-h*.08:.0f}l{h*.17:.0f} {h*.55:.0f}h{-h*.58:.0f}l{h*.17:.0f} {-h*.55:.0f}h{-h*.08:.0f}Z"
BODEN = kurve([(-200, 690), (420, 668), (1330, 405), (1960, 640), (2590, 372), (3180, 590), (3800, 345), (4100, 380)])
KEHREN = [dict(oben=(1290, 420), unten=(890, 880), n=8, keim=3), dict(oben=(2560, 386), unten=(2230, 880), n=9, keim=9), dict(oben=(3770, 360), unten=(3420, 880), n=10, keim=4)]
def kehren(oben, unten, n, keim, c, bogen=(26, 235), dicke=(2, 13)):
    r = random.Random(keim); weite = [r.uniform(.78, 1.2) for _ in range(n + 2)]; pts = []
    for k in range(n * 30 + 1):
        s = k / 30; q = (1 - s / n) ** 1.35
        i = int(s); a = (bogen[0] + bogen[1] * q) * (weite[i] + (weite[i + 1] - weite[i]) * (s - i))
        x = oben[0] + (unten[0] - oben[0]) * q + a * 2 / math.pi * math.asin(.955 * math.cos(math.pi * s))
        pts.append((x, oben[1] + (unten[1] - oben[1]) * q - 5 * math.sin(2 * math.pi * s) * q, dicke[0] + dicke[1] * q))
    def band(d):
        l, e = [], []
        for j, (x, y, w) in enumerate(pts):
            x0, y0, _ = pts[max(0, j - 1)]; x1, y1, _ = pts[min(len(pts) - 1, j + 1)]
            m = math.hypot(x1 - x0, y1 - y0) or 1; nx, ny = -(y1 - y0) / m, (x1 - x0) / m
            l.append((x + nx * w * .6, y + ny * w * .36 + d * w)); e.append((x - nx * w * .6, y - ny * w * .36 + d * w))
        return pfad(l + e[::-1]) + "Z"
    return f'<path fill="{c["mauer"]}" d="{band(.5)}"/><path fill="{c["strasse"]}" d="{band(0)}"/>', pts
def panorama(dunkel):
    c = DUNKEL if dunkel else HELL; r = random.Random(5)
    d = f'<linearGradient id="h" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stop-color="{c["himmel"][0]}"/><stop offset=".3" stop-color="{c["himmel"][1]}"/><stop offset=".6" stop-color="{c["himmel"][2]}"/></linearGradient>'
    for n, y1, y2 in (("n1", 430, 690), ("n2", 640, 860)):
        d += f'<linearGradient id="{n}" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="{y1}" y2="{y2}"><stop offset="0" stop-color="{c["nebel"]}" stop-opacity="0"/><stop offset="1" stop-color="{c["nebel"]}" stop-opacity="{c["nd"]}"/></linearGradient>'
    d += f'<linearGradient id="a" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="380" y2="860"><stop offset="0" stop-color="{c["alm"][0]}"/><stop offset="1" stop-color="{c["alm"][1]}"/></linearGradient>'
    p = f'<rect width="{W}" height="{H}" fill="url(#h)"/>'
    fern = wellen(3, ((3.1, 34), (7.3, 22), (17, 10), (41, 5))); p += flaeche([(x, 520 + fern(x)) for x in range(0, W + 1, 14)], c["fern"])
    basis = kurve([(0, 560), (1150, 520), (1900, 590), (2500, 500), (3100, 560), (3700, 480), (4000, 500)])
    for m, b_, h in ((190, 420, 190), (1500, 330, 210), (1130, 560, 300), (2010, 420, 130), (2790, 380, 240), (2430, 520, 270), (3180, 400, 150), (3960, 420, 250), (3560, 620, 330)):
        p += massiv(r, m, b_, h, basis, c)
    ger = wellen(12, ((4, 10), (11, 9), (29, 4))); p += flaeche([(x, basis(x) + 42 + ger(x)) for x in range(0, W + 1, 14)], c["geroell"])
    p += f'<rect y="430" width="{W}" height="570" fill="url(#n1)"/>'
    w2 = wellen(17, ((3.7, 20), (9, 13), (21, 5))); kante = lambda x: basis(x) + 88 + w2(x)
    p += flaeche([(x, kante(x)) for x in range(0, W + 1, 14)], c["wald2"])
    p += f'<path fill="{c["wald2"]}" d="' + "".join(baum(x + r.uniform(-4, 4), kante(x) + 6, r.uniform(12, 30)) for x in range(0, W, 9)) + '"/>'
    # Die Wiese, die durch alle Seiten hindurch ansteigt
    u = wellen(40, ((7, 7), (19, 4), (47, 1.6))); y = lambda x: BODEN(x) + u(x)
    p += flaeche([(x, y(x)) for x in range(0, W + 1, 10)], "url(#a)")
    for g in ((1330, 1960), (2590, 3180), (3800, 4100)):
        rand = wellen(g[0], ((14, 16), (33, 7)))
        kamm = [(x, y(x)) for x in range(g[0], g[1], 10)]
        d += f'<linearGradient id="s{g[0]}" gradientUnits="userSpaceOnUse" x1="{g[0]}" x2="{g[1]}" y1="0" y2="0"><stop offset=".45" stop-color="{c["alm"][1]}"/><stop offset="1" stop-color="{c["alm"][1]}" stop-opacity="0"/></linearGradient>'
        p += f'<path fill="url(#s{g[0]})" d="{pfad(kamm)}L{g[1]} 900' + "".join(f"L{g[0] + 60 + rand(v) + (v-400)*.55:.0f} {v}" for v in range(900, int(y(g[0])) + 20, -20)) + 'Z"/>'
    strassen, alle = "", []
    for k in KEHREN: s, pts = kehren(c=c, **k); strassen += s; alle += pts
    dichte = wellen(77, ((6, .5), (15, .45))); quer = wellen(78, ((13, .5), (31, .3)))
    # Lichte Wiesenstreifen quer zum Hang
    for _ in range(46):
        mx = r.uniform(0, W); my = y(mx) + r.uniform(30, 330); l = r.uniform(50, 170)
        if my - 22 > max(y(mx - l), y(mx + l)): p += f'<path fill="{c["almlicht"]}" opacity=".4" d="M{mx-l:.0f} {my+9:.0f}Q{mx:.0f} {my-13:.0f} {mx+l:.0f} {my+5:.0f}Q{mx:.0f} {my+5:.0f} {mx-l:.0f} {my+9:.0f}Z"/>'
    p += strassen
    baeume = []
    for _ in range(3600):
        x = r.uniform(0, W); oben = y(x); yy = r.uniform(oben + 6, 880); h = 10 + max(0, yy - 380) / 500 * 46
        if dichte(x) + quer(yy * 1.6 + x * .4) + (yy - 640) / 420 < .28 + r.uniform(-.25, .25): continue
        if any(abs(x - a_) < w * .8 + h * .3 and yy - h * 1.05 < b_ < yy + 6 for a_, b_, w in alle): continue
        baeume.append((yy, x, h))
    baeume.sort()
    for g in range(6):
        teil = baeume[g * len(baeume) // 6:(g + 1) * len(baeume) // 6]
        p += f'<path fill="{misch(c["wald"], c["alm"][1], .58 + g * .08)}" d="' + "".join(baum(x, yy, h * r.uniform(.8, 1.15)) for yy, x, h in teil) + '"/>'
    p += f'<rect y="640" width="{W}" height="360" fill="url(#n2)"/>'
    v = wellen(31, ((3, 16), (8, 9))); p += flaeche([(x, 885 + v(x)) for x in range(0, W + 1, 16)], c["vorn"])
    p += f'<path fill="{c["vorn"]}" d="' + "".join(baum(x + r.uniform(-9, 9), 892 + v(x), r.uniform(34, 78)) for x in range(0, W, 22)) + '"/>'
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}"><defs>{d}</defs>{p}</svg>'

# ---- Webseite: derselbe Pass im Hochformat ----
BREIT, HOCH = 1600, 5500
# Fünf Hänge von unten nach oben: Höhe des Kamms, Neigung des Kamms, Felsen dahinter (Mitte, Breite, Höhe)
HAENGE = [
    dict(kamm=4840, neigung=-90, fels=((420, 560, 300), (1420, 420, 330))),
    dict(kamm=3980, neigung=110, fels=((1330, 480, 330), (150, 420, 230))),
    dict(kamm=3130, neigung=-80, fels=((330, 620, 340), (1500, 380, 260))),
    dict(kamm=2290, neigung=90, fels=((1370, 460, 310), (520, 480, 230))),
    dict(kamm=1500, neigung=-70, fels=((760, 520, 330), (180, 480, 240), (1440, 460, 290))),
]
def passfahrt(dunkel):
    """Ein Hang über dem anderen, jeder verdeckt den Fuß des nächsten. Dazu die Straße als Punktliste vom Tal zur Passhöhe."""
    c = DUNKEL if dunkel else HELL; r = random.Random(21); unten = HOCH
    d = f'<linearGradient id="h" x1="0" x2="0" y1="0" y2="1"><stop offset=".22" stop-color="{c["himmel"][0]}"/><stop offset=".3" stop-color="{c["himmel"][1]}"/><stop offset=".4" stop-color="{c["himmel"][2]}"/></linearGradient>'
    # Straße zuerst: Jeder Abschnitt beginnt dort, wo der untere über den Kamm geht.
    abschnitte, ende = [], None
    for i, h in enumerate(HAENGE):
        u = wellen(60 + i, ((5, 9), (13, 5), (31, 2)))
        y = lambda x, h=h, u=u: h["kamm"] + h["neigung"] * math.cos((x - 1060) / 1600 * math.pi) + 60 * abs(x - 1060) / 1060 + u(x)
        fuss = HOCH - 110 if i == 0 else HAENGE[i - 1]["y"](ende) + 6
        n, xo, xu, ziel = 6 if i == 0 else 5, 1100 if i % 2 else 1040, 1090, 1240 if i == 0 else ende
        for _ in range(4):  # Anfang trifft das Ende des unteren Abschnitts; der Kamm hängt vom Ort ab, an dem die Straße ihn erreicht.
            band, pts = kehren((xo, y(ende_neu) + 6 if _ else y(xo)), (xu, fuss), n, 30 + i, c, (70, 150), (6, 9))
            xu += ziel - pts[0][0]; ende_neu = pts[-1][0]
        ende = pts[-1][0]; h["y"] = y; abschnitte.append((band, pts))
    p = f'<rect width="{BREIT}" height="{HOCH}" fill="url(#h)"/>'
    fern = wellen(3, ((3.1, 30), (7.3, 20), (17, 9))); p += flaeche([(x, 1480 + fern(x)) for x in range(0, BREIT + 1, 14)], c["fern"], 1900)
    for i in range(len(HAENGE) - 1, -1, -1):
        h, y = HAENGE[i], HAENGE[i]["y"]; unten = HOCH if i == 0 else HAENGE[i - 1]["kamm"] + 230
        for m, b, hoch in h["fels"]: p += massiv(r, m, b, hoch, lambda x: y(x) + 10, c)
        w = wellen(80 + i, ((9, 14), (23, 7))); kante = lambda x: y(x) + 4 + w(x) - 16
        p += f'<path fill="{c["wald2"]}" d="' + "".join(baum(x + r.uniform(-4, 4), kante(x) + 26, r.uniform(16, 38)) for x in range(0, BREIT, 10) if abs(x - abschnitte[i][1][-1][0]) > 150 + r.uniform(0, 90)) + '"/>'
        d += f'<linearGradient id="a{i}" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="{h["kamm"]}" y2="{unten}"><stop offset="0" stop-color="{c["alm"][0]}"/><stop offset="1" stop-color="{c["alm"][1]}"/></linearGradient>'
        p += flaeche([(x, y(x)) for x in range(0, BREIT + 1, 10)], f"url(#a{i})", unten)
        for _ in range(26):
            mx, l = r.uniform(0, BREIT), r.uniform(50, 170); my = y(mx) + r.uniform(40, 560)
            if my - 22 > max(y(mx - l), y(mx + l)): p += f'<path fill="{c["almlicht"]}" opacity=".4" d="M{mx-l:.0f} {my+9:.0f}Q{mx:.0f} {my-13:.0f} {mx+l:.0f} {my+5:.0f}Q{mx:.0f} {my+5:.0f} {mx-l:.0f} {my+9:.0f}Z"/>'
        band, pts = abschnitte[i]; p += band
        dichte = wellen(90 + i, ((6, .5), (15, .45))); quer = wellen(70 + i, ((13, .5), (31, .3))); baeume = []
        for _ in range(1500):
            x = r.uniform(0, BREIT); yy = r.uniform(y(x) + 8, unten); tief = (yy - y(x)) / 620
            if dichte(x) + quer(yy * 1.6 + x * .4) + tief - .42 < .34 + r.uniform(-.25, .25): continue
            hoch = 18 + min(1, tief) * 38
            if any(abs(x - a) < b * 1.1 + hoch * .3 and yy - hoch * 1.05 < e < yy + 8 for a, e, b in pts): continue
            baeume.append((yy, x, hoch))
        baeume.sort()
        for g in range(4):
            teil = baeume[g * len(baeume) // 4:(g + 1) * len(baeume) // 4]
            p += f'<path fill="{misch(c["wald"], c["alm"][1], .6 + g * .1)}" d="' + "".join(baum(x, yy, k * r.uniform(.8, 1.15)) for yy, x, k in teil) + '"/>'
        if i:  # Nebelmeer über dem Fuß des Hangs: Der nächste Hang davor steht wieder vor Himmel.
            k = unten - 230
            d += f'<linearGradient id="n{i}" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="{k-590}" y2="{k}"><stop offset="0" stop-color="{c["himmel"][0]}" stop-opacity="0"/><stop offset=".5" stop-color="{c["himmel"][0]}" stop-opacity=".94"/><stop offset=".62" stop-color="{c["himmel"][0]}"/><stop offset="1" stop-color="{c["himmel"][2]}"/></linearGradient>'
            p += f'<rect y="{k-590}" width="{BREIT}" height="820" fill="url(#n{i})"/>'
    v = wellen(31, ((3, 16), (8, 9))); p += flaeche([(x, HOCH - 70 + v(x)) for x in range(0, BREIT + 1, 16)], c["vorn"], HOCH)
    p += f'<path fill="{c["vorn"]}" d="' + "".join(baum(x + r.uniform(-9, 9), HOCH - 62 + v(x), r.uniform(34, 78)) for x in range(0, BREIT, 22)) + '"/>'
    strasse, tafeln = [], []
    for h, (_, pts) in zip(HAENGE, abschnitte):
        if h is not HAENGE[0]:  # Tafel an der äußersten rechten Kehre im oberen, nebelfreien Teil
            oben = range(len(pts) * 11 // 20, len(pts)); tafeln.append(len(strasse) + max(oben, key=lambda k: pts[k][0]) // 2)
        strasse += [[round(x), round(e)] for x, e, _ in pts[::2]] + ([[round(pts[-1][0]), round(pts[-1][1])]] if len(pts) % 2 != 1 else [])
    bild = f'<svg xmlns="http://www.w3.org/2000/svg" width="{BREIT}" height="{HOCH}" viewBox="0 0 {BREIT} {HOCH}"><defs>{d}</defs>{p}</svg>'
    gipfel = [[round(x), round(e)] for x, e, _ in kehren(c=c, **KEHREN[2])[1][::3]]
    # Wo der Nebel die Straße verdeckt: Kuppe des unteren Hangs, darüber dicht, dann wieder klar. Werte wie im Verlauf n{i}.
    nebel = [[round(abschnitte[i][1][-1][1]), h["kamm"] - 300, h["kamm"] - 590] for i, h in enumerate(HAENGE[:-1])]
    return bild, dict(nebel=nebel, breite=BREIT, hoehe=HOCH, himmel=1090, strasse=strasse, kehren=tafeln, gipfel=gipfel)

if __name__ == "__main__":
    ui = pathlib.Path(__file__).parent; web = ui.parents[1] / "webseite"
    for name, dunkel in (("dunkel", True), ("hell", False)):
        if "--webseite" in sys.argv:
            bild, angaben = passfahrt(dunkel); (web / f"static/passfahrt-{name}.svg").write_text(bild); (web / f"static/passhoehe-{name}.svg").write_text(panorama(dunkel))
            (web / "src/lib/pass.json").write_text(json.dumps(angaben, separators=(",", ":")) + "\n")
        else: (ui / f"public/pass-{name}.svg").write_text(panorama(dunkel))
