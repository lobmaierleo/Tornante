type Angaben = { name?: string; anschrift?: string; telefon?: string; email?: string };
/** Name, Anschrift und ein direkter Weg (Telefon oder E-Mail) müssen da sein, sonst wird nichts veröffentlicht. */
export function pruefe({ name, anschrift, telefon, email }: Angaben, umgebung?: string) {
  if (umgebung === 'production' && !(name && anschrift && (telefon || email))) throw new Error('Für das Impressum fehlen IMPRESSUM_NAME, IMPRESSUM_ANSCHRIFT oder beides von IMPRESSUM_TELEFON und IMPRESSUM_EMAIL.');
  return { name: name ?? '[Name fehlt noch]', anschrift: (anschrift ?? '[Anschrift fehlt noch]').split('|').map((z) => z.trim()), telefon, email };
}
