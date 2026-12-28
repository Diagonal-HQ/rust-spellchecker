//! Finds the lines that can hold a finding without allocating.
//!
//! A finding always comes from a letter run whose camelCase parts are not all accepted. The
//! full line scan only removes candidates after that, for URLs, hex, escapes, and so on. So a
//! line whose parts are all short or in the dictionary has no findings, and only the other
//! lines need the full scan.

use crate::{DIRECTIVE_PREFIX, Dictionary};

/// Parts shorter than this are never reported.
const SHORTEST_REPORTED: usize = 4;
/// Longer runs go to the full scan.
const LONGEST_RUN: usize = 64;

pub enum Next {
    /// The full scan must check the line that contains this byte.
    Suspect(usize),
    /// A `spellcheck:` directive ends here, so lines depend on each other.
    Directive,
    End,
}

/// Returns the first position at or after `from` that the full scan must look at.
pub fn next(content: &str, from: usize, dictionary: &Dictionary) -> Next {
    let bytes = content.as_bytes();
    let mut index = from;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte.is_ascii_alphabetic() {
            let end = run_end(bytes, index);
            if bytes.get(end) == Some(&b':') && ends_with_directive(&bytes[..=end]) {
                return Next::Directive;
            }
            if end - index >= SHORTEST_REPORTED && !run_is_clean(bytes, index, end, dictionary) {
                match quoted_word_end(bytes, index, end, dictionary) {
                    Some(word_end) => {
                        index = word_end;
                        continue;
                    }
                    None => return Next::Suspect(index),
                }
            }
            index = end;
        } else if byte.is_ascii() {
            index += 1;
        } else {
            let character = content[index..].chars().next().expect("a char boundary");
            if character.is_alphabetic() {
                return Next::Suspect(index);
            }
            index += character.len_utf8();
        }
    }
    Next::End
}

fn run_end(bytes: &[u8], start: usize) -> usize {
    bytes[start..]
        .iter()
        .position(|byte| !byte.is_ascii_alphabetic())
        .map_or(bytes.len(), |length| start + length)
}

fn ends_with_directive(bytes: &[u8]) -> bool {
    bytes
        .len()
        .checked_sub(DIRECTIVE_PREFIX.len())
        .is_some_and(|start| bytes[start..].eq_ignore_ascii_case(DIRECTIVE_PREFIX.as_bytes()))
}

fn run_is_clean(bytes: &[u8], start: usize, end: usize, dictionary: &Dictionary) -> bool {
    parts_are_accepted(&bytes[start..end], dictionary)
        || is_known(&bytes[start..end], dictionary)
        // The full scan drops the letter of an escape such as `\n` when the rest is accepted.
        || (start > 0
            && bytes[start - 1] == b'\\'
            && b"anrvtbfgANRVTBFG".contains(&bytes[start])
            && parts_are_accepted(&bytes[start + 1..end], dictionary))
}

/// Accepts a word such as `couldn't` as a whole and returns where it ends.
fn quoted_word_end(
    bytes: &[u8],
    start: usize,
    end: usize,
    dictionary: &Dictionary,
) -> Option<usize> {
    if bytes.get(end) != Some(&b'\'') || (start > 0 && bytes[start - 1] == b'\'') {
        return None;
    }
    let word_end = run_end(bytes, end + 1);
    let is_whole = word_end > end + 1
        && bytes
            .get(word_end)
            .is_none_or(|byte| byte.is_ascii() && *byte != b'\'');
    (is_whole && is_known(&bytes[start..word_end], dictionary)).then_some(word_end)
}

fn parts_are_accepted(run: &[u8], dictionary: &Dictionary) -> bool {
    let mut start = 0;
    for index in 1..run.len() {
        let starts_part = run[index].is_ascii_uppercase()
            && (run[index - 1].is_ascii_lowercase()
                || run.get(index + 1).is_some_and(u8::is_ascii_lowercase));
        if starts_part {
            if !part_is_accepted(&run[start..index], dictionary) {
                return false;
            }
            start = index;
        }
    }
    part_is_accepted(&run[start..], dictionary)
}

fn part_is_accepted(part: &[u8], dictionary: &Dictionary) -> bool {
    part.len() < SHORTEST_REPORTED || is_known(part, dictionary)
}

fn is_known(word: &[u8], dictionary: &Dictionary) -> bool {
    let mut buffer = [0u8; LONGEST_RUN];
    let Some(lowercase) = buffer.get_mut(..word.len()) else {
        return false;
    };
    for (target, byte) in lowercase.iter_mut().zip(word) {
        *target = byte.to_ascii_lowercase();
    }
    dictionary.contains_bytes(lowercase)
}
