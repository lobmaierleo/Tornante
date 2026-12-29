// Ruft jeden Link nach draußen auf und erwartet 200.
import { APP, BERICHT, DEMO, MAC, QUELLE, WINDOWS } from '../src/lib/angaben.ts';
const alle = await Promise.all([QUELLE, MAC, WINDOWS, APP, DEMO, BERICHT].map(async (url) => [(await fetch(url, { method: 'HEAD', signal: AbortSignal.timeout(20_000) })).status, url]));
for (const [status, url] of alle) console.log(status, url);
if (alle.some(([s]) => s !== 200)) process.exit(1);
