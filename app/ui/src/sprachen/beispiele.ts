// Namen und Beschreibungen der Beispiel-Workouts, die nur die Demo mitbringt (kern/tests/daten/workouts.json).
import type { Sprache } from '../typen';

export const BEISPIELE: Record<string, Record<Exclude<Sprache, 'de'>, [name: string, beschreibung: string]>> = {
  'schwelle-3x10': {
    en: ['Threshold 3 × 10', 'Three steady blocks at threshold.'],
    fr: ['Seuil 3 × 10', 'Trois blocs réguliers au seuil.'],
    it: ['Soglia 3 × 10', 'Tre blocchi costanti in soglia.'],
    es: ['Umbral 3 × 10', 'Tres bloques constantes en el umbral.'],
  },
  'schwelle-2x20': {
    en: ['Threshold 2 × 20', 'Two long blocks just below threshold.'],
    fr: ['Seuil 2 × 20', 'Deux longs blocs juste sous le seuil.'],
    it: ['Soglia 2 × 20', 'Due blocchi lunghi appena sotto soglia.'],
    es: ['Umbral 2 × 20', 'Dos bloques largos justo por debajo del umbral.'],
  },
  'sweetspot-3x15': {
    en: ['Sweet Spot 3 × 15', 'Demanding, but easy to repeat.'],
    fr: ['Sweet Spot 3 × 15', 'Exigeant, mais facile à répéter.'],
    it: ['Sweet Spot 3 × 15', 'Impegnativo, ma ben ripetibile.'],
    es: ['Sweet Spot 3 × 15', 'Exigente, pero fácil de repetir.'],
  },
  'sweetspot-kurz': {
    en: ['Sweet Spot in 40 minutes', 'A lot of stimulus in little time: four blocks with short recovery.'],
    fr: ['Sweet Spot en 40 minutes', 'Beaucoup d’effet en peu de temps : quatre blocs avec une courte récupération.'],
    it: ['Sweet Spot in 40 minuti', 'Molto stimolo in poco tempo: quattro blocchi con recupero breve.'],
    es: ['Sweet Spot en 40 minutos', 'Mucho estímulo en poco tiempo: cuatro bloques con poca recuperación.'],
  },
  'ueber-unter': {
    en: ['Over-unders', 'Three blocks around threshold: two minutes below, one above.'],
    fr: ['Au-dessus, en dessous', 'Trois blocs autour du seuil : deux minutes en dessous, une au-dessus.'],
    it: ['Sopra e sotto', 'Tre blocchi attorno alla soglia: due minuti sotto, uno sopra.'],
    es: ['Por encima y por debajo', 'Tres bloques en torno al umbral: dos minutos por debajo, uno por encima.'],
  },
  'treppe': {
    en: ['Steps to threshold', 'Five steps up, twice. The last one is at threshold.'],
    fr: ['Escalier vers le seuil', 'Cinq marches vers le haut, deux fois. La dernière est au seuil.'],
    it: ['Scala alla soglia', 'Cinque gradini in su, due volte. L’ultimo è in soglia.'],
    es: ['Escalera al umbral', 'Cinco escalones hacia arriba, dos veces. El último está en el umbral.'],
  },
  'vo2max-5x4': {
    en: ['VO₂max 5 × 4', 'Five hard intervals with equally long recovery.'],
    fr: ['VO₂max 5 × 4', 'Cinq intervalles durs avec une récupération aussi longue.'],
    it: ['VO₂max 5 × 4', 'Cinque intervalli duri con recupero di pari durata.'],
    es: ['VO₂máx 5 × 4', 'Cinco intervalos duros con recuperación igual de larga.'],
  },
  'vo2max-6x3': {
    en: ['VO₂max 6 × 3', 'A little shorter and a little harder than 5 × 4.'],
    fr: ['VO₂max 6 × 3', 'Un peu plus court et un peu plus dur que 5 × 4.'],
    it: ['VO₂max 6 × 3', 'Un po’ più corto e un po’ più duro di 5 × 4.'],
    es: ['VO₂máx 6 × 3', 'Algo más corto y algo más duro que 5 × 4.'],
  },
  'kurz-hart-10x1': {
    en: ['Short and hard 10 × 1', 'Ten one-minute peaks.'],
    fr: ['Court et dur 10 × 1', 'Dix pointes d’une minute.'],
    it: ['Corto e duro 10 × 1', 'Dieci picchi da un minuto.'],
    es: ['Corto y duro 10 × 1', 'Diez picos de un minuto.'],
  },
  'dreissig-fuenfzehn': {
    en: ['30/15', 'Two sets: 30 seconds hard, 15 seconds easy, ten times.'],
    fr: ['30/15', 'Deux séries : 30 secondes dures, 15 secondes faciles, dix fois.'],
    it: ['30/15', 'Due serie: 30 secondi forte, 15 secondi piano, dieci volte.'],
    es: ['30/15', 'Dos series: 30 segundos fuerte, 15 segundos suave, diez veces.'],
  },
  'grundlage-45': {
    en: ['Endurance 45', 'Three quarters of an hour at an easy pace.'],
    fr: ['Endurance 45', 'Trois quarts d’heure tranquilles.'],
    it: ['Fondo 45', 'Tre quarti d’ora tranquilli.'],
    es: ['Fondo 45', 'Tres cuartos de hora tranquilos.'],
  },
  'grundlage-60': {
    en: ['Endurance 60', 'Steady, with a little more pressure in the second half.'],
    fr: ['Endurance 60', 'Régulier, avec un peu plus de pression en seconde moitié.'],
    it: ['Fondo 60', 'Costante, con un po’ più di spinta nella seconda metà.'],
    es: ['Fondo 60', 'Constante, con algo más de presión en la segunda mitad.'],
  },
  'grundlage-90': {
    en: ['Endurance 90', 'Easy and steady all the way.'],
    fr: ['Endurance 90', 'Tranquille et régulier du début à la fin.'],
    it: ['Fondo 90', 'Tranquillo e costante dall’inizio alla fine.'],
    es: ['Fondo 90', 'Tranquilo y constante de principio a fin.'],
  },
  'grundlage-wellen': {
    en: ['Endurance with waves', 'A long ride with gentle changes.'],
    fr: ['Endurance avec vagues', 'Longue sortie avec de légères variations.'],
    it: ['Fondo a onde', 'Uscita lunga con lievi variazioni.'],
    es: ['Fondo con ondas', 'Salida larga con cambios suaves.'],
  },
  'tempo-2x15': {
    en: ['Tempo 2 × 15', 'Brisk, but still well away from threshold.'],
    fr: ['Tempo 2 × 15', 'Soutenu, mais encore loin du seuil.'],
    it: ['Medio 2 × 15', 'Svelto, ma ancora lontano dalla soglia.'],
    es: ['Tempo 2 × 15', 'Ágil, pero aún lejos del umbral.'],
  },
  'huegelland': {
    en: ['Rolling hills', 'Four climbs by feel: the trainer sets the gradient, you set the pace. Shifting helps.'],
    fr: ['Collines', 'Quatre montées à la sensation : le home-trainer règle la pente, toi l’allure. Changer de vitesse aide.'],
    it: ['Colline', 'Quattro salite a sensazione: il rullo imposta la pendenza, tu il ritmo. Cambiare aiuta.'],
    es: ['Colinas', 'Cuatro subidas por sensaciones: el rodillo pone la pendiente, tú el ritmo. Cambiar de marcha ayuda.'],
  },
  'trittfrequenz': {
    en: ['Smooth pedalling', 'Alternating fast and slow cadence at the same power.'],
    fr: ['Pédalage rond', 'Alternance de cadence rapide et calme à puissance égale.'],
    it: ['Pedalata rotonda', 'Alternanza di cadenza veloce e lenta a pari potenza.'],
    es: ['Pedaleo redondo', 'Alternancia de cadencia rápida y tranquila a la misma potencia.'],
  },
  'lockere-beine': {
    en: ['Easy legs', 'Very light, for the day after.'],
    fr: ['Jambes légères', 'Très facile, pour le lendemain.'],
    it: ['Gambe sciolte', 'Molto leggero, per il giorno dopo.'],
    es: ['Piernas sueltas', 'Muy suave, para el día siguiente.'],
  },
  'lockere-beine-20': {
    en: ['Twenty easy minutes', 'A short spin, nothing more.'],
    fr: ['Vingt minutes faciles', 'Un petit décrassage, rien de plus.'],
    it: ['Venti minuti facili', 'Una breve sgambata, niente di più.'],
    es: ['Veinte minutos suaves', 'Soltar las piernas un rato, nada más.'],
  },
  'aktivierung': {
    en: ['Pre-race activation', 'Light, with three short accelerations.'],
    fr: ['Activation avant la course', 'Facile, avec trois courtes accélérations.'],
    it: ['Attivazione pre-gara', 'Leggero, con tre brevi accelerazioni.'],
    es: ['Activación antes de la carrera', 'Suave, con tres aceleraciones cortas.'],
  },
};
