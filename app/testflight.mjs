// Fragt App Store Connect nach dem Team zur App und prüft, ob dort alles angelegt ist: node testflight.mjs
// Mit „stand“ zeigt es, ob Apple den neuesten Bau verarbeitet hat und ob eine Testgruppe ihn bekommt. Die Protokolle sind öffentlich, darum keine Namen.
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
const app = (await frage(`apps?filter[bundleId]=${APP}`)).find((x) => x.attributes.bundleId === APP);
if (!app) ende('Die App ist in App Store Connect noch nicht angelegt.');
if (process.argv[2] === 'stand') {
  const bau = (await frage(`builds?filter[app]=${app.id}&sort=-uploadedDate&limit=1`))[0];
  if (!bau) console.log('Bau: noch keiner sichtbar');
  else {
    const { version, processingState, uploadedDate } = bau.attributes, beta = await frage(`builds/${bau.id}/buildBetaDetail`);
    console.log(`Bau ${version} vom ${uploadedDate}: ${processingState}, intern ${beta?.attributes.internalBuildState}`);
  }
  for (const g of await frage(`betaGroups?filter[app]=${app.id}`)) {
    const tester = await frage(`betaGroups/${g.id}/relationships/betaTesters`), bauten = await frage(`betaGroups/${g.id}/relationships/builds`);
    console.log(`Gruppe: intern ${g.attributes.isInternalGroup}, alle Bauten ${g.attributes.hasAccessToAllBuilds}, Tester ${tester.length}, hat den Bau ${bauten.some((x) => x.id === bau?.id)}`);
  }
} else console.log(kennung.attributes.seedId);
