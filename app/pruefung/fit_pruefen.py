"""Prüft eine FIT-Datei mit fitdecode, einem vom Projekt unabhängigen Leser (MIT-Lizenz).
Aufruf: python3 fit_pruefen.py datei.fit [erwartet.json]
Die zweite Datei nennt RR-Intervalle in ms, Kerntemperatur in 0,01 °C und Steigung in 0,1 % je Sekunde."""
import json, sys, fitdecode

M = {}
with fitdecode.FitReader(sys.argv[1], check_crc=fitdecode.CrcCheck.RAISE, error_handling=fitdecode.ErrorHandling.RAISE) as f:
    for r in f:
        if isinstance(r, fitdecode.FitDataMessage):
            M.setdefault(r.name, []).append({x.name: x.value for x in r.fields})
for n in ("file_id", "event", "session", "activity"):
    for m in M[n]:
        print(n, {k: v for k, v in m.items() if v is not None})
R, L, S = M["record"], M["lap"], M["session"][0]
print("records", len(R), "laps", len(L), "erster", R[0], "letzter", R[-1])
assert list(M)[0] == "file_id" and M["file_id"][0]["type"] == "activity"
zeiten = [r["timestamp"] for r in R]
assert zeiten == sorted(set(zeiten)), "Zeitstempel nicht streng steigend"
assert abs(sum(l["total_timer_time"] for l in L) - S["total_timer_time"]) < 1e-6
assert abs(sum(l["total_elapsed_time"] for l in L) - S["total_elapsed_time"]) < 1e-6
assert S["total_timer_time"] == len(R) == M["activity"][0]["total_timer_time"]
assert S["num_laps"] == len(L) and S["sport"] == "cycling" and S["sub_sport"] == "indoor_cycling"
w = [r["power"] for r in R if r["power"] is not None]
if w:
    assert abs(sum(w) / len(w) - S["avg_power"]) <= 0.5 and max(w) == S["max_power"]
assert [e["event_type"] for e in M["event"]] == ["start", "stop_all"] * (len(M["event"]) // 2)
rr = [x for m in M.get("hrv", []) for x in m["time"] if x is not None]
kern = [r["core_temperature"] for r in R if r.get("core_temperature") is not None]
print("RR-Intervalle", len(rr), "Kerntemperatur", (min(kern), max(kern)) if kern else None)
if kern:
    assert abs(sum(kern) / len(kern) - S["avg_core_temperature"]) <= 0.01 and max(kern) == S["max_core_temperature"]
if len(sys.argv) > 2:
    soll = json.load(open(sys.argv[2]))
    assert [round(x * 1000) for x in rr] == soll["rr"] and rr
    assert [None if r["core_temperature"] is None else round(r["core_temperature"] * 100) for r in R] == soll["kern"]
    assert [None if r["grade"] is None else round(r["grade"] * 10) for r in R] == soll["steigung"]
print("FIT in Ordnung")
