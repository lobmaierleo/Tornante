// Baut die App für Fernseher von LG und Samsung nach target/tv/{lg,samsung}: node tv/baue.mjs. Vorher in ui/: npm run kern.
// Installieren lässt sie sich nur mit den Werkzeugen der Hersteller, siehe CONTRIBUTING.md.
import { execFileSync } from 'node:child_process';
import { copyFileSync, cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
const app = fileURLToPath(new URL('..', import.meta.url)), ziel = `${app}target/tv`, version = JSON.parse(readFileSync(`${app}ui/package.json`)).version;
const appinfo = readFileSync(`${app}tv/appinfo.json`, 'utf8'), config = readFileSync(`${app}tv/config.xml`, 'utf8');
if (JSON.parse(appinfo).version !== version || !config.includes(`" version="${version}"`)) throw new Error(`tv/appinfo.json und tv/config.xml müssen die Version ${version} tragen`);
rmSync(ziel, { recursive: true, force: true });
execFileSync(process.execPath, ['node_modules/vite/bin/vite.js', 'build', '-c', 'vite.tv.ts', '--logLevel', 'warn'], { cwd: `${app}ui`, stdio: 'inherit' });
const web = `${ziel}/web`;
let html = readFileSync(`${web}/index.html`, 'utf8').replace(/\s*<link rel="(manifest|icon)"[^>]*>/g, '').replace(/ crossorigin/g, '').replace('<script type="module"', '<script defer');
if (/type="module"/.test(html)) throw new Error('Module laufen am Fernseher nicht');
html = html.replace('<script defer', '<script src="./kern.js"></script>\n    <script defer');
writeFileSync(`${web}/index.html`, html);
writeFileSync(`${web}/kern.js`, `window.tornanteKern='${readFileSync(`${web}/kern.wasm`).toString('base64')}';\n`);
for (const x of ['kern.wasm', 'manifest.webmanifest', 'icon-192.png', 'icon-512.png', 'icon-maskierbar.png', 'icon.svg']) rmSync(`${web}/${x}`, { force: true });
copyFileSync(`${app}../LICENSE`, `${web}/LICENSE`);
for (const art of ['lg', 'samsung']) { mkdirSync(`${ziel}/${art}`); cpSync(web, `${ziel}/${art}`, { recursive: true }); }
for (const x of ['icon.png', 'largeIcon.png']) copyFileSync(`${app}tv/${x}`, `${ziel}/lg/${x}`);
writeFileSync(`${ziel}/lg/appinfo.json`, appinfo);
copyFileSync(`${app}ui/public/icon-512.png`, `${ziel}/samsung/icon.png`);
writeFileSync(`${ziel}/samsung/config.xml`, config);
// Samsungs eigene Schnittstelle, liegt auf dem Fernseher selbst
writeFileSync(`${ziel}/samsung/index.html`, html.replace('<script src="./kern.js">', '<script src="$WEBAPIS/webapis/webapis.js"></script>\n    <script src="./kern.js">'));
rmSync(web, { recursive: true });
console.log(`✓ ${ziel}/lg und /samsung, Version ${version}`);
