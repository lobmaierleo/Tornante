// Läuft im Fenster der Mac-App (Merkmal „selbsttest“). Teil 1 endet mitten in der Fahrt, danach tötet
// mac.sh den Prozess; Teil 2 setzt fort. Bedient wird nur über Knöpfe und Tasten der Oberfläche.
(async () => {
  const ruf = window.__TAURI__.core.invoke, melde = (text) => ruf('selbsttest_melde', { text });
  const schlafe = (ms) => new Promise((r) => setTimeout(r, ms));
  const text = () => (document.body?.innerText ?? '').replace(/\s+/g, ' ');
  const bis = async (muster, was, ms = 30000) => {
    const ende = Date.now() + ms;
    while (Date.now() < ende) { if (muster.test(text())) return text(); await schlafe(50); }
    throw new Error(`${was}: ${muster} nicht gesehen. Zuletzt: ${text().slice(0, 400)}`);
  };
  const klick = async (name) => {
    const w = [...document.querySelectorAll('dialog[open]')].pop() ?? document;
    const b = [...w.querySelectorAll('button')].find((b) => (b.getAttribute('aria-label') ?? b.innerText).trim().startsWith(name));
    if (!b) throw new Error(`Knopf „${name}“ fehlt`);
    b.click();
    await schlafe(80);
  };
  const taste = async (key) => { document.activeElement?.blur(); document.body.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true })); await schlafe(120); };
  const zeit = () => text().match(/([\d:]+) Fahrzeit/)?.[1];
  const fehler = [];
  addEventListener('error', (e) => fehler.push(e.message));
  addEventListener('unhandledrejection', (e) => fehler.push(String(e.reason)));
  try {
    await bis(/Losfahren/, 'Start');
    // iPhone und iPad gibt es nur quer. Der Simulator dreht beim Start erst, darum bis zu 10 s.
    if (/iPhone|iPad/.test(navigator.userAgent) || (/Mac/.test(navigator.userAgent) && navigator.maxTouchPoints > 1)) {
      for (let i = 0; i < 50 && innerWidth <= innerHeight; i++) await schlafe(200);
      if (innerWidth <= innerHeight) throw new Error(`Hochformat: ${innerWidth} × ${innerHeight}`);
      // Volle Höhe, und auf dem iPhone mit Kamera im Bild bleibt links und rechts Platz statt oben.
      const rand = () => ['oben', 'rechts', 'unten', 'links'].map((r) => parseFloat(document.documentElement.style.getPropertyValue(`--r-${r}`)));
      const passt = () => innerHeight === Math.min(screen.width, screen.height) && (!/iPhone/.test(navigator.userAgent) || (rand()[0] < 30 && rand()[1] >= 40 && rand()[3] >= 40));
      for (let i = 0; i < 50 && !passt(); i++) await schlafe(200);
      const masse = `${innerWidth} × ${innerHeight}, Bildschirm ${screen.width} × ${screen.height}, Ränder ${rand().join(' ')}`;
      if (!passt()) throw new Error(`Bild füllt den Bildschirm nicht: ${masse}`);
      await melde(`✓ Querformat ${masse}`);
    }
    if (/„.*“ wurde nach 1:\d\d unterbrochen/.test(text()) && (await ruf('aufruf', { eingabe: '{"art":"bibliothek","suche":"alt importiert"}' }).then((r) => JSON.parse(r).antwort.length))) {
      // Speicher aus Version 1 (mac.sh legt ihn an). Suche und Verbindung zu echten Geräten bleiben aus.
      await klick('Speichern');
      await bis(/gespeichert.*Ø Leistung/, 'Alte offene Fahrt gesichert');
      await klick('Fertig');
      await taste('2');
      await bis(/Alt importiert/, 'Altes Workout');
      await taste('3');
      await schlafe(400);
      document.querySelector('main .reihe').click();
      await bis(/Ø Leistung.*FIT exportieren/, 'Alte Einheit');
      const p = JSON.parse(await ruf('aufruf', { eingabe: '{"art":"takt"}' })).ansicht.profil;
      if (p.ftp !== 251 || p.gewicht_kg !== 71.5 || p.radumfang_mm !== 2096) throw new Error(`Altes Profil: ${JSON.stringify(p)}`);
      if (fehler.length) throw new Error(fehler.join('; '));
      await melde('✓ Daten aus Version 1: Profil, Workout, Einheit und offene Fahrt lesbar');
      await melde('ALT BESTANDEN');
      return melde('ENDE');
    }
    if (!/wurde nach/.test(text())) {
      // Demo vor dem Gerätedialog einschalten, damit die Prüfung kein echtes Bluetooth anfasst
      await ruf('aufruf', { eingabe: '{"art":"demo","an":true}' });
      await bis(/Trainer verbunden.*Puls \d+ bpm/, 'Demo-Geräte');
      await ruf('aufruf', { eingabe: '{"art":"click_erklaert"}' });
      for (const id of ['demo:click-links', 'demo:click-rechts']) await ruf('aufruf', { eingabe: JSON.stringify({ art: 'geraet_verbinden', id }) });
      await bis(/Wählen A Drücken/, 'Tastenhilfe zum Click');
      await schlafe(300);
      if (!document.querySelector('.flaeche:popover-open .marke') || !document.activeElement.innerText.includes('Losfahren')) throw new Error('Marke zum Click fehlt');
      await melde('✓ Zwift Click wählt Knöpfe auf dem Bildschirm');
      for (const id of ['demo:click-links', 'demo:click-rechts']) await ruf('aufruf', { eingabe: JSON.stringify({ art: 'geraet_trennen', id }) });
      for (let i = 0; i < 50 && document.querySelector('.hilfe'); i++) await schlafe(100);
      document.activeElement?.blur();
      await ruf('aufruf', { eingabe: '{"art":"musik_verbinden","an":true}' });
      await taste('Enter');
      await bis(/Einfahren.*noch im Abschnitt/, 'Losfahren');
      await bis(/Die Passhöhe/, 'Player');
      await klick('Nächster Titel');
      await bis(/Rückenwind/, 'Nächster Titel');
      const symbol = new Image();
      symbol.src = navigator.userAgent.includes('Windows') ? 'http://huelle.localhost/1' : 'huelle://localhost/1';
      await symbol.decode().catch(() => { throw new Error('Das Fenster lädt kein Bild aus der App'); });
      await melde('✓ Player mit nachgebauter Musik, Bild aus der App');
      await taste('ArrowRight');
      await bis(/Intervall 1 von 3.*im Ziel/, 'Überspringen');
      await melde('✓ Workout läuft, Überspringen, Leistung im Ziel');
      await taste(' ');
      await bis(/Pausiert/, 'Pause');
      await schlafe(300);
      const z = zeit();
      await schlafe(1000);
      if (zeit() !== z) throw new Error('Zeit läuft in der Pause');
      await taste(' ');
      await bis(/noch.*Pause/, 'Weiter');
      await melde('✓ Pause hält die Zeit an');
      const ausfall = async (n) => { await taste('g'); await klick(n); await klick('Schließen'); };
      await ausfall('Pulsgurt ausfallen');
      // Der Knopf gibt 15 s vor, bei Tempo 5 also 3 s. So lange stockt ein Simulator auf GitHub auch mal, darum hier länger.
      await ruf('aufruf', { eingabe: '{"art":"demo_ausfall","geraet":"demo:puls","sekunden":60}' });
      await bis(/Demo-Pulsgurt getrennt, wird neu verbunden.*–\s*bpm/, 'Pulsausfall');
      await bis(/\d\s*bpm/, 'Puls wieder da');
      await melde('✓ Pulsgurt fällt aus, Fahrt läuft weiter, Wert kommt zurück');
      await ausfall('Trainer ausfallen');
      await bis(/Pausiert: Trainer getrennt/, 'Trainerabbruch');
      await schlafe(1500);
      await taste(' ');
      await bis(/noch.*Pause/, 'Weiter nach Abbruch');
      await melde('✓ Trainerabbruch pausiert, danach geht es weiter');
      await schlafe(1000);
      await melde(`TEIL1 ${zeit()}`);
    } else {
      const n = text().match(/nach ([\d:]+) unterbrochen/)[1];
      await klick('Fortsetzen');
      await bis(/Bereit zum Weiterfahren/, 'Fortgesetzt');
      await taste(' ');
      await bis(/im Ziel.*noch im Abschnitt/, 'Weiterfahrt', 40000);
      await melde(`✓ Nach dem Absturz fortgesetzt, gesichert bis ${n}`);
      await taste('Escape');
      await klick('Beenden');
      await bis(/gespeichert.*Ø Leistung/, 'Zusammenfassung');
      await klick('FIT exportieren');
      await bis(/FIT-Datei gespeichert/, 'FIT');
      await melde('✓ Zusammenfassung und FIT-Export');
      await klick('Fertig');
      await taste('2');
      await bis(/Sweet Spot/, 'Workouts');
      await taste('3');
      await bis(/Diese Woche.*Demo/, 'Verlauf');
      await melde('✓ Workouts und Verlauf');
      await taste('2');
      await klick('Neues Workout');
      await bis(/Zieh einen Block/, 'Editor');
      await klick('Anstieg');
      await schlafe(200);
      const n1 = document.querySelector('.block[aria-pressed="true"]');
      for (let i = 0; i < 3; i++) { document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', altKey: true, bubbles: true, cancelable: true })); await schlafe(100); }
      if (!n1 || !/4 %/.test(document.querySelector('.block').getAttribute('aria-label'))) throw new Error('Anstieg steht nicht vorn');
      // Ziehen mit Zeigerereignissen, wie sie die Maus in WebKit auslöst
      const zieh = async (el, dx, dy) => {
        const r = el.getBoundingClientRect(), x = r.left + r.width / 2, y = r.top + r.height / 2;
        const p = (ziel, art, x, y) => ziel.dispatchEvent(new PointerEvent(art, { clientX: x, clientY: y, button: 0, bubbles: true, cancelable: true }));
        p(el, 'pointerdown', x, y); p(window, 'pointermove', x + dx / 2, y + dy / 2); p(window, 'pointermove', x + dx, y + dy); p(window, 'pointerup', x + dx, y + dy);
        await schlafe(200);
      };
      const plan = () => [...document.querySelectorAll('.block')].map((b) => b.getAttribute('aria-label')).join(' | ');
      const watt = () => Number(plan().match(/, (\d+) W/)[1]), w0 = watt();
      await zieh(document.querySelectorAll('.block')[2], 0, -28);
      if (watt() <= w0) throw new Error(`Leistung ziehen: ${plan()}`);
      const d0 = plan().split(',')[0];
      await zieh(document.querySelector('.block .kante'), 40, 0);
      if (plan().split(',')[0] === d0) throw new Error(`Dauer ziehen: ${plan()}`);
      await klick('Speichern');
      await bis(/„Neues Workout“ gespeichert/, 'Eigenes Workout');
      await bis(/Als ZWO exportieren/, 'Bibliothek nach dem Speichern'); // die Liste lädt erst nach der Meldung
      await klick('Als ZWO exportieren');
      await bis(/ZWO-Datei gespeichert/, 'ZWO-Export');
      await melde('✓ Workout-Editor und ZWO-Export');
      for (const art of ['tacx', 'wahoo']) {
        await ruf('aufruf', { eingabe: `{"art":"demo","an":true,"trainer":"${art}"}` });
        await taste('2');
        await schlafe(300);
        [...document.querySelectorAll('.liste .reihe')].find((b) => b.innerText.startsWith('Neues Workout')).click();
        await klick('Losfahren');
        await bis(/Anstieg danach.*Gang 11.*Körperkern/, `${art}: Steigung`);
        await taste('h');
        await bis(/Gang 12/, 'Schalten');
        await taste('ArrowRight');
        await bis(/Einfahren.*im Ziel.*noch im Abschnitt/, `${art}: Zielleistung`);
        await taste('Escape');
        await klick('Beenden');
        await bis(/gespeichert.*Ø Leistung/, 'Zusammenfassung');
        if (art === 'wahoo') { await klick('FIT exportieren'); await bis(/FIT-Datei gespeichert/, 'FIT'); }
        await klick('Fertig');
        await melde(`✓ Trainer ohne FTMS (${art}): Steigung, Schalten, Zielleistung`);
      }
      if (fehler.length) throw new Error(fehler.join('; '));
      // Beenden mitten in einer freien Fahrt: Den Rest prüft mac.sh an der letzten Zeile des Kerns.
      await taste('1');
      await klick('Frei fahren');
      await bis(/Betriebsart/, 'Freie Fahrt');
      await schlafe(1500);
      await melde(`offen: ${JSON.parse(await ruf('aufruf', { eingabe: '{"art":"takt"}' })).ansicht.steuerung_offen}`);
      await melde('BESTANDEN');
      await melde('ENDE');
    }
  } catch (e) {
    await melde(`✗ ${e.message}`);
    await melde('ENDE');
  }
})();
