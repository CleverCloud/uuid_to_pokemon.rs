# UUID to POKéMON

[![Crates.io](https://img.shields.io/crates/v/uuid_to_pokemon.svg)](https://crates.io/crates/uuid_to_pokemon)
[![Documentation](https://docs.rs/uuid_to_pokemon/badge.svg)](https://docs.rs/uuid_to_pokemon)
[![CI](https://github.com/CleverCloud/uuid_to_pokemon.rs/actions/workflows/ci.yml/badge.svg)](https://github.com/CleverCloud/uuid_to_pokemon.rs/actions/workflows/ci.yml)

This simple crate allows you to translate a UUID to a pokémon name.

The purpose is to provide simple names to address objects, so you can easily talk with
people about the objects.

The function is not injective. This means several UUIDs will give the same name. We don't
consider it an issue since context (like owner of object) will help dedup the search.

## Usage

```rust
use uuid::Uuid;
use uuid_to_pokemon::uuid_to_pokemon;

fn main() {
    let u = Uuid::new_v4();
    println!("{}", uuid_to_pokemon(u)); // e.g. "Careless pidgeotto"
}
```

## Command line

The workspace also ships a small CLI:

```console
$ cargo run --bin uuid-to-pokemon -- 43654e77-0aa4-4551-b545-b0ec6f895f53
43654e77-0aa4-4551-b545-b0ec6f895f53	Amusing furret
```

Run it without any argument to get a random UUID translated:

```console
$ cargo run --bin uuid-to-pokemon
e5b4b0d2-1f5f-4a8e-9c3d-6b7a8e9f0a1b	Cheerful jumpluff
```

## Minimum Supported Rust Version

Rust 1.89. The library edition is 2021.

## Benchmarks

The benchmarks rely on the unstable `test` crate, so they are only compiled when the
`bench` feature is enabled, and they need a nightly toolchain:

```console
$ cargo +nightly bench --package uuid_to_pokemon --features bench
```
