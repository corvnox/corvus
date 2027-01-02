// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded fuzzy subsequence matching with stable scoring and highlight positions.

/// Fuzzy match result: score and matched character indices in the haystack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FuzzyMatch {
    /// Higher is a better match; never negative.
    pub score: i32,
    /// Character indices in the target that matched the query.
    pub positions: Vec<usize>,
}

const MAX_QUERY_CHARS: usize = 64;

/// Returns a fuzzy match when `query` is a subsequence of `text`.
#[must_use]
pub fn fuzzy_match(query: &str, text: &str) -> Option<FuzzyMatch> {
    let needle: Vec<char> = query.chars().map(|c| c.to_ascii_lowercase()).collect();
    if needle.is_empty() {
        return Some(FuzzyMatch {
            score: 0,
            positions: Vec::new(),
        });
    }
    if needle.len() > MAX_QUERY_CHARS {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let lower: Vec<char> = chars.iter().map(|c| c.to_ascii_lowercase()).collect();
    let mut positions = Vec::with_capacity(needle.len());
    let mut score = 0_i32;
    let mut qi = 0usize;
    let mut last: Option<usize> = None;
    for (index, ch) in lower.iter().enumerate() {
        if qi >= needle.len() {
            break;
        }
        if *ch != needle[qi] {
            continue;
        }
        score += 10;
        if let Some(prev) = last {
            if prev + 1 == index {
                score += 16;
            } else {
                score -= ((index - prev - 1).min(12)) as i32;
            }
        } else {
            score -= (index.min(12)) as i32;
        }
        if is_boundary(&chars, index) {
            score += 12;
        }
        if index > 0 && chars[index].is_uppercase() && chars[index - 1].is_lowercase() {
            score += 8;
        }
        positions.push(index);
        last = Some(index);
        qi += 1;
    }
    if qi != needle.len() {
        return None;
    }
    score -= (chars.len() / 4) as i32;
    Some(FuzzyMatch {
        score: score.max(0),
        positions,
    })
}

fn is_boundary(chars: &[char], index: usize) -> bool {
    if index == 0 {
        return true;
    }
    let prev = chars[index - 1];
    prev.is_whitespace() || matches!(prev, '/' | '\\' | '_' | '-' | '.' | ':' | '>')
}
