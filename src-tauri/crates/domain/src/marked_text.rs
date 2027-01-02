use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MarkedTextError {
    #[error("invalid UTF-8 byte range")]
    InvalidTextRange,
    #[error("empty text range")]
    EmptyTextRange,
    #[error("text ranges must be ordered and separated")]
    UnorderedTextRanges,
}

/// Ranges are half-open byte ranges into the UTF-8 text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkedText {
    text: String,
    ranges: Vec<Range<usize>>,
}

impl MarkedText {
    pub fn new(text: String, ranges: Vec<Range<usize>>) -> Result<Self, MarkedTextError> {
        let mut previous_end = None;
        for range in &ranges {
            if text.get(range.clone()).is_none() {
                return Err(MarkedTextError::InvalidTextRange);
            }
            if range.start == range.end {
                return Err(MarkedTextError::EmptyTextRange);
            }
            if previous_end.is_some_and(|end| range.start <= end) {
                return Err(MarkedTextError::UnorderedTextRanges);
            }
            previous_end = Some(range.end);
        }
        Ok(Self { text, ranges })
    }

    /// Text with no range.
    pub fn plain(text: String) -> Self {
        Self {
            text,
            ranges: Vec::new(),
        }
    }

    /// Split at a byte offset. A mark that crosses the offset is cut in two.
    /// Fails with `InvalidTextRange` when `at` is past the end or inside a character.
    pub fn split_at(self, at: usize) -> Result<(MarkedText, MarkedText), MarkedTextError> {
        if !self.text.is_char_boundary(at) {
            return Err(MarkedTextError::InvalidTextRange);
        }
        let mut left = Self::plain(self.text);
        let mut right = Self::plain(left.text.split_off(at));
        for range in self.ranges {
            if range.start < at {
                left.ranges.push(range.start..range.end.min(at));
            }
            if range.end > at {
                right
                    .ranges
                    .push(range.start.saturating_sub(at)..range.end - at);
            }
        }
        Ok((left, right))
    }

    /// Join the texts, shifting the marks of `other` and merging marks that touch.
    pub fn joined(self, separator: &str, other: MarkedText) -> Self {
        let Self {
            mut text,
            mut ranges,
        } = self;
        text.push_str(separator);
        let offset = text.len();
        text.push_str(&other.text);
        for range in other.ranges {
            push_range(&mut ranges, offset + range.start..offset + range.end);
        }
        Self { text, ranges }
    }

    /// Remove a group pattern and trim the row title, keeping marks on the remaining text.
    pub fn without_pattern(self, removed: Range<usize>) -> Self {
        if self.text.get(removed.clone()).is_none() {
            return self;
        }
        let before = &self.text[..removed.start];
        let mut after = &self.text[removed.end..];
        if before.is_empty() || before.ends_with(char::is_whitespace) {
            after = after.trim_start();
        }
        let joined = format!("{before}{after}");
        let trimmed = joined.trim();
        if trimmed.is_empty() {
            return self;
        }

        // Project both ends through the cut, then clip to the trimmed text.
        let removed = before.len()..self.text.len() - after.len();
        let leading = joined.len() - joined.trim_start().len();
        let project = |i: usize| {
            let cut = i.saturating_sub(removed.start).min(removed.len());
            (i - cut).saturating_sub(leading).min(trimmed.len())
        };
        let mut ranges = Vec::new();
        for range in self.ranges {
            push_range(&mut ranges, project(range.start)..project(range.end));
        }
        Self {
            text: trimmed.into(),
            ranges,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn ranges(&self) -> &[Range<usize>] {
        &self.ranges
    }
}

// Joining and trimming preserve order but can close gaps between marks.
fn push_range(ranges: &mut Vec<Range<usize>>, range: Range<usize>) {
    if range.is_empty() {
        return;
    }
    if let Some(last) = ranges.last_mut().filter(|last| last.end == range.start) {
        last.end = range.end;
    } else {
        ranges.push(range);
    }
}
