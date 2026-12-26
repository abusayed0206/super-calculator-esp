//! The device has 32 MB, less the screen. Opening every calculator again and again must fit.
//! In a file of its own, because the limit counts the whole program.

use calc_core::MODELS;
use cap::Cap;
use checks::Ram;
use std::alloc::System;
use ui::{Canvas, Shell, HEIGHT, WIDTH};

#[global_allocator]
static MEMORY: Cap<System> = Cap::new(System, usize::MAX);

const LIMIT: usize = 26 << 20;

#[test]
#[ignore = "needs the ROM folder"]
fn opening_all_100_times_fits_in_memory() {
    let mut shell = Shell::new(Ram::with(&MODELS).unwrap());
    let mut px = vec![0; WIDTH * HEIGHT];
    let mut canvas = Canvas { px: &mut px };
    // The flash memory does not count. Passing the limit ends the program.
    MEMORY.set_limit(MEMORY.allocated() + LIMIT).unwrap();
    let mut after = [0; 100];
    for used in &mut after {
        for model in &MODELS {
            shell.open(model).unwrap();
            for _ in 0..5 {
                shell.tick(20_000, &mut canvas);
            }
            assert!(shell.calculator().is_some(), "{}", shell.message());
        }
        shell.close();
        assert_eq!(shell.message(), "");
        *used = MEMORY.allocated();
    }
    // Later rounds must not keep more than the early ones.
    assert!(after[99] <= after[9], "{} to {}", after[9], after[99]);
}
