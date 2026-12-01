use std::fs;
use std::path::PathBuf;

/// Reads `inputs/dayNN.txt` from the project root.
pub fn read_input(day: u8) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"));
    fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!(
            "missing {}; run `scripts/fetch-input.sh {day}` first",
            path.display()
        )
    })
}
