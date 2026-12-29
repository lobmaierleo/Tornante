// Alles, was sich mit einer neuen Version der App ändert, steht hier.
export const VERSION = '1.5.0';
export const QUELLE = 'https://github.com/lobmaierleo/Tornante';
const DATEI = `${QUELLE}/releases/download/v${VERSION}/Tornante-${VERSION}`;
export const MAC = `${DATEI}-mac.zip`, WINDOWS = `${DATEI}-windows.exe`;
export const APP = 'https://lobmaierleo.github.io/Tornante/';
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
