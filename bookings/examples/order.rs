//! The order in which HashMap and BTreeMap return their keys.

use std::collections::{BTreeMap, HashMap};

fn main() {
    let names = ["Anna", "Boris", "Vera", "Gleb", "Dina"];
    let hash: HashMap<&str, usize> = names.iter().map(|n| (*n, n.len())).collect();
    let tree: BTreeMap<&str, usize> = names.iter().map(|n| (*n, n.len())).collect();
    println!("HashMap:  {:?}", hash.keys().collect::<Vec<_>>());
    println!("BTreeMap: {:?}", tree.keys().collect::<Vec<_>>());
}
