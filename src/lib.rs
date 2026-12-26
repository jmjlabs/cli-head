use std::io::{self, BufRead, Read, Write};

#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadMode {
    Lines(u64),
    Bytes(u64),
}

/// Copies the leading N lines or N bytes from reader into writer in O(1) memory.
pub fn head_stream<R: BufRead, W: Write>(
    mut reader: R,
    writer: &mut W,
    mode: HeadMode,
) -> io::Result<()> {
    match mode {
        HeadMode::Bytes(limit) => {
            let mut limited = reader.take(limit);
            io::copy(&mut limited, writer)?;
            Ok(())
        }
        HeadMode::Lines(limit) => {
            if limit == 0 {
                return Ok(());
            }
            let mut buf = Vec::with_capacity(4096);
            for _ in 0..limit {
                buf.clear();
                let n = reader.read_until(b'\n', &mut buf)?;
                if n == 0 {
                    break;
                }
                writer.write_all(&buf)?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn outputs_exact_line_count() {
        let mut out = Vec::new();
        head_stream(Cursor::new(b"1\n2\n3\n4\n"), &mut out, HeadMode::Lines(2)).unwrap();
        assert_eq!(out, b"1\n2\n");
    }

    #[test]
    fn outputs_exact_byte_count() {
        let mut out = Vec::new();
        head_stream(Cursor::new(b"abcdefghi"), &mut out, HeadMode::Bytes(4)).unwrap();
        assert_eq!(out, b"abcd");
    }

    #[test]
    fn handles_zero_limit_without_reading() {
        let mut out = Vec::new();
        head_stream(Cursor::new(b"hello\n"), &mut out, HeadMode::Lines(0)).unwrap();
        assert!(out.is_empty());
    }
}
