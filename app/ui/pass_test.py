"""Prüft die Zeichnung des Passes: python3 pass_test.py. Die Webseite nutzt die hochformatige Fassung."""
import gzip, importlib, pathlib, unittest
P = importlib.import_module("pass")
HIER = pathlib.Path(__file__).parent; SEITE = HIER.parents[1] / "webseite"

class Pass(unittest.TestCase):
    def test_bilder_der_app_bleiben_gleich(self):
        for name, dunkel in (("dunkel", True), ("hell", False)):
            self.assertEqual(P.panorama(dunkel), (HIER / f"public/pass-{name}.svg").read_text())
    def test_strasse_fuehrt_vom_tal_zur_passhoehe(self):
        _, a = P.passfahrt(False); y = [p[1] for p in a["strasse"]]
        self.assertGreater(y[0], a["hoehe"] * .9)
        self.assertLess(y[-1], a["hoehe"] * .35)
        self.assertEqual(y[-1], min(y))
        self.assertTrue(all(0 < p[0] < a["breite"] for p in a["strasse"]))
    def test_strasse_ohne_spruenge(self):
        s = P.passfahrt(False)[1]["strasse"]
        self.assertLess(max(abs(a[0] - b[0]) + abs(a[1] - b[1]) for a, b in zip(s, s[1:])), 60)
    def test_vier_kehren_bergauf(self):
        _, a = P.passfahrt(False); y = [a["strasse"][i][1] for i in a["kehren"]]
        self.assertEqual(len(y), 4); self.assertEqual(y, sorted(y, reverse=True))
        self.assertTrue(all(d > 400 for d in (y[i] - y[i + 1] for i in range(3))))
    def test_nebel_liegt_zwischen_den_haengen(self):
        _, a = P.passfahrt(False)
        self.assertEqual(len(a["nebel"]), 4)
        for kuppe, dicht, klar in a["nebel"]:
            self.assertGreater(kuppe, dicht); self.assertGreater(dicht, klar)
            self.assertIn(kuppe, [p[1] for p in a["strasse"]])
            self.assertFalse(any(klar < a["strasse"][i][1] < kuppe for i in a["kehren"]), "Tafel im Nebel")
    def test_oben_liegt_ein_fenster_reiner_himmel(self):
        self.assertGreater(P.passfahrt(False)[1]["himmel"], 1000)
    def test_dateien_sind_aktuell_und_klein(self):
        for name, dunkel in (("dunkel", True), ("hell", False)):
            d = (SEITE / f"static/passfahrt-{name}.svg").read_bytes()
            self.assertEqual(d.decode(), P.passfahrt(dunkel)[0]); self.assertLess(len(gzip.compress(d)), 150_000)
            self.assertEqual((SEITE / f"static/passhoehe-{name}.svg").read_text(), P.panorama(dunkel))
if __name__ == "__main__": unittest.main()
