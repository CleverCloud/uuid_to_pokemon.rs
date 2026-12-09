#![cfg_attr(feature = "bench", feature(test))]

// The `test` crate is not part of the extern prelude, it has to be linked explicitly.
extern crate test;

use std::fmt::Write;
use test::{black_box, Bencher};
use uuid::Uuid;
use uuid_to_pokemon::uuid_to_pokemon;

#[bench]
fn bench_eq(b: &mut Bencher) {
    let u = Uuid::nil();
    b.iter(|| {
        for _ in 0..100 {
            black_box(uuid_to_pokemon(u).to_string() == "Busy bulbasaur");
            black_box("Busy bulbasaur" == uuid_to_pokemon(u).to_string());
        }
    });
}

#[bench]
fn bench_eq_rand(b: &mut Bencher) {
    b.iter(|| {
        let u = Uuid::new_v4();
        for _ in 0..100 {
            black_box(uuid_to_pokemon(u).to_string() == "Busy bulbasaur");
            black_box("Busy bulbasaur" == uuid_to_pokemon(u).to_string());
        }
    });
}

#[bench]
fn bench_write(b: &mut Bencher) {
    b.iter(|| {
        let mut s = String::new();
        let u = Uuid::new_v4();
        for _ in 0..100 {
            let _ = write!(s, "{}", uuid_to_pokemon(u));
        }
        s
    });
}
