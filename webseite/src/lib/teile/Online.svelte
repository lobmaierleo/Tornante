<script lang="ts">
  // Ohne JavaScript schickt der Browser das Formular selbst ab und landet auf einer eigenen Antwortseite.
  import { resolve } from '$app/paths';
  let laeuft = $state(false), antwort = $state<{ gut: boolean; text: string } | null>(null);
  async function sende(e: SubmitEvent) {
    e.preventDefault();
    if (laeuft) return;
    const formular = e.currentTarget as HTMLFormElement;
    laeuft = true; antwort = null;
    try {
      const r = await fetch(formular.action, { method: 'POST', headers: { accept: 'application/json' }, body: new FormData(formular) });
      const { text } = (await r.json().catch(() => ({}))) as { text?: string };
      antwort = text ? { gut: r.ok, text } : { gut: false, text: 'Das hat gerade nicht geklappt. Versuch es bitte in ein paar Minuten noch einmal.' };
      if (antwort.gut) formular.reset();
    } catch { antwort = { gut: false, text: 'Keine Verbindung. Versuch es bitte noch einmal.' }; }
    laeuft = false;
  }
</script>

<form method="POST" action={resolve('/anmelden')} onsubmit={sende}>
  <label for="email">E-Mail-Adresse</label>
  <div class="zeile">
    <input id="email" name="email" type="email" autocomplete="email" required maxlength="254" aria-describedby="wofuer antwort" />
    <button class="knopf haupt" aria-disabled={laeuft}>{laeuft ? 'Einen Moment' : 'Eintragen'}</button>
  </div>
  <label class="falle" aria-hidden="true">Dieses Feld leer lassen <input name="falle" tabindex="-1" autocomplete="off" /></label>
  <p id="antwort" role="status" class={{ fehler: antwort && !antwort.gut }}>{antwort?.text ?? ''}</p>
  <p id="wofuer" class="klein">Wir schreiben dir nur zur Online-Version. Abmelden kannst du dich jederzeit. Mehr unter <a href={resolve('/datenschutz')}>Datenschutz</a>.</p>
</form>

<style>
  form { margin-top: 26px; max-width: 640px; }
  label { display: block; font-size: 18px; font-weight: 600; margin-bottom: 8px; }
  .zeile { display: flex; gap: 12px; }
  input { flex: 1; min-width: 0; min-height: 62px; padding: 0 18px; border: 2px solid var(--tinte2); border-radius: 10px; background: var(--platte); color: var(--tinte); font: inherit; }
  .falle { position: absolute; left: -9999px; }
  button[aria-disabled='true'] { opacity: .6; cursor: default; }
  #antwort { min-height: 1.42em; margin-top: 10px; font-weight: 600; }
  .fehler { color: var(--rot); }
  .klein { color: var(--tinte); max-width: 27em; }
  @media (max-width: 760px) { .zeile { flex-direction: column; } input { flex: none; } }
</style>
