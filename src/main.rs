use anyhow::{Result, bail};
use count::count_lines_in_path;
use std::env;

fn main() -> Result<()> {
    let mut total_count: usize = 0;

    let args: Vec<_> = env::args().skip(1).collect();

    if args.is_empty() {
        bail!("Usage count <FILE>...");
    }

    for path in args {
        let line_count = count_lines_in_path(path.as_str())?;

        total_count += line_count;

        println!("      {} {}", line_count, path);
    }

    println!("      {} lines", total_count);

    Ok(())
}
