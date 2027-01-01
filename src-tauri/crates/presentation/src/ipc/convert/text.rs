use crate::ipc::dto::{MarkedTextDto, Utf16RangeDto};
use pr_nudger_domain::marked_text::MarkedText;

impl From<&MarkedText> for MarkedTextDto {
    fn from(value: &MarkedText) -> Self {
        Self {
            text: value.text().into(),
            ranges: utf16_ranges(value.text(), value.ranges()),
        }
    }
}

pub(super) fn utf16(text: &str, range: &std::ops::Range<usize>) -> Utf16RangeDto {
    Utf16RangeDto {
        start: text[..range.start].encode_utf16().count(),
        end: text[..range.end].encode_utf16().count(),
    }
}

pub(super) fn utf16_ranges(text: &str, ranges: &[std::ops::Range<usize>]) -> Vec<Utf16RangeDto> {
    ranges.iter().map(|range| utf16(text, range)).collect()
}
