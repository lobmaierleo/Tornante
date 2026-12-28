type Angaben = { name?: string; anschrift?: string; email?: string };
export function pruefe({ name, anschrift, email }: Angaben, umgebung?: string) {
  if (umgebung === 'production' && !(name && anschrift && email)) throw new Error('Für das Impressum fehlen IMPRESSUM_NAME, IMPRESSUM_ANSCHRIFT oder IMPRESSUM_EMAIL.');
  return { name: name ?? '[Name fehlt noch]', anschrift: (anschrift ?? '[Anschrift fehlt noch]').split('|').map((z) => z.trim()), email: email ?? '[E-Mail fehlt noch]' };
}
