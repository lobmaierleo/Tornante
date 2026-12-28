# Webseite

Zeigt, was Tornante kann, bietet den Download an und sammelt später Adressen für die Online-Version. SvelteKit, ausgeliefert über Vercel, ohne Cookies und Zählung.

| Zweck | Befehl |
|---|---|
| Entwickeln, `localhost:5191` | `npm run dev` |
| Typen prüfen | `npm run check` |
| Rechentests | `npm test` |
| Bauen und in Chrome und WebKit prüfen | `npm run pruefung` |
| Links nach draußen prüfen | `npm run links` |
| Abschnitte fotografieren, `npm run preview` muss laufen | `node pruefung/aufnahmen.mjs dunkel 390 844` |

- **Neue App-Version:** `VERSION` in `src/lib/angaben.ts` ändern. Der Zusatz „Kommt mit der nächsten Version“ bei Spotify verschwindet dann von selbst.
- **Bild des Passes:** entsteht mit `python3 app/ui/pass.py --webseite`, nicht von Hand ändern.
- **Umgebungsvariablen:** stehen mit Erklärung in `src/env.ts`. Ohne Angaben fürs Impressum bricht der Bau für die Veröffentlichung ab. Das E-Mail-Feld erscheint nur mit `PUBLIC_ANMELDUNG=an`.
