//! Texte des Kerns in allen Sprachen. Im Code steht der deutsche Text, `t` und `tf` liefern ihn in der eingestellten Sprache.
//! Die Texte der Oberfläche liegen in `ui/src/sprachen/`. Eine neue Sprache braucht dort eine Datei und hier eine Spalte.
use std::cell::Cell;
use std::fmt::Display;

/// Reihenfolge wie die Spalten in `TEXTE`.
pub const KUERZEL: [&str; 5] = ["de", "en", "fr", "it", "es"];
const DEUTSCH: usize = 0;
const ENGLISCH: usize = 1;

thread_local! {
    /// Der Kern läuft in genau einem Faden; `App::aufruf` stellt die Sprache vor jeder Arbeit ein.
    static SPRACHE: Cell<usize> = const { Cell::new(DEUTSCH) };
}
/// Nummer der Sprache zu einer Angabe wie „de“ oder „fr-CA“; was es nicht gibt, wird Englisch.
pub fn nummer(angabe: &str) -> usize {
    let kurz = angabe.split(['-', '_']).next().unwrap_or_default().to_lowercase();
    KUERZEL.iter().position(|k| *k == kurz).unwrap_or(ENGLISCH)
}
pub fn stelle(nummer: usize) {
    SPRACHE.set(nummer);
}
pub fn uebersetze(text: &str) -> Option<&'static str> {
    TEXTE.iter().find(|z| z[DEUTSCH] == text).map(|z| z[SPRACHE.get()])
}
/// Fester Text. Dass jeder übersetzt ist, prüft der Test unten.
pub fn t(text: &'static str) -> &'static str {
    uebersetze(text).unwrap_or(text)
}
/// Wie `t`, mit Werten für die `{}` im Text.
pub fn tf(text: &'static str, werte: &[&dyn Display]) -> String {
    let mut teile = t(text).split("{}");
    let mut aus = teile.next().unwrap_or_default().to_string();
    for (teil, wert) in teile.zip(werte) {
        aus += &format!("{wert}{teil}");
    }
    aus
}

const TEXTE: &[[&str; KUERZEL.len()]] = &[
    // Abschnitte
    ["Geschafft", "Done", "Terminé", "Finito", "Hecho"],
    ["Intervall {} von {}", "Interval {} of {}", "Intervalle {} sur {}", "Intervallo {} di {}", "Intervalo {} de {}"],
    ["Einfahren", "Warm-up", "Échauffement", "Riscaldamento", "Calentamiento"],
    ["Pause", "Recovery", "Récupération", "Recupero", "Recuperación"],
    ["Anstieg", "Climb", "Montée", "Salita", "Subida"],
    ["Abfahrt", "Descent", "Descente", "Discesa", "Bajada"],
    ["Flach", "Flat", "Plat", "Pianura", "Llano"],
    ["Gleichmäßig", "Steady", "Régulier", "Costante", "Constante"],
    ["Ausfahren", "Cool-down", "Retour au calme", "Defaticamento", "Vuelta a la calma"],
    ["Frei fahren", "Free ride", "Libre", "Libero", "Libre"],
    ["Workout geschafft", "Workout complete", "Séance terminée", "Allenamento completato", "Entrenamiento completado"],
    ["Runde {}", "Lap {}", "Tour {}", "Giro {}", "Vuelta {}"],
    ["Freie Fahrt", "Free ride", "Sortie libre", "Uscita libera", "Salida libre"],
    ["Du fährst frei weiter, solange du magst.", "Keep riding freely for as long as you like.", "Continue librement aussi longtemps que tu veux.", "Continua liberamente finché vuoi.", "Sigue pedaleando libremente todo lo que quieras."],
    // Profil
    ["Die FTP muss zwischen 50 und 600 W liegen.", "FTP must be between 50 and 600 W.", "La FTP doit être comprise entre 50 et 600 W.", "La FTP deve essere tra 50 e 600 W.", "El FTP debe estar entre 50 y 600 W."],
    ["Das Gewicht muss zwischen 25 und 250 kg liegen.", "Weight must be between 25 and 250 kg.", "Le poids doit être compris entre 25 et 250 kg.", "Il peso deve essere tra 25 e 250 kg.", "El peso debe estar entre 25 y 250 kg."],
    ["Die Zonengrenzen müssen von Zone zu Zone steigen.", "Zone limits must increase from zone to zone.", "Les limites doivent augmenter d’une zone à l’autre.", "I limiti devono aumentare di zona in zona.", "Los límites deben aumentar de una zona a otra."],
    ["Der Radumfang muss zwischen 500 und 3500 mm liegen.", "Wheel circumference must be between 500 and 3500 mm.", "La circonférence de roue doit être comprise entre 500 et 3500 mm.", "La circonferenza della ruota deve essere tra 500 e 3500 mm.", "La circunferencia de la rueda debe estar entre 500 y 3500 mm."],
    ["Die Leistung lässt sich über 1 bis 30 Sekunden mitteln.", "Power can be averaged over 1 to 30 seconds.", "La puissance peut être moyennée sur 1 à 30 secondes.", "La potenza si può mediare su 1-30 secondi.", "La potencia se puede promediar entre 1 y 30 segundos."],
    ["Unbekannte Darstellung.", "Unknown appearance.", "Apparence inconnue.", "Aspetto sconosciuto.", "Apariencia desconocida."],
    ["Unbekannte Sprache.", "Unknown language.", "Langue inconnue.", "Lingua sconosciuta.", "Idioma desconocido."],
    // Fehler
    ["Interner Fehler: {}", "Internal error: {}", "Erreur interne : {}", "Errore interno: {}", "Error interno: {}"],
    ["Dieses Workout gibt es nicht mehr.", "This workout no longer exists.", "Cette séance n’existe plus.", "Questo allenamento non esiste più.", "Este entrenamiento ya no existe."],
    ["Das unterstützt der verbundene Trainer nicht.", "The connected trainer doesn’t support this.", "Le home-trainer connecté ne le permet pas.", "Il rullo collegato non lo supporta.", "El rodillo conectado no lo admite."],
    ["Es gibt keine offene Einheit.", "There is no unfinished ride.", "Il n’y a pas de sortie en cours.", "Non c’è nessuna uscita in sospeso.", "No hay ninguna salida pendiente."],
    ["Dieses Gerät ist nicht mehr da.", "This device is no longer available.", "Cet appareil n’est plus disponible.", "Questo dispositivo non è più disponibile.", "Este dispositivo ya no está disponible."],
    ["Nur im Demo-Modus möglich.", "Only available in demo mode.", "Possible uniquement en mode démo.", "Possibile solo in modalità demo.", "Solo disponible en modo demo."],
    ["Diese Einheit gibt es nicht mehr.", "This ride no longer exists.", "Cette sortie n’existe plus.", "Questa uscita non esiste più.", "Esta salida ya no existe."],
    ["Die Messpunkte dieser Einheit sind beschädigt.", "The data of this ride is damaged.", "Les données de cette sortie sont endommagées.", "I dati di questa uscita sono danneggiati.", "Los datos de esta salida están dañados."],
    ["Gib der Gruppe einen Namen.", "Give the group a name.", "Donne un nom au groupe.", "Dai un nome al gruppo.", "Ponle un nombre al grupo."],
    ["Die Gruppe „{}“ gibt es schon.", "The group “{}” already exists.", "Le groupe « {} » existe déjà.", "Il gruppo «{}» esiste già.", "El grupo «{}» ya existe."],
    ["Während einer Fahrt lässt sich der Demo-Modus nicht umschalten.", "Demo mode can’t be switched during a ride.", "Le mode démo ne peut pas être changé pendant une sortie.", "La modalità demo non si può cambiare durante un’uscita.", "El modo demo no se puede cambiar durante una salida."],
    ["Beim freien Fahren gibt es nichts zu überspringen.", "There is nothing to skip in a free ride.", "En sortie libre, il n’y a rien à passer.", "Nell’uscita libera non c’è nulla da saltare.", "En una salida libre no hay nada que saltar."],
    ["Du hast nichts übersprungen.", "You haven’t skipped anything.", "Tu n’as rien passé.", "Non hai saltato nulla.", "No has saltado nada."],
    ["Es läuft gerade keine Fahrt.", "No ride is in progress.", "Aucune sortie en cours.", "Nessuna uscita in corso.", "No hay ninguna salida en curso."],
    ["Es läuft schon eine Fahrt.", "A ride is already in progress.", "Une sortie est déjà en cours.", "C’è già un’uscita in corso.", "Ya hay una salida en curso."],
    ["Zuerst die offene Einheit fortsetzen oder speichern.", "Continue or save the unfinished ride first.", "Reprends ou enregistre d’abord la sortie en cours.", "Prima riprendi o salva l’uscita in sospeso.", "Primero continúa o guarda la salida pendiente."],
    ["Diese Einheit enthält keine Messpunkte.", "This ride contains no data.", "Cette sortie ne contient aucune donnée.", "Questa uscita non contiene dati.", "Esta salida no contiene datos."],
    ["Die Uhrzeit der Einheit ist ungültig.", "The time of this ride is invalid.", "L’heure de cette sortie n’est pas valide.", "L’orario di questa uscita non è valido.", "La hora de esta salida no es válida."],
    ["Die App ist schon in einem anderen Fenster offen.", "The app is already open in another window.", "L’app est déjà ouverte dans une autre fenêtre.", "L’app è già aperta in un’altra finestra.", "La app ya está abierta en otra ventana."],
    ["Der Datenspeicher lässt sich nicht öffnen.", "The data store can’t be opened.", "Impossible d’ouvrir les données enregistrées.", "Impossibile aprire l’archivio dati.", "No se pueden abrir los datos guardados."],
    ["Speichern fehlgeschlagen. Ist noch Platz auf der Festplatte?", "Saving failed. Is there space left on the disk?", "Échec de l’enregistrement. Reste-t-il de la place sur le disque ?", "Salvataggio non riuscito. C’è ancora spazio sul disco?", "No se pudo guardar. ¿Queda espacio en el disco?"],
    // Workouts
    ["Neues Workout", "New workout", "Nouvelle séance", "Nuovo allenamento", "Nuevo entrenamiento"],
    ["{} (Kopie)", "{} (copy)", "{} (copie)", "{} (copia)", "{} (copia)"],
    ["Gib dem Workout einen Namen.", "Give the workout a name.", "Donne un nom à la séance.", "Dai un nome all’allenamento.", "Ponle un nombre al entrenamiento."],
    ["Wiederholungen müssen zwischen 1 und 500 liegen.", "Repeats must be between 1 and 500.", "Les répétitions doivent être comprises entre 1 et 500.", "Le ripetizioni devono essere tra 1 e 500.", "Las repeticiones deben estar entre 1 y 500."],
    ["Das Workout hat zu viele Abschnitte (höchstens {}).", "The workout has too many blocks (maximum {}).", "La séance a trop de blocs ({} au maximum).", "L’allenamento ha troppi blocchi (massimo {}).", "El entrenamiento tiene demasiados bloques (máximo {})."],
    ["Die Trittfrequenz muss zwischen 20 und 200 liegen.", "Cadence must be between 20 and 200.", "La cadence doit être comprise entre 20 et 200.", "La cadenza deve essere tra 20 e 200.", "La cadencia debe estar entre 20 y 200."],
    ["Das Workout enthält keine Abschnitte.", "The workout has no blocks.", "La séance ne contient aucun bloc.", "L’allenamento non contiene blocchi.", "El entrenamiento no tiene bloques."],
    ["Das Workout ist zu lang (höchstens 24 Stunden).", "The workout is too long (maximum 24 hours).", "La séance est trop longue (24 heures au maximum).", "L’allenamento è troppo lungo (massimo 24 ore).", "El entrenamiento es demasiado largo (máximo 24 horas)."],
    ["Abschnitt {} hat keine Dauer.", "Block {} has no duration.", "Le bloc {} n’a pas de durée.", "Il blocco {} non ha durata.", "El bloque {} no tiene duración."],
    ["Abschnitt {} hat eine unmögliche Leistung.", "Block {} has an impossible power.", "Le bloc {} a une puissance impossible.", "Il blocco {} ha una potenza impossibile.", "El bloque {} tiene una potencia imposible."],
    ["Abschnitt {}: Die Steigung muss zwischen −10 und 20 % liegen.", "Block {}: the gradient must be between −10 and 20%.", "Bloc {} : la pente doit être comprise entre −10 et 20 %.", "Blocco {}: la pendenza deve essere tra −10 e 20%.", "Bloque {}: la pendiente debe estar entre −10 y 20 %."],
    ["Abschnitt {} hat Leistung und Steigung zugleich.", "Block {} has both power and gradient.", "Le bloc {} a à la fois une puissance et une pente.", "Il blocco {} ha sia potenza sia pendenza.", "El bloque {} tiene potencia y pendiente a la vez."],
    // Import
    ["Die Datei ist zu groß für ein Workout.", "The file is too large for a workout.", "Le fichier est trop volumineux pour une séance.", "Il file è troppo grande per un allenamento.", "El archivo es demasiado grande para un entrenamiento."],
    ["Das ist keine lesbare ZWO-Datei.", "This is not a readable ZWO file.", "Ce n’est pas un fichier ZWO lisible.", "Non è un file ZWO leggibile.", "No es un archivo ZWO legible."],
    ["Das ist keine ZWO-Datei: Das Element „workout_file“ fehlt.", "This is not a ZWO file: the “workout_file” element is missing.", "Ce n’est pas un fichier ZWO : l’élément « workout_file » est absent.", "Non è un file ZWO: manca l’elemento «workout_file».", "No es un archivo ZWO: falta el elemento «workout_file»."],
    ["Das Workout ist nicht fürs Radfahren.", "This workout is not for cycling.", "Cette séance n’est pas prévue pour le vélo.", "Questo allenamento non è per il ciclismo.", "Este entrenamiento no es de ciclismo."],
    ["Die Datei enthält kein Workout.", "The file contains no workout.", "Le fichier ne contient aucune séance.", "Il file non contiene nessun allenamento.", "El archivo no contiene ningún entrenamiento."],
    ["Importiertes Workout", "Imported workout", "Séance importée", "Allenamento importato", "Entrenamiento importado"],
    ["Aus einer ZWO-Datei importiert.", "Imported from a ZWO file.", "Importée d’un fichier ZWO.", "Importato da un file ZWO.", "Importado de un archivo ZWO."],
    ["Unlesbarer Wert „{}“ in {}.", "Unreadable value “{}” in {}.", "Valeur illisible « {} » dans {}.", "Valore illeggibile «{}» in {}.", "Valor ilegible «{}» en {}."],
    ["Im Abschnitt {} fehlt eine gültige Dauer.", "A valid duration is missing in {}.", "Il manque une durée valide dans {}.", "Manca una durata valida in {}.", "Falta una duración válida en {}."],
    ["Im Abschnitt {} fehlt die Leistung.", "The power is missing in {}.", "Il manque la puissance dans {}.", "Manca la potenza in {}.", "Falta la potencia en {}."],
    ["Steigung neben einer Zielleistung", "gradient alongside a target power", "pente en plus d’une puissance cible", "pendenza insieme a una potenza obiettivo", "pendiente junto a una potencia objetivo"],
    ["Die Zahl der Wiederholungen ist ungültig.", "The number of repeats is invalid.", "Le nombre de répétitions n’est pas valide.", "Il numero di ripetizioni non è valido.", "El número de repeticiones no es válido."],
    // Geräte
    ["Unbenanntes Gerät", "Unnamed device", "Appareil sans nom", "Dispositivo senza nome", "Dispositivo sin nombre"],
    ["{} links", "{} left", "{} gauche", "{} sinistro", "{} izquierdo"],
    ["{} rechts", "{} right", "{} droite", "{} destro", "{} derecho"],
    ["Demo-Trainer", "Demo trainer", "Home-trainer démo", "Rullo demo", "Rodillo demo"],
    ["Demo-Trainer (Tacx)", "Demo trainer (Tacx)", "Home-trainer démo (Tacx)", "Rullo demo (Tacx)", "Rodillo demo (Tacx)"],
    ["Demo-Trainer (Wahoo)", "Demo trainer (Wahoo)", "Home-trainer démo (Wahoo)", "Rullo demo (Wahoo)", "Rodillo demo (Wahoo)"],
    ["Demo-Pedale", "Demo pedals", "Pédales démo", "Pedali demo", "Pedales demo"],
    ["Demo-Pulsgurt", "Demo heart rate strap", "Ceinture cardio démo", "Fascia cardio demo", "Banda de pulso demo"],
    ["Demo-CORE", "Demo CORE", "CORE démo", "CORE demo", "CORE demo"],
    ["Demo-Lenkertasten", "Demo handlebar buttons", "Boutons de guidon démo", "Pulsanti manubrio demo", "Botones de manillar demo"],
    ["Demo-Click", "Demo Click", "Click démo", "Click demo", "Click demo"],
    // Hinweise beim Fahren
    ["Der Trainer hat nicht bestätigt, dass der Widerstand zurückgenommen ist.", "The trainer has not confirmed that the resistance was released.", "Le home-trainer n’a pas confirmé que la résistance est relâchée.", "Il rullo non ha confermato di aver tolto la resistenza.", "El rodillo no ha confirmado que la resistencia se haya retirado."],
    ["{} getrennt.", "{} disconnected.", "{} : déconnecté.", "{}: scollegato.", "{}: desconectado."],
    ["{} getrennt. Bitte unter „Geräte“ neu auswählen.", "{} disconnected. Please select it again under “Devices”.", "{} : déconnecté. Sélectionne-le à nouveau sous « Appareils ».", "{}: scollegato. Selezionalo di nuovo in «Dispositivi».", "{}: desconectado. Vuelve a elegirlo en «Dispositivos»."],
    ["{} schläft. Ein Tastendruck weckt ihn.", "{} is asleep. Press a button to wake it.", "{} est en veille. Appuie sur un bouton pour le réveiller.", "{} è in standby. Premi un pulsante per risvegliarlo.", "{} está en reposo. Pulsa un botón para despertarlo."],
    ["{} getrennt, wird neu verbunden …", "{} disconnected, reconnecting …", "{} : déconnecté, reconnexion …", "{}: scollegato, riconnessione …", "{}: desconectado, reconectando …"],
    ["Der linke Click ist gesperrt. Rechts geht es weiter: B leichter, Z überspringen.", "The left Click is locked. Use the right one: B easier, Z skip.", "Le Click gauche est verrouillé. Continue à droite : B plus facile, Z passer.", "Il Click sinistro è bloccato. Continua a destra: B più facile, Z salta.", "El Click izquierdo está bloqueado. Sigue con el derecho: B más fácil, Z saltar."],
    ["Der Trainer nimmt keine Vorgaben an. „Weiter“ versucht es erneut.", "The trainer is not accepting targets. “Resume” tries again.", "Le home-trainer n’accepte pas les consignes. « Reprendre » réessaie.", "Il rullo non accetta gli obiettivi. «Riprendi» ritenta.", "El rodillo no acepta los objetivos. «Reanudar» lo intenta de nuevo."],
    ["Die App war kurz unterbrochen, zum Beispiel durch den Ruhezustand.", "The app was briefly interrupted, for example by sleep mode.", "L’app a été brièvement interrompue, par exemple par la mise en veille.", "L’app è stata interrotta per poco, ad esempio dallo standby.", "La app se interrumpió un momento, por ejemplo por la suspensión."],
    ["Die Uhr läuft, sobald du trittst.", "The clock starts as soon as you pedal.", "Le chrono démarre dès que tu pédales.", "Il tempo parte appena pedali.", "El tiempo empieza en cuanto pedaleas."],
    ["Kein Trainer verbunden: Ziele werden nur angezeigt.", "No trainer connected: targets are only shown.", "Aucun home-trainer connecté : les objectifs sont seulement affichés.", "Nessun rullo collegato: gli obiettivi vengono solo mostrati.", "Ningún rodillo conectado: los objetivos solo se muestran."],
    ["Der Trainer unterstützt diese Betriebsart nicht.", "The trainer doesn’t support this mode.", "Le home-trainer ne prend pas en charge ce mode.", "Il rullo non supporta questa modalità.", "El rodillo no admite este modo."],
    ["Der Trainer kann keine Steigung; der Widerstand kommt ihr nur nahe.", "The trainer can’t simulate gradient; the resistance only comes close.", "Le home-trainer ne simule pas la pente ; la résistance s’en approche seulement.", "Il rullo non simula la pendenza; la resistenza ci si avvicina soltanto.", "El rodillo no simula la pendiente; la resistencia solo se aproxima."],
    ["Der Trainer kann keine Steigung; sie wird nur angezeigt.", "The trainer can’t simulate gradient; it is only shown.", "Le home-trainer ne simule pas la pente ; elle est seulement affichée.", "Il rullo non simula la pendenza; viene solo mostrata.", "El rodillo no simula la pendiente; solo se muestra."],
    ["Ziel kurz gesenkt. Tritt wieder an, dann steigt es sanft.", "Target lowered for a moment. Start pedalling again and it rises gently.", "Objectif abaissé un instant. Relance le pédalage, il remontera en douceur.", "Obiettivo ridotto per un momento. Riprendi a pedalare e risalirà gradualmente.", "Objetivo reducido un momento. Vuelve a pedalear y subirá poco a poco."],
    ["Dieser Trainer meldet keine Grenzen. Die App stellt höchstens {} W ein.", "This trainer reports no limits. The app sets {} W at most.", "Ce home-trainer n’indique pas de limites. L’app règle {} W au maximum.", "Questo rullo non comunica limiti. L’app imposta al massimo {} W.", "Este rodillo no indica límites. La app ajusta como máximo {} W."],
    ["Der Trainer kann höchstens {} W.", "The trainer can do {} W at most.", "Le home-trainer est limité à {} W.", "Il rullo arriva al massimo a {} W.", "El rodillo llega como máximo a {} W."],
    ["Der Trainer kann nicht unter {} W.", "The trainer can’t go below {} W.", "Le home-trainer ne descend pas sous {} W.", "Il rullo non scende sotto {} W.", "El rodillo no baja de {} W."],
    ["Leistung kommt vorübergehend vom Trainer.", "Power is temporarily taken from the trainer.", "La puissance vient temporairement du home-trainer.", "La potenza arriva temporaneamente dal rullo.", "La potencia viene temporalmente del rodillo."],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jeder_text_ist_uebersetzt() {
        let quellen = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let mut dateien: Vec<_> = std::fs::read_dir(quellen).unwrap().map(|d| d.unwrap().path()).collect();
        dateien.push(concat!(env!("CARGO_MANIFEST_DIR"), "/../mac/src/lib.rs").into());
        let mut benutzt = vec!["Unbenanntes Gerät".to_string()];
        for d in dateien.iter().filter(|d| !d.ends_with("sprache.rs")) {
            let q = std::fs::read_to_string(d).unwrap();
            for anfang in ["t(\"", "tf(\""] {
                for (i, _) in q.match_indices(anfang).filter(|(i, _)| !q[..*i].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.')) {
                    let rest = &q[i + anfang.len()..];
                    benutzt.push(rest[..rest.find('"').unwrap()].to_string());
                }
            }
        }
        for (_, name, _) in [crate::trainer::Protokoll::Ftms, crate::trainer::Protokoll::Tacx, crate::trainer::Protokoll::Wahoo].into_iter().flat_map(crate::simulation::geraete) {
            benutzt.push(name.to_string());
        }
        assert!(benutzt.len() > 80);
        for b in &benutzt {
            assert!(TEXTE.iter().any(|z| z[0] == b), "Übersetzung fehlt: {b}");
        }
        for (i, z) in TEXTE.iter().enumerate() {
            assert!(benutzt.iter().any(|b| b == z[0]), "Unbenutzt: {}", z[0]);
            assert!(TEXTE[..i].iter().all(|a| a[0] != z[0]), "Doppelt: {}", z[0]);
            assert!(z.iter().all(|s| !s.is_empty() && s.matches("{}").count() == z[0].matches("{}").count()), "Platzhalter: {}", z[0]);
        }
    }
    #[test]
    fn sprache_nach_dem_system() {
        assert_eq!(["de-AT", "FR", "it_IT", "es-419", "nl-NL", ""].map(|s| KUERZEL[nummer(s)]), ["de", "fr", "it", "es", "en", "en"]);
        stelle(nummer("fr"));
        assert_eq!(tf("Intervall {} von {}", &[&2, &5]), "Intervalle 2 sur 5");
        assert_eq!(t("Pause"), "Récupération");
    }
}
