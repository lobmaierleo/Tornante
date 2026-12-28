// Läuft in osascript neben der App: Für jede Zeile auf der Eingabe eine Antwortzeile mit dem, was macOS als „Aktueller Titel“ führt.
// MediaRemote gehört zu macOS, ist aber nicht dokumentiert und seit macOS 15.4 nur für Apples eigene Programme lesbar, wie osascript.
ObjC.import('Foundation');
const ein = $.NSFileHandle.fileHandleWithStandardInput, aus = $.NSFileHandle.fileHandleWithStandardOutput;
const ich = Application.currentApplication();
ich.includeStandardAdditions = true;
$.NSBundle.bundleWithPath('/System/Library/PrivateFrameworks/MediaRemote.framework/').load;
ObjC.bindFunction('MRMediaRemoteSendCommand', ['bool', ['int', 'id']]);
const R = $.NSClassFromString('MRNowPlayingRequest');
const TASTE = { umschalten: 2, naechster: 4, voriger: 5 };

function stand() {
  const lautstaerke = ich.getVolumeSettings().outputVolume ?? null, leer = { lage: 'leer', lautstaerke };
  const weg = R.localNowPlayingPlayerPath, titel = R.localNowPlayingItem;
  if (weg.isNil() || weg.client.isNil() || titel.isNil() || titel.nowPlayingInfo.isNil()) return leer;
  const c = weg.client, i = titel.nowPlayingInfo;
  const wert = (n) => ObjC.unwrap(i.valueForKey('kMRMediaRemoteNowPlayingInfo' + n));
  // Webseiten spielen in einem Hilfsprozess; gemeint ist der Browser.
  const kennung = ObjC.unwrap(c.parentApplicationBundleIdentifier) || ObjC.unwrap(c.bundleIdentifier) || '';
  const name = wert('Title') || '', dauer = Number(wert('Duration')), laeuft = !!R.localIsPlaying;
  if (!name && !laeuft) return leer;
  const seit = wert('Timestamp'), lief = laeuft && seit ? Math.max(0, (Date.now() - seit.getTime()) / 1000) : 0;
  const kann = new Set((ObjC.unwrap(R.localSupportedCommands) ?? []).filter((x) => x.isEnabled).map((x) => Number(x.command)));
  return {
    lage: laeuft ? 'laeuft' : 'pause', kennung, app: ObjC.unwrap(c.displayName) || null, lautstaerke,
    titel: { name, interpret: wert('Artist') || '', bild: null, dauer_s: Number.isFinite(dauer) ? dauer : 0 },
    position_s: (Number(wert('ElapsedTime')) || 0) + lief,
    vor: kann.has(TASTE.naechster), zurueck: kann.has(TASTE.voriger),
  };
}

let rest = '';
for (;;) {
  const d = ein.availableData;
  if (Number(d.length) === 0) break;
  const zeilen = (rest + ObjC.unwrap($.NSString.alloc.initWithDataEncoding(d, $.NSUTF8StringEncoding))).split('\n');
  rest = zeilen.pop();
  for (const z of zeilen) {
    let s;
    try {
      const b = JSON.parse(z);
      if (b.was in TASTE) $.MRMediaRemoteSendCommand(TASTE[b.was], $());
      else if (b.was === 'lautstaerke') ich.setVolume(null, { outputVolume: b.prozent });
      s = stand();
    } catch (e) {
      s = { lage: 'fehlt', grund: String(e) };
    }
    aus.writeData($(JSON.stringify(s) + '\n').dataUsingEncoding($.NSUTF8StringEncoding));
  }
}
