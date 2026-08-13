use std::io::{BufRead, Result};

pub fn count_lines(reader: impl BufRead) -> Result<usize> {
    let mut line_count = 0;

    for line in reader.lines() {
        line?; // Read the line and propagate any errors
        line_count += 1;
    }

    Ok(line_count)
}

pub fn open_file(path: &str) -> Result<impl BufRead> {
    let file = std::fs::File::open(path)?;
    Ok(std::io::BufReader::new(file))
}

/// test module
#[cfg(test)]
mod tests {

    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_count_lines() -> Result<()> {
        let input = Cursor::new("one\ntwo\nthree\n");
        let lines = count_lines(input)?;
        assert_eq!(lines, 3, "wrong line count");

        Ok(())
    }
}
