use anyhow::{Context, Result};
use count::{count_lines, open_file};
use std::env;

fn main() -> Result<()> {
    let path = env::args()
        .nth(1)
        .with_context(|| "Please provide a file path as an argument")?;

    let reader = open_file(&path).with_context(|| format!("Failed to open file: {}", path))?;
    let line_count =
        count_lines(reader).with_context(|| format!("Failed to count lines in file: {}", path))?;

    println!("      {} lines", line_count);

    Ok(())
}
