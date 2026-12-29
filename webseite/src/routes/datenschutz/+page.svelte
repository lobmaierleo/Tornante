<script lang="ts">
  import Textseite from '#lib/teile/Textseite.svelte';
  let { data } = $props();
</script>

<Textseite titel="Datenschutz">
  <h2>Verantwortlich</h2>
  <p>{data.wer.name}, {data.wer.anschrift.join(', ')}, {data.wer.email}</p>
  <h2>Beim Besuch dieser Seite</h2>
  <p>Diese Seite setzt keine Cookies und zählt keine Besuche. Schriften und Bilder kommen von derselben Adresse wie die Seite. Sie liegt bei Vercel Inc. (USA). Damit Vercel sie ausliefern und vor Angriffen schützen kann, verarbeitet es dabei technisch nötige Daten wie IP-Adresse, Uhrzeit, aufgerufene Seite und Browserkennung. Grundlage ist unser berechtigtes Interesse an einer erreichbaren Seite (Art. 6 Abs. 1 lit. f DSGVO).</p>
  <h2>Wenn du dich für die Online-Version einträgst</h2>
  <p>Wir verwenden deine E-Mail-Adresse nur, um dir zur Online-Version zu schreiben. Du bekommst zuerst eine Mail, in der du die Eintragung bestätigst. Grundlage ist deine Einwilligung (Art. 6 Abs. 1 lit. a DSGVO). Du kannst sie jederzeit widerrufen, über den Abmeldelink in jeder Mail oder mit einer Nachricht an uns. Danach löschen wir deine Adresse.</p>
  <p>Den Versand übernimmt Brevo (Sendinblue SAS, Frankreich) in unserem Auftrag. Brevo speichert dafür deine Adresse sowie Zeitpunkt und Nachweis der Bestätigung.</p>
  <h2>In der App</h2>
  <p>Tornante selbst hat kein Konto und keinen Server. Deine Fahrten bleiben auf deinem Gerät. Die Browser-Version und der Download liegen bei GitHub; für den Besuch dort gelten die Hinweise von GitHub. Verbindest du in der Mac-App die Musik und läuft gerade Spotify, kommen die Albumbilder von Spotify.</p>
  <h2>Deine Rechte</h2>
  <p>Du kannst Auskunft über deine Daten verlangen, sie berichtigen, löschen oder übertragen lassen, ihre Verarbeitung einschränken und ihr widersprechen. Schreib uns dafür an die Adresse oben. Du kannst dich außerdem bei einer Datenschutzbehörde beschweren.</p>
</Textseite>
