//! This module implements the functionality of UAST-IO and IAST to देवनागरी

use crate::utils::split_line_and_convert;

/// UAST-IO delimits escape keys with a slash on each side.
const ESCAPE_DELIMITER: char = '/';
/// Suppresses the inherent vowel of a consonant.
const HALANTA: char = '्';

/// Widths count decoded characters, including the current character.
const SINGLE: usize = 1;
/// A diphthong or aspirated consonant also consumes the lookahead.
const DIGRAPH: usize = 2;

/// Sorted UAST-IO escape keys and their decoded letters, signs and Vedic accents.
static UNICODE_MAP: &[(&str, char)] = &[
    ("'", '॑'),
    ("''", '᳚'),
    ("-", '॒'),
    (".", '॰'),
    ("0", '꣠'),
    ("1", '꣡'),
    ("2", '꣢'),
    ("3", '꣣'),
    ("4", '꣤'),
    ("5", '꣥'),
    ("6", '꣦'),
    ("7", '꣧'),
    ("8", '꣨'),
    ("9", '꣩'),
    ("a", 'ā'),
    ("au", 'ã'),
    ("cv", 'ꣳ'),
    ("d", 'ḍ'),
    ("h", 'ḥ'),
    ("i", 'ī'),
    ("l", 'ḷ'),
    ("ll", 'ḻ'),
    ("lu", 'ḹ'),
    ("m", 'ṃ'),
    ("n", 'ñ'),
    ("nl", 'ṇ'),
    ("nu", 'ṅ'),
    ("om", 'ॐ'),
    ("r", 'ṛ'),
    ("ru", 'ṝ'),
    ("sl", 'ṣ'),
    ("su", 'ś'),
    ("t", 'ṭ'),
    ("u", 'ū'),
];

fn unicode_map_binary_search(c: &str) -> Option<char> {
    UNICODE_MAP
        .binary_search_by_key(&c, |x| x.0)
        .ok()
        .map(|i| UNICODE_MAP[i].1)
}

// An unterminated escape consumes the rest of the word as its key.
#[cold]
fn escape(chars: &mut std::str::Chars<'_>) -> Option<char> {
    let rest = chars.as_str();
    let (key, tail) = rest.split_once(ESCAPE_DELIMITER).unwrap_or((rest, ""));
    *chars = tail.chars();
    unicode_map_binary_search(key)
}

fn decode(word: &str) -> impl Iterator<Item = char> + '_ {
    let mut chars = word.chars();
    std::iter::from_fn(move || loop {
        let c = chars.next()?;
        if c != ESCAPE_DELIMITER {
            return Some(c);
        }
        if let Some(mapped) = escape(&mut chars) {
            return Some(mapped);
        }
    })
}

// Return the independent vowel, optional dependent sign and decoded width.
fn vowel(c: char, next: Option<char>) -> Option<(char, Option<char>, usize)> {
    Some(match (c, next) {
        ('a', Some('i')) => ('ऐ', Some('ै'), DIGRAPH),
        ('a', Some('u')) => ('औ', Some('ौ'), DIGRAPH),
        ('a', _) => ('अ', None, SINGLE),
        ('e', _) => ('ए', Some('े'), SINGLE),
        ('i', _) => ('इ', Some('ि'), SINGLE),
        ('o', _) => ('ओ', Some('ो'), SINGLE),
        ('u', _) => ('उ', Some('ु'), SINGLE),
        ('ā', _) => ('आ', Some('ा'), SINGLE),
        ('ī', _) => ('ई', Some('ी'), SINGLE),
        ('ū', _) => ('ऊ', Some('ू'), SINGLE),
        ('ḷ', _) => ('ऌ', Some('ॢ'), SINGLE),
        ('ḹ', _) => ('ॡ', Some('ॣ'), SINGLE),
        ('ṛ', _) => ('ऋ', Some('ृ'), SINGLE),
        ('ṝ', _) => ('ॠ', Some('ॄ'), SINGLE),
        _ => return None,
    })
}

// Match aspirates before their single-letter forms so the following h is consumed.
fn consonant(c: char, next: Option<char>) -> Option<(char, usize)> {
    Some(match (c, next) {
        ('b', Some('h')) => ('भ', DIGRAPH),
        ('c', Some('h')) => ('छ', DIGRAPH),
        ('d', Some('h')) => ('ध', DIGRAPH),
        ('g', Some('h')) => ('घ', DIGRAPH),
        ('j', Some('h')) => ('झ', DIGRAPH),
        ('k', Some('h')) => ('ख', DIGRAPH),
        ('p', Some('h')) => ('फ', DIGRAPH),
        ('t', Some('h')) => ('थ', DIGRAPH),
        ('ḍ', Some('h')) => ('ढ', DIGRAPH),
        ('ṭ', Some('h')) => ('ठ', DIGRAPH),
        ('b', _) => ('ब', SINGLE),
        ('c', _) => ('च', SINGLE),
        ('d', _) => ('द', SINGLE),
        ('g', _) => ('ग', SINGLE),
        ('h', _) => ('ह', SINGLE),
        ('j', _) => ('ज', SINGLE),
        ('k', _) => ('क', SINGLE),
        ('l', _) => ('ल', SINGLE),
        ('m', _) => ('म', SINGLE),
        ('n', _) => ('न', SINGLE),
        ('p', _) => ('प', SINGLE),
        ('r', _) => ('र', SINGLE),
        ('s', _) => ('स', SINGLE),
        ('t', _) => ('त', SINGLE),
        ('v', _) => ('व', SINGLE),
        ('y', _) => ('य', SINGLE),
        ('ñ', _) => ('ञ', SINGLE),
        ('ś', _) => ('श', SINGLE),
        ('ḍ', _) => ('ड', SINGLE),
        ('ḻ', _) => ('ळ', SINGLE),
        ('ṅ', _) => ('ङ', SINGLE),
        ('ṇ', _) => ('ण', SINGLE),
        ('ṣ', _) => ('ष', SINGLE),
        ('ṭ', _) => ('ट', SINGLE),
        _ => return None,
    })
}

