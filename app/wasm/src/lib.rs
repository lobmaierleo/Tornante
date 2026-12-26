//! Texte wandern über einen gemeinsamen Puffer: `platz(n)` reserviert ihn, die Seite schreibt UTF-8 hinein,
//! `aufruf` liest ihn, legt die Antwort dort ab und meldet deren Länge; `puffer()` liefert die Adresse.
//! WebAssembly läuft hier in genau einem Thread.

use kern::app::App;
use std::cell::RefCell;

thread_local! {
    static APP: RefCell<App> = RefCell::default();
    static PUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn platz(n: usize) -> *mut u8 {
    PUFFER.with_borrow_mut(|p| {
        p.clear();
        p.resize(n, 0);
        p.as_mut_ptr()
    })
}
#[no_mangle]
pub extern "C" fn puffer() -> *const u8 {
    PUFFER.with_borrow(|p| p.as_ptr())
}
#[no_mangle]
pub extern "C" fn aufruf(jetzt: f64, unix_ms: f64) -> usize {
    PUFFER.with_borrow_mut(|p| {
        let eingabe = String::from_utf8_lossy(p).into_owned();
        *p = APP.with_borrow_mut(|a| a.aufruf(&eingabe, jetzt, unix_ms)).into_bytes();
        p.len()
    })
}
