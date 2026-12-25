use std::collections::BTreeSet;
use std::path::PathBuf;
use std::{env, fs};

#[path = "src/lowercase.rs"]
mod lowercase;
#[path = "src/word_table.rs"]
mod word_table;

use lowercase::LocaleLowercase;

const LEXICON: &str = "lexicon/lexicon.txt";

fn main() {
    println!("cargo::rerun-if-changed={LEXICON}");
    println!("cargo::rerun-if-changed=src/lowercase.rs");
    println!("cargo::rerun-if-changed=src/word_table.rs");
    let lexicon = fs::read_to_string(LEXICON).expect("read the lexicon");
    let mut words = BTreeSet::new();
    let mut compounds = String::new();
    for line in lexicon
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        if line.starts_with("@compound\t") {
            compounds.push_str(line);
            compounds.push('\n');
        } else {
            words.insert(line.to_locale_lowercase());
        }
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));
    fs::write(out.join("words.bin"), word_table::build(&words)).expect("write the word table");
    fs::write(out.join("compounds.txt"), compounds).expect("write the compound parts");
}
