// Fragt App Store Connect nach dem Team zur App und prüft, ob dort alles angelegt ist: node testflight.mjs
// Braucht APPLE_API_ISSUER, APPLE_API_KEY (Kennung) und APPLE_API_KEY_PATH (Datei .p8). Schreibt nur die Kennung des Teams auf die Ausgabe.
import { createPrivateKey, sign } from 'node:crypto';
import { readFileSync } from 'node:fs';
const { APPLE_API_ISSUER: iss, APPLE_API_KEY: kid, APPLE_API_KEY_PATH: pfad } = process.env, APP = 'io.github.lobmaierleo.tornante';
const b = (x) => Buffer.from(typeof x === 'string' ? x : JSON.stringify(x)).toString('base64url'), jetzt = Math.floor(Date.now() / 1000);
const kopf = `${b({ alg: 'ES256', kid, typ: 'JWT' })}.${b({ iss, iat: jetzt, exp: jetzt + 600, aud: 'appstoreconnect-v1' })}`;
const ende = (t) => { console.error(`::error::${t}`); process.exit(1); };
let schluessel;
try { schluessel = createPrivateKey(readFileSync(pfad)); } catch { ende('APPLE_API_P8 ist kein vollständiger Schlüssel. Der ganze Inhalt der .p8 gehört hinein, samt der Zeilen BEGIN und END.'); }
const marke = `${kopf}.${sign('sha256', Buffer.from(kopf), { key: schluessel, dsaEncoding: 'ieee-p1363' }).toString('base64url')}`;
async function frage(was) {
  const r = await fetch(`https://api.appstoreconnect.apple.com/v1/${was}`, { headers: { authorization: `Bearer ${marke}` } }), j = await r.json().catch(() => ({}));
  if (!r.ok) ende(`App Store Connect antwortet mit ${r.status}: ${(j.errors ?? []).map((e) => e.detail ?? e.title).join(' ')} Stimmen APPLE_API_ISSUER und APPLE_API_KEY, und hat der Schlüssel die Rolle Admin?`);
  return j.data;
}
const kennung = (await frage(`bundleIds?filter[identifier]=${APP}&limit=200`)).find((x) => x.attributes.identifier === APP);
if (!kennung) ende(`Die Kennung ${APP} fehlt unter developer.apple.com → Identifiers.`);
if (!(await frage(`apps?filter[bundleId]=${APP}`)).some((x) => x.attributes.bundleId === APP)) ende('Die App ist in App Store Connect noch nicht angelegt.');
console.log(kennung.attributes.seedId);
