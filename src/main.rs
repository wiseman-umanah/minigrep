extern crate minigrep_wise;

use minigrep_wise::Config;
use std::{env, process};

fn main() {
    let config = Config::new(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {}", err);
        process::exit(1);
    });

    if let Err(e) = minigrep_wise::run(config) {
        eprintln!("Application error: {}", e);

        process::exit(1);
    }
}
