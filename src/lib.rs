use anyhow::Result;
use std::io::BufRead;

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

pub fn count_lines_in_path(path: &str) -> Result<usize> {
    let reader = open_file(path)?;

    let count = count_lines(reader)?;

    Ok(count)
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
    #[test]
    fn test_count_lines_in_path() -> Result<()> {
        let path = "tests/data/test.txt";
        let lines = count_lines_in_path(path)?;
        assert_eq!(lines, 2, "wrong line count");
        Ok(())
    }
}
