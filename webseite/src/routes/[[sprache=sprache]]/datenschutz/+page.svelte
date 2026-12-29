<script lang="ts">
  import { PUBLIC_ANMELDUNG } from '$app/env/public';
  import Textseite from '#lib/teile/Textseite.svelte';
  import { TEXTE } from '#lib/texte.ts';
  let { data } = $props();
  const w = $derived(data.wer), kontakt = $derived([w.name, ...w.anschrift, w.telefon, w.email].filter(Boolean).join(', '));
</script>

<Textseite titel={TEXTE[data.s].ende.datenschutz}>
  {#if data.s === 'en'}
    <h2>Who is responsible</h2>
    <p>{kontakt}</p>
    <h2>When you visit this site</h2>
    <p>This site sets no cookies and does not count visits. Fonts and images come from the same address as the site. It is hosted by Vercel Inc., 440 N Barranca Avenue #4133, Covina, CA 91723, USA. To deliver the site and protect it from attacks, Vercel processes technical data such as your IP address, the time, the page requested and your browser type, and keeps it only as long as needed for that. The legal basis is our legitimate interest in a site that works and is secure (Art. 6(1)(f) GDPR). Vercel is certified under the EU-US Data Privacy Framework, on which the transfer to the USA is based (Art. 45 GDPR).</p>
    {#if PUBLIC_ANMELDUNG}
      <h2>When you sign up for the online version</h2>
      <p>We use your email address only to write to you about the online version. You first get an email in which you confirm the sign-up; without that you will receive nothing else. The legal basis is your consent (Art. 6(1)(a) GDPR). You can withdraw it at any time, with the link in every email or by contacting us. We then delete your address, at the latest once it is no longer needed for the online version.</p>
      <p>Emails are sent for us by Brevo (Sendinblue SAS, 17 rue Salneuve, 75017 Paris, France). Brevo stores your address and the time and proof of your confirmation. Giving your address is voluntary.</p>
    {/if}
    <h2>In the app</h2>
    <p>The app has no account and no server of its own. Your rides stay on your device. The browser version and the downloads are hosted by GitHub, whose own privacy statement applies there. If you connect music in the Mac app while Spotify is playing, cover art is loaded from Spotify.</p>
    <h2>Your rights</h2>
    <p>You can ask for access to your data, have it corrected, deleted or transferred, restrict its processing and object to it. Use the contact details above. You can also complain to the Austrian data protection authority: Österreichische Datenschutzbehörde, Barichgasse 40–42, 1030 Vienna, <a href="https://dsb.gv.at">dsb.gv.at</a>. There is no automated decision-making.</p>
  {:else}
    <h2>Verantwortlich</h2>
    <p>{kontakt}</p>
    <h2>Beim Besuch dieser Seite</h2>
    <p>Diese Seite setzt keine Cookies und zählt keine Besuche. Schriften und Bilder kommen von derselben Adresse wie die Seite. Sie liegt bei Vercel Inc., 440 N Barranca Avenue #4133, Covina, CA 91723, USA. Damit Vercel sie ausliefern und vor Angriffen schützen kann, verarbeitet es technisch nötige Daten wie IP-Adresse, Uhrzeit, aufgerufene Seite und Browserkennung, und zwar nur so lange, wie es dafür nötig ist. Grundlage ist unser berechtigtes Interesse an einer erreichbaren und sicheren Seite (Art. 6 Abs. 1 lit. f DSGVO). Vercel ist nach dem EU-US Data Privacy Framework zertifiziert, darauf stützt sich die Übermittlung in die USA (Art. 45 DSGVO).</p>
    {#if PUBLIC_ANMELDUNG}
      <h2>Wenn du dich für die Online-Version einträgst</h2>
      <p>Wir verwenden deine E-Mail-Adresse nur, um dir zur Online-Version zu schreiben. Du bekommst zuerst eine Mail, in der du die Eintragung bestätigst; ohne das bekommst du nichts weiter. Grundlage ist deine Einwilligung (Art. 6 Abs. 1 lit. a DSGVO). Du kannst sie jederzeit widerrufen, über den Abmeldelink in jeder Mail oder mit einer Nachricht an uns. Danach löschen wir deine Adresse, spätestens aber, wenn sie für die Online-Version nicht mehr gebraucht wird.</p>
      <p>Den Versand übernimmt Brevo (Sendinblue SAS, 17 rue Salneuve, 75017 Paris, Frankreich) in unserem Auftrag. Brevo speichert dafür deine Adresse sowie Zeitpunkt und Nachweis der Bestätigung. Die Angabe deiner Adresse ist freiwillig.</p>
    {/if}
    <h2>In der App</h2>
    <p>Die App hat kein Konto und keinen eigenen Server. Deine Fahrten bleiben auf deinem Gerät. Die Browser-Version und die Downloads liegen bei GitHub; dort gelten die Datenschutzhinweise von GitHub. Verbindest du in der Mac-App die Musik und läuft gerade Spotify, kommen die Albumbilder von Spotify.</p>
    <h2>Deine Rechte</h2>
    <p>Du kannst Auskunft über deine Daten verlangen, sie berichtigen, löschen oder übertragen lassen, ihre Verarbeitung einschränken und ihr widersprechen. Melde dich dafür über die Angaben oben. Du kannst dich außerdem bei der Österreichischen Datenschutzbehörde beschweren: Barichgasse 40–42, 1030 Wien, <a href="https://dsb.gv.at">dsb.gv.at</a>. Automatisierte Entscheidungen gibt es nicht.</p>
  {/if}
</Textseite>