// This fast path includes only letters unchanged by lowercasing, digits and UAST punctuation.
fn common_lowercase(c: char) -> bool {
    matches!(c, 'a'..='z' | '0'..='9' | '.' | ESCAPE_DELIMITER | '-' | '\'')
        || matches!(c, 'ā' | 'ī' | 'ū' | 'ṛ' | 'ṝ' | 'ḷ' | 'ḹ' | 'ṃ' | 'ḥ' | 'ã')
        || matches!(c, 'ṅ' | 'ñ' | 'ṭ' | 'ḍ' | 'ṇ' | 'ś' | 'ṣ' | 'ḻ')
}

fn convertor(word: &str, out: &mut String) {
    // Borrow common lowercase input. Fall back to full Unicode lowercasing
    // for everything else, including expanding mappings such as İ.
    let lower;
    let text = if word.chars().all(common_lowercase) {
        word
    } else {
        lower = word.to_lowercase();
        &lower
    };
    let mut chars = decode(text).peekable();
    // Only the first decoded character can take an independent vowel.
    // A pending consonant needs a halanta unless the next character is a vowel.
    let mut initial = true;
    let mut pending = false;
    while let Some(c) = chars.next() {
        let next = chars.peek().copied();
        if let Some((letter, sign, width)) = vowel(c, next) {
            if initial {
                out.push(letter);
            } else {
                out.extend(sign);
            }
            if width == DIGRAPH {
                chars.next();
            }
            pending = false;
            initial = false;
            continue;
        }
        initial = false;
        if pending {
            out.push(HALANTA);
        }
        if let Some((letter, width)) = consonant(c, next) {
            out.push(letter);
            if width == DIGRAPH {
                chars.next();
            }
            pending = true;
            continue;
        }
        pending = false;
        match c {
            // Preserve om, abbreviation marks and Vedic accents, including the ten Vedic digits.
            'ॐ' | '॰' | '॑' | '॒' | '᳚' | '꣠'..='꣩' | 'ꣳ' => out.push(c),
            // Two periods form a double daṇḍa. A single period forms a daṇḍa.
            '.' if next == Some('.') => {
                out.push('॥');
                chars.next();
            }
            // Avagraha, high spacing dot, nasalization, visarga and anusvāra.
            '\'' => out.push('ऽ'),
            '-' => out.push('ॱ'),
            '.' => out.push('।'),
            'ã' => out.push('ँ'),
            'ḥ' => out.push('ः'),
            'ṃ' => out.push('ं'),
            // Unescaped ASCII digits map to ordinary Devanāgarī digits.
            '0' => out.push('०'),
            '1' => out.push('१'),
            '2' => out.push('२'),
            '3' => out.push('३'),
            '4' => out.push('४'),
            '5' => out.push('५'),
            '6' => out.push('६'),
            '7' => out.push('७'),
            '8' => out.push('८'),
            '9' => out.push('९'),
            _ => {}
        }
    }
    if pending {
        out.push(HALANTA);
    }
}

/// This function can accept both UAST-IO and IAST and returns देवनागरी.
///
/// ```
/// use uast::uast_to_devanāgarī;
///
/// let s =
///     "/om/ bhūrbhuvaḥ svaḥ tatsaviturvareṇyaṃ bhargo devasya dhīmahi. dhiyo yo naḥ pracodayāt..";
/// assert_eq!(
///     "ॐ भूर्भुवः स्वः तत्सवितुर्वरेण्यं भर्गो देवस्य धीमहि। धियो यो नः प्रचोदयात्॥",
///     uast_to_devanāgarī(&s)
/// );
/// ```
pub fn uast_to_devanāgarī(line: &str) -> String {
    split_line_and_convert(convertor, line)
}

#[cfg(test)]
mod invariants {
    use super::*;

    #[test]
    fn tables_are_strictly_sorted() {
        assert!(crate::utils::keys_strictly_increasing(UNICODE_MAP));
    }

    #[test]
    fn escape_search_finds_every_entry() {
        for &(k, v) in UNICODE_MAP {
            assert_eq!(
                unicode_map_binary_search(k),
                Some(v),
                "UNICODE_MAP key {k:?}"
            );
        }
        assert_eq!(unicode_map_binary_search(""), None);
        assert_eq!(unicode_map_binary_search("zz"), None);
    }

    #[test]
    fn aspirated_consonants_exist() {
        for c in "bcdgjkptḍṭ".chars() {
            assert_eq!(consonant(c, Some('h')).unwrap().1, DIGRAPH);
        }
    }

    #[test]
    fn diphthongs_are_vowels_and_vowel_signs() {
        for c in ['i', 'u'] {
            assert!(matches!(vowel('a', Some(c)), Some((_, Some(_), DIGRAPH))));
        }
    }

    #[test]
    fn single_char_vowels_other_than_a_are_vowel_signs() {
        for c in "eiouāīūḷḹṛṝ".chars() {
            assert!(matches!(vowel(c, None), Some((_, Some(_), SINGLE))));
        }
    }
}
