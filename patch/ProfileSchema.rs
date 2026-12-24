// Standalone build helper. Use the same keys, literal choices and exclusions
// as VODKA's launcher, even when the runner is not installed yet.
#[allow(dead_code)]
#[path = "../baseline/crates/larp-game/src/settings.rs"]
mod title;

fn main() {
    for def in title::SETTINGS.iter().filter(|d| d.in_profiles() && !d.ini_only() && !d.at_launch()) {
        let choices = def.choices.iter().map(|c| c.text).collect::<Vec<_>>().join("\t");
        println!("{}\t{}", def.key, choices);
    }
}
