//! देवनागरी to IAST

use crate::utils::{lookup_table, push_iast, Words, BLOCK_SIZE, DEVANĀGARĪ_START};

#[derive(Clone, Copy)]
enum Glyph {
    Initial(&'static str),
    Sign(&'static str),
    Consonant(&'static str),
    Misc(&'static str),
    Literal,
}

use Glyph::*;

/// Devanāgarī keys tagged with their glyph role in the IAST state machine.
static CHAR_DICT: &[(char, Glyph)] = &[
    ('ँ', Misc("ã")),
    ('ं', Misc("ṃ")),
    ('ः', Misc("ḥ")),
    ('अ', Initial("a")),
    ('आ', Initial("ā")),
    ('इ', Initial("i")),
    ('ई', Initial("ī")),
    ('उ', Initial("u")),
    ('ऊ', Initial("ū")),
    ('ऋ', Initial("ṛ")),
    ('ऌ', Initial("ḷ")),
    ('ए', Initial("e")),
    ('ऐ', Initial("ai")),
    ('ओ', Initial("o")),
    ('औ', Initial("au")),
    ('क', Consonant("k")),
    ('ख', Consonant("kh")),
    ('ग', Consonant("g")),
    ('घ', Consonant("gh")),
    ('ङ', Consonant("ṅ")),
    ('च', Consonant("c")),
    ('छ', Consonant("ch")),
    ('ज', Consonant("j")),
    ('झ', Consonant("jh")),
    ('ञ', Consonant("ñ")),
    ('ट', Consonant("ṭ")),
    ('ठ', Consonant("ṭh")),
    ('ड', Consonant("ḍ")),
    ('ढ', Consonant("ḍh")),
    ('ण', Consonant("ṇ")),
    ('त', Consonant("t")),
    ('थ', Consonant("th")),
    ('द', Consonant("d")),
    ('ध', Consonant("dh")),
    ('न', Consonant("n")),
    ('प', Consonant("p")),
    ('फ', Consonant("ph")),
    ('ब', Consonant("b")),
    ('भ', Consonant("bh")),
    ('म', Consonant("m")),
    ('य', Consonant("y")),
    ('र', Consonant("r")),
    ('ल', Consonant("l")),
    ('ळ', Consonant("ḻ")),
    ('व', Consonant("v")),
    ('श', Consonant("ś")),
    ('ष', Consonant("ṣ")),
    ('स', Consonant("s")),
    ('ह', Consonant("h")),
    ('ऽ', Misc("'")),
    ('ा', Sign("ā")),
    ('ि', Sign("i")),
    ('ी', Sign("ī")),
    ('ु', Sign("u")),
    ('ू', Sign("ū")),
    ('ृ', Sign("ṛ")),
    ('ॄ', Sign("ṝ")),
    ('े', Sign("e")),
    ('ै', Sign("ai")),
    ('ो', Sign("o")),
    ('ौ', Sign("au")),
    ('ॐ', Literal),
    ('ॠ', Initial("ṝ")),
    ('ॡ', Initial("ḹ")),
    ('ॢ', Sign("ḷ")),
    ('ॣ', Sign("ḹ")),
    ('।', Misc(".")),
    ('॥', Misc("..")),
    ('०', Misc("0")),
    ('१', Misc("1")),
    ('२', Misc("2")),
    ('३', Misc("3")),
    ('४', Misc("4")),
    ('५', Misc("5")),
    ('६', Misc("6")),
    ('७', Misc("7")),
    ('८', Misc("8")),
    ('९', Misc("9")),
    ('॰', Literal),
    ('ॱ', Misc("-")),
];

static GLYPHS: [Option<Glyph>; BLOCK_SIZE] = lookup_table(CHAR_DICT, DEVANĀGARĪ_START);

/// The inherent vowel follows a consonant before another consonant,
/// a miscellaneous sign or the end of the word.
const INHERENT_VOWEL: char = 'a';

/// This function converts देवनागरी to IAST.
///
/// ```
/// use uast::devanāgarī_to_iast;
///
/// let s = "ॐ भूर्भुवः स्वः तत्सवितुर्वरेण्यं भर्गो देवस्य धीमहि। धियो यो नः प्रचोदयात्॥";
/// assert_eq!(
///     "ॐ bhūrbhuvaḥ svaḥ tatsaviturvareṇyaṃ bhargo devasya dhīmahi. dhiyo yo naḥ pracodayāt..",
///     devanāgarī_to_iast(&s)
/// );
/// ```
pub fn devanāgarī_to_iast(dn: &str) -> String {
    // Keep the full reservation for short inputs to avoid reallocating
    // individual words and sentences. Longer passages typically use about
    // half the input bytes after conversion from Devanāgarī to IAST.
    // On smaller inputs, an extra growth step can outweigh the savings.
    const LARGE_INPUT_BYTES: usize = 128 * 1024;
    let capacity = if dn.len() >= LARGE_INPUT_BYTES {
        // Round up so one doubling also covers odd input lengths.
        dn.len().div_ceil(2)
    } else {
        dn.len()
    };
    let mut out = String::with_capacity(capacity);
    let mut words = Words::default();
    // Only Devanāgarī can match. Lowercasing neither changes these characters
    // nor maps any other character into this block. Keep unknowns in the stream:
    // they interrupt a consonant just like a virāma and consume initial position.
    let mut pending = false;
    for c in dn.chars() {
        let glyph = GLYPHS
            .get((c as usize).wrapping_sub(DEVANĀGARĪ_START))
            .copied()
            .flatten();
        if glyph.is_none() && c.is_whitespace() {
            if pending {
                out.push(INHERENT_VOWEL);
                pending = false;
            }
            words.end_word();
            continue;
        }
        let initial = words.start_char(&mut out);
        if pending && matches!(glyph, Some(Consonant(_) | Misc(_))) {
            out.push(INHERENT_VOWEL);
        }
        match glyph {
            // Independent vowels are recognized only at the start of a word.
            Some(Initial(v)) if initial => push_iast(&mut out, v),
            Some(Sign(v)) if pending => push_iast(&mut out, v),
            Some(Consonant(v) | Misc(v)) => push_iast(&mut out, v),
            Some(Literal) => out.push(c),
            _ => {}
        }
        pending = matches!(glyph, Some(Consonant(_)));
    }
    if pending {
        out.push(INHERENT_VOWEL);
    }
    out
}
