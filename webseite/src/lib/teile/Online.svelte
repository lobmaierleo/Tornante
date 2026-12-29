<script lang="ts">
  // Ohne JavaScript schickt der Browser das Formular selbst ab und landet auf einer eigenen Antwortseite.
  import { page } from '$app/state';
  import { TEXTE, pfad, type Sprache } from '../texte.ts';
  let { ort }: { ort: string } = $props();
  const s: Sprache = $derived(page.data.s), t = $derived(TEXTE[s].anmeldung);
  let laeuft = $state(false), antwort = $state<{ gut: boolean; text: string } | null>(null);
  async function sende(e: SubmitEvent) {
    e.preventDefault();
    if (laeuft) return;
    const formular = e.currentTarget as HTMLFormElement;
    laeuft = true; antwort = null;
    try {
      const r = await fetch(formular.action, { method: 'POST', headers: { accept: 'application/json' }, body: new FormData(formular) });
      const { text } = (await r.json().catch(() => ({}))) as { text?: string };
      antwort = text ? { gut: r.ok, text } : { gut: false, text: t.antwort.ausfall };
      if (antwort.gut) formular.reset();
    } catch { antwort = { gut: false, text: t.antwort.offline }; }
    laeuft = false;
  }
</script>

<form class="flaeche" method="POST" action="/anmelden" onsubmit={sende} id="anmeldung-{ort}">
  <label for="email-{ort}">{t.frage}</label>
  <div class="zeile">
    <input id="email-{ort}" name="email" type="email" autocomplete="email" placeholder={t.platz} required maxlength="254" aria-describedby="wofuer-{ort} antwort-{ort}" />
    <button class="knopf haupt" aria-disabled={laeuft}>{laeuft ? t.moment : t.eintragen}</button>
  </div>
  <input type="hidden" name="sprache" value={s} />
  <label class="falle" aria-hidden="true">{t.falle} <input name="falle" tabindex="-1" autocomplete="off" /></label>
  <p id="antwort-{ort}" role="status" class={['antwort', { fehler: antwort && !antwort.gut }]}>{antwort?.text ?? ''}</p>
  <p id="wofuer-{ort}" class="klein">{t.wofuer} <a href={pfad(s, '/datenschutz')}>{t.mehr}</a></p>
</form>

<style>
  form { position: relative; max-width: 600px; padding: 18px 20px 16px; }
  label { display: block; font-size: clamp(18px, 1.4vw, 20px); font-weight: 650; margin-bottom: 10px; }
  .zeile { display: flex; gap: 10px; }
  input { flex: 1; min-width: 0; min-height: 54px; padding: 0 16px; border: 2px solid var(--tinte2); border-radius: 10px; background: var(--gegen); color: var(--tinte); font: inherit; }
  input::placeholder { color: var(--tinte2); opacity: .8; }
  .knopf { min-height: 54px; padding: 0 24px; }
  .falle { position: absolute; left: -9999px; }
  button[aria-disabled='true'] { opacity: .6; cursor: default; }
  .antwort:not(:empty) { margin-top: 10px; font-weight: 600; }
  .fehler { color: var(--rot); }
  .klein { margin-top: 10px; font-size: 16px; line-height: 1.35; }
  @media (max-width: 480px) { .zeile { flex-direction: column; } input { flex: none; } }
</style>
