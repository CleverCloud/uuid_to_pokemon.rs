use clap::Parser;
use uuid::Uuid;
use uuid_to_pokemon::uuid_to_pokemon;

/// Translate UUIDs into qualified pokemon names.
#[derive(Parser)]
#[command(name = "uuid-to-pokemon", version, about, long_about = None)]
struct Opt {
    /// UUIDs to translate. A random UUID is used when none is given.
    #[arg(value_name = "UUID")]
    uuids: Vec<Uuid>,
}

fn main() {
    let opt = Opt::parse();

    let uuids = if opt.uuids.is_empty() {
        vec![Uuid::new_v4()]
    } else {
        opt.uuids
    };

    for u in uuids {
        println!("{}\t{}", u, uuid_to_pokemon(u));
    }
}
