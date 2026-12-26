//! Dieselben Schlüssel-Wert-Tabellen wie im Browser, hier in SQLite.
use rusqlite::{params, Connection, Result};
use std::path::Path;

pub struct Speicher(Connection);
impl Speicher {
    pub fn oeffne(pfad: &Path) -> Result<Self> {
        let db = Connection::open(pfad)?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS eintraege (tabelle TEXT NOT NULL, schluessel TEXT NOT NULL, wert TEXT NOT NULL, PRIMARY KEY (tabelle, schluessel)) WITHOUT ROWID")?;
        Ok(Speicher(db))
    }
    /// Alles oder nichts.
    pub fn speichere(&mut self, eintraege: &[(String, String, Option<String>)]) -> Result<()> {
        let t = self.0.transaction()?;
        for (tabelle, schluessel, wert) in eintraege {
            match wert {
                Some(w) => t.prepare_cached("INSERT OR REPLACE INTO eintraege VALUES (?, ?, ?)")?.execute(params![tabelle, schluessel, w])?,
                None => t.prepare_cached("DELETE FROM eintraege WHERE tabelle = ? AND schluessel = ?")?.execute(params![tabelle, schluessel])?,
            };
        }
        t.commit()
    }
    pub fn lade(&self, tabelle: &str, praefix: &str) -> Result<Vec<(String, String, String)>> {
        self.0
            .prepare_cached("SELECT tabelle, schluessel, wert FROM eintraege WHERE tabelle = ?1 AND substr(schluessel, 1, length(?2)) = ?2 ORDER BY schluessel")?
            .query_map(params![tabelle, praefix], |z| Ok((z.get(0)?, z.get(1)?, z.get(2)?)))?
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn speichern_laden_loeschen() {
        let mut s = Speicher::oeffne(Path::new(":memory:")).unwrap();
        let e = |k: &str, w: Option<&str>| ("punkte".to_string(), k.to_string(), w.map(String::from));
        s.speichere(&[e("1/00001", Some("b")), e("1/00000", Some("a")), e("12/00000", Some("x"))]).unwrap();
        s.speichere(&[e("1/00000", Some("neu")), e("12/00000", None)]).unwrap();
        assert_eq!(s.lade("punkte", "1/").unwrap().into_iter().map(|z| z.2).collect::<Vec<_>>(), ["neu", "b"]);
        assert!(s.lade("punkte", "12/").unwrap().is_empty());
    }
}
