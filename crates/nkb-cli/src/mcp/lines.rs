//! The input as lines, one message on each.

use std::io::{BufRead, Result};

/// The longest message that is read. The largest thing an assistant sends is a text
/// to look at, which has a ceiling of its own far below this.
pub(super) const LONGEST_LINE: usize = 4 * 1024 * 1024;

/// One line of the input, without its line break.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Line {
    Whole(Vec<u8>),
    /// Past [`LONGEST_LINE`]. The rest of it was read and dropped, so the line after
    /// it is found where it starts.
    TooLong,
}

/// The next line, or `None` at the end of the input. The last one may end without a
/// line break.
pub(super) fn next_line(input: &mut impl BufRead) -> Result<Option<Line>> {
    let mut line = Vec::new();
    let mut length = 0;
    loop {
        let part = input.fill_buf()?;
        if part.is_empty() {
            return Ok((length > 0).then(|| finished(line, length)));
        }
        let end = part.iter().position(|&byte| byte == b'\n');
        let kept = part.get(..end.unwrap_or(part.len())).unwrap_or_default();
        length += kept.len();
        if length <= LONGEST_LINE {
            line.extend_from_slice(kept);
        } else {
            line = Vec::new();
        }
        let read = kept.len() + usize::from(end.is_some());
        input.consume(read);
        if end.is_some() {
            return Ok(Some(finished(line, length)));
        }
    }
}

fn finished(line: Vec<u8>, length: usize) -> Line {
    if length > LONGEST_LINE {
        Line::TooLong
    } else {
        Line::Whole(line)
    }
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;
    use std::io::BufReader;

    fn all(bytes: &[u8]) -> Vec<Line> {
        // A small buffer, so a line is put together from many parts.
        let mut input = BufReader::with_capacity(7, bytes);
        std::iter::from_fn(|| next_line(&mut input).expect("a slice reads")).collect()
    }

    fn whole(text: &str) -> Line {
        Line::Whole(text.as_bytes().to_vec())
    }

    #[test]
    fn the_input_comes_apart_at_its_line_breaks_and_the_last_line_needs_none() {
        assert_eq!(
            all(b"first message\n\nthird, longer than the buffer\r\nlast"),
            [
                whole("first message"),
                whole(""),
                whole("third, longer than the buffer\r"),
                whole("last")
            ]
        );
        assert_eq!(all(b""), []);
        assert_eq!(all(b"\n"), [whole("")]);
    }

    #[test]
    fn a_line_past_the_limit_is_dropped_whole_and_the_next_one_is_read() {
        let mut bytes = vec![b'a'; LONGEST_LINE];
        bytes.extend(b"\n");
        bytes.extend(vec![b'b'; LONGEST_LINE + 1]);
        bytes.extend(b"\nnext\n");
        let read = all(&bytes);
        assert_eq!(read.len(), 3);
        assert_eq!(read[0], Line::Whole(vec![b'a'; LONGEST_LINE]));
        assert_eq!(read[1], Line::TooLong);
        assert_eq!(read[2], whole("next"));
        assert_eq!(all(&vec![b'c'; LONGEST_LINE + 1]), [Line::TooLong]);
    }
}
