use super::build_regex;
use regex::Regex;

use crate::core::config::NumberConfig;

use super::super::palette::{Palette, StyleId};
use super::super::span::{Collector, Finder};

#[derive(Debug, Clone)]
pub(crate) struct NumberFinder {
    regex: Regex,
    style: StyleId,
}

impl NumberFinder {
    pub fn new(config: NumberConfig, palette: &mut Palette) -> Self {
        let pattern = r"(?:\bv)?\d+(?:\.\d+)+|\b\d+\b";
        let regex = build_regex(pattern);

        Self {
            regex,
            style: palette.intern(config.style),
        }
    }
}

impl Finder for NumberFinder {
    fn find_spans(&self, input: &str, collector: &mut Collector) {
        if !input.bytes().any(|b| b.is_ascii_digit()) {
            return;
        }

        for m in self.regex.find_iter(input) {
            collector.push(m.start(), m.end(), self.style);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{assert_no_spans, span_texts};
    use super::*;
    use crate::style::{Color, Style};

    fn make_finder() -> NumberFinder {
        NumberFinder::new(
            NumberConfig {
                style: Style::new().fg(Color::Cyan),
            },
            &mut Palette::new(),
        )
    }

    #[test]
    fn finds_numbers() {
        let texts = span_texts("hello 42 world 3.14", &make_finder());
        assert_eq!(texts, ["42", "3.14"]);
    }

    #[test]
    fn dotted_numbers_are_one_number() {
        let texts = span_texts("v1.2.3 1.25.3 Chrome/126.0.6478.127", &make_finder());
        assert_eq!(texts, ["v1.2.3", "1.25.3", "126.0.6478.127"]);
    }

    #[test]
    fn finds_dotted_numbers_attached_to_words() {
        let texts = span_texts("go1.22.3 TLSv1.3 1.2.3rc1", &make_finder());
        assert_eq!(texts, ["1.22.3", "1.3", "1.2.3"]);
    }

    #[test]
    fn integers_attached_to_words_do_not_match() {
        assert_no_spans("v2 utf8 5management", &make_finder());
    }

    #[test]
    fn no_match_produces_no_spans() {
        assert_no_spans("no numbers here", &make_finder());
    }
}
