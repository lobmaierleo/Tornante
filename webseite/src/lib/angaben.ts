// Alles, was sich mit einer neuen Version der App ändert, steht hier.
export const VERSION: string = '1.2.0';
/** Spotify steckt erst in der Version nach 1.2.0. Bis dahin sagt die Seite das dazu. */
export const MIT_SPOTIFY = VERSION !== '1.2.0';
export const QUELLE = 'https://github.com/lobmaierleo/tornante';
export const DOWNLOAD = `${QUELLE}/releases/download/v${VERSION}/Tornante-${VERSION}-mac.zip`;
export const APP = 'https://lobmaierleo.github.io/tornante/';
export const DEMO = `${APP}?demo&tempo=20`;
export const BERICHT = `${QUELLE}/issues/new/choose`;
/** Aus der Tabelle in README.md */
export const GERAETE: [geraet: string, wie: string][] = [
  ['Smarttrainer', 'Bluetooth FTMS mit ERG, Steigung und Widerstand'],
  ['Tacx und ältere Wahoo-Trainer ohne FTMS', 'Ihre eigenen Bluetooth-Protokolle, höchstens 400 W'],
  ['Leistungsmesser, Puls, Trittfrequenz, Tempo', 'Bluetooth-Standard, du wählst die Quelle für jeden Wert'],
  ['Zwift Click', 'Die ältere einteilige und die neuere zweiteilige Fassung'],
  ['Lenkertasten', 'OpenBikeControl'],
  ['CORE', 'Kern- und Hauttemperatur'],
];
