# Webseite

Zeigt, was Tornante kann, bietet den Download an und sammelt, sobald Brevo eingerichtet ist, Adressen für die Online-Version. SvelteKit, ausgeliefert über Vercel, ohne Cookies und Zählung.

| Zweck | Befehl |
|---|---|
| Entwickeln, `localhost:5191` | `npm run dev` |
| Typen prüfen | `npm run check` |
| Rechentests | `npm test` |
| Bauen und in Chrome und WebKit prüfen | `npm run pruefung` |
| Links nach draußen prüfen | `npm run links` |
| Abschnitte fotografieren, `npm run preview` muss laufen | `node pruefung/aufnahmen.mjs dunkel 390 844 en` |

- **Neue App-Version:** `VERSION` in `src/lib/angaben.ts` ändern, sobald die Dateien auf GitHub liegen, und `npm run links` ausführen.
- **Texte:** Deutsch (`/`) und Englisch (`/en`) stehen nebeneinander in `src/lib/texte.ts`, Impressum und Datenschutz auf ihren Seiten.
- **Bild des Passes:** entsteht mit `python3 app/ui/pass.py --webseite`, nicht von Hand ändern.
- **Umgebungsvariablen:** stehen mit Erklärung in `src/env.ts`. Ohne Angaben fürs Impressum bricht der Bau für die Veröffentlichung ab. Das E-Mail-Feld erscheint nur mit `PUBLIC_ANMELDUNG=an`.
