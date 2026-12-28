use super::build_regex;
use regex::Regex;

use crate::core::config::{DurationConfig, SizeConfig};
use crate::style::Style;

use super::super::palette::{Palette, StyleId};
use super::super::span::{Collector, Finder};

const DURATION_UNITS: &[&str] = &["ns", "us", "µs", "ms", "s", "m", "h"];
const SIZE_UNITS: &[&str] = &["kB", "KB", "MB", "GB", "TB", "PB", "KiB", "MiB", "GiB", "TiB", "PiB"];

#[derive(Debug, Clone)]
pub(crate) struct UnitFinder {
    regex: Regex,
    any_unit: Regex,
    after_digit: Vec<u8>,
    value: StyleId,
    separator: StyleId,
    unit: StyleId,
}

impl UnitFinder {
    pub fn durations(config: DurationConfig, palette: &mut Palette) -> Self {
        Self::new(DURATION_UNITS, "", config.value, config.separator, config.unit, palette)
    }

    pub fn sizes(config: SizeConfig, palette: &mut Palette) -> Self {
        Self::new(SIZE_UNITS, " ", config.value, config.separator, config.unit, palette)
    }

    fn new(
        units: &[&str],
        optional_gap: &str,
        value: Style,
        separator: Style,
        unit: Style,
        palette: &mut Palette,
    ) -> Self {
        let number = r"\b(?P<integer>\d+)(?:(?P<dot>\.)(?P<fraction>\d+))?";
        let units_pattern = units.join("|");
        let regex = build_regex(&format!(r"{number}(?:{optional_gap})?(?P<unit>{units_pattern})\b"));
        let after_digit = units.iter().chain([&optional_gap]);

        Self {
            regex,
            any_unit: build_regex(&units_pattern),
            after_digit: after_digit.filter_map(|text| text.bytes().next()).collect(),
            value: palette.intern(value),
            separator: palette.intern(separator),
            unit: palette.intern(unit),
        }
    }

    fn may_match(&self, input: &str) -> bool {
        let digit_then_unit = |w: &[u8]| w[0].is_ascii_digit() && self.after_digit.contains(&w[1]);

        self.any_unit.is_match(input) && input.as_bytes().windows(2).any(digit_then_unit)
    }
}

impl Finder for UnitFinder {
    fn find_spans(&self, input: &str, collector: &mut Collector) {
        if !self.may_match(input) {
            return;
        }

        for caps in self.regex.captures_iter(input) {
            let integer = caps.name("integer").unwrap();
            collector.push(integer.start(), integer.end(), self.value);

            if let Some(dot) = caps.name("dot") {
                let fraction = caps.name("fraction").unwrap();
                collector.push(dot.start(), dot.end(), self.separator);
                collector.push(fraction.start(), fraction.end(), self.value);
            }

            let unit = caps.name("unit").unwrap();
            collector.push(unit.start(), unit.end(), self.unit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{assert_no_spans, span_texts};
    use super::*;
    use crate::style::{Color, Style};

    fn durations() -> UnitFinder {
        UnitFinder::durations(
            DurationConfig {
                value: Style::new().fg(Color::Cyan),
                separator: Style::new().fg(Color::Red),
                unit: Style::new().fg(Color::Magenta),
            },
            &mut Palette::new(),
        )
    }

    fn sizes() -> UnitFinder {
        UnitFinder::sizes(SizeConfig::default(), &mut Palette::new())
    }

    #[test]
    fn finds_durations() {
        let texts = span_texts("took 150ms and 2.5s", &durations());
        assert_eq!(texts, ["150", "ms", "2", ".", "5", "s"]);
    }

    #[test]
    fn finds_every_unit() {
        let texts = span_texts("5ns 5us 5ms 5s 5m 5h", &durations());
        assert_eq!(texts, ["5", "ns", "5", "us", "5", "ms", "5", "s", "5", "m", "5", "h"]);
    }

    #[test]
    fn finds_micro_sign_unit() {
        let texts = span_texts("took 250.5µs", &durations());
        assert_eq!(texts, ["250", ".", "5", "µs"]);
    }

    #[test]
    fn plain_numbers_are_not_durations() {
        assert_no_spans("status 200 port 8080", &durations());
    }

    #[test]
    fn compound_durations_do_not_match() {
        assert_no_spans("waited 1h30m", &durations());
    }

    #[test]
    fn unit_must_terminate_the_word() {
        assert_no_spans("5management 3msg", &durations());
    }

    #[test]
    fn durations_must_be_attached_to_the_number() {
        assert_no_spans("took 5 ms", &durations());
    }

    #[test]
    fn finds_sizes() {
        let texts = span_texts("used 512MB of 1.5GiB, sent 2.0 MB", &sizes());
        assert_eq!(texts, ["512", "MB", "1", ".", "5", "GiB", "2", ".", "0", "MB"]);
    }

    #[test]
    fn finds_every_size_unit() {
        for unit in SIZE_UNITS {
            assert_eq!(span_texts(&format!("5{unit}"), &sizes()), ["5", unit]);
        }
    }

    #[test]
    fn ambiguous_units_are_not_sizes() {
        assert_no_spans("100K 5M 12B 4096 bytes 3 Main 5  MB", &sizes());
    }
}
