use super::build_regex;
use regex::Regex;

use crate::core::config::HashConfig;

use super::super::palette::{Palette, StyleId};
use super::super::span::{Collector, Finder};

const SHORTEST_HASH: usize = 32;
const BLOCK: usize = SHORTEST_HASH / 2;

#[derive(Debug, Clone)]
pub(crate) struct HashFinder {
    regex: Regex,
    number: StyleId,
    letter: StyleId,
}

impl HashFinder {
    pub fn new(config: HashConfig, palette: &mut Palette) -> Self {
        let pattern = r"\b(?:[0-9a-fA-F]{32}|[0-9a-fA-F]{40}|[0-9a-fA-F]{64})\b";
        let regex = build_regex(pattern);

        Self {
            regex,
            number: palette.intern(config.number),
            letter: palette.intern(config.letter),
        }
    }
}

fn has_all_hex_block(bytes: &[u8]) -> bool {
    let (blocks, _) = bytes.as_chunks::<BLOCK>();
    blocks.iter().any(|block| block.iter().all(u8::is_ascii_hexdigit))
}

impl Finder for HashFinder {
    fn find_spans(&self, input: &str, collector: &mut Collector) {
        if !has_all_hex_block(input.as_bytes()) {
            return;
        }

        for m in self.regex.find_iter(input) {
            for (i, b) in m.as_str().bytes().enumerate() {
                let style = if b.is_ascii_digit() { self.number } else { self.letter };
                collector.push(m.start() + i, m.start() + i + 1, style);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{assert_no_spans, span_texts};
    use super::*;
    use crate::style::{Color, Style};

    const SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    fn finder(number: Color, letter: Color) -> HashFinder {
        HashFinder::new(
            HashConfig {
                number: Style::new().fg(number),
                letter: Style::new().fg(letter),
            },
            &mut Palette::new(),
        )
    }

    fn single_color_finder() -> HashFinder {
        finder(Color::Red, Color::Red)
    }

    #[test]
    fn digits_and_letters_are_styled_separately() {
        let texts = span_texts("9e107d9d372bb6826bd81d3542a419d6", &finder(Color::Blue, Color::Red));
        assert_eq!(texts[..5], ["9", "e", "107", "d", "9"]);
    }

    #[test]
    fn finds_only_the_three_hash_lengths() {
        for len in 1..=SHA256.len() {
            let hash = &SHA256[..len];
            let texts = span_texts(hash, &single_color_finder());
            let expected = if [32, 40, 64].contains(&len) {
                vec![hash]
            } else {
                vec![]
            };
            assert_eq!(texts, expected, "length {len}");
        }
    }

    #[test]
    fn finds_hashes_at_every_offset() {
        let hash = &SHA256[..SHORTEST_HASH];
        for offset in 0..SHORTEST_HASH {
            let input = format!("{}{hash}", " ".repeat(offset));
            assert_eq!(span_texts(&input, &single_color_finder()), [hash], "offset {offset}");
        }
    }

    #[test]
    fn finds_prefixed_and_uppercase_hashes() {
        let digest = format!("sha256:{SHA256}");
        assert_eq!(span_texts(&digest, &single_color_finder()), [SHA256]);

        let session = "SessionId=E621EC9A3144227E7B9A35DF98F1A0CF,";
        assert_eq!(
            span_texts(session, &single_color_finder()),
            ["E621EC9A3144227E7B9A35DF98F1A0CF"]
        );
    }

    #[test]
    fn hashes_inside_longer_words_do_not_match() {
        assert_no_spans(&format!("x{SHA256}"), &single_color_finder());
        assert_no_spans(&format!("{SHA256}_v2"), &single_color_finder());
    }
}
