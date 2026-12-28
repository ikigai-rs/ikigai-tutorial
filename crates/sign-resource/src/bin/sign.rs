//! "Signing a resource", end to end: `cargo run -p sign-resource`.
//!
//! Reads the board, signs it, checks the signature and prints the JSON verdict; then changes
//! one byte and prints the verdict again. Every line it prints is on the chapter's page, and
//! `tests/book_runs.rs` holds the page to it.

use sign_resource::{kernel, nobody, reason, sign, source, verify, BOARD};

// ANCHOR: main
fn main() {
    let kernel = kernel();
    let board = source(&kernel, BOARD, &[], &nobody())
        .expect("the board")
        .bytes;
    print!("{}", String::from_utf8_lossy(&board));

    let graph = sign(&kernel, &board).expect("signed");
    print!("{graph}");

    let verdict = verify(&kernel, &board, &graph);
    println!("{verdict}");

    let mut changed = board.clone();
    changed[0] = b'O'; // the first square: X becomes O
    let verdict = verify(&kernel, &changed, &graph);
    println!("{verdict}");
    println!("reason: {}", reason(&verdict));
}
// ANCHOR_END: main
