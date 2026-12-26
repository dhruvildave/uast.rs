//! देवनागरी to ગુજરાતી

use crate::utils::{lookup_table, split_line_and_convert, BLOCK_SIZE, DEVANĀGARĪ_START};

/// Only these Devanāgarī characters map to Gujarātī. Both daṇḍas stay unchanged.
static CHAR_DICT: &[(char, char)] = &[
    ('ँ', 'ઁ'),
    ('ं', 'ં'),
    ('ः', 'ઃ'),
    ('अ', 'અ'),
    ('आ', 'આ'),
    ('इ', 'ઇ'),
    ('ई', 'ઈ'),
    ('उ', 'ઉ'),
    ('ऊ', 'ઊ'),
    ('ऋ', 'ઋ'),
    ('ऌ', 'ઌ'),
    ('ए', 'એ'),
    ('ऐ', 'ઐ'),
    ('ओ', 'ઓ'),
    ('औ', 'ઔ'),
    ('क', 'ક'),
    ('ख', 'ખ'),
    ('ग', 'ગ'),
    ('घ', 'ઘ'),
    ('ङ', 'ઙ'),
    ('च', 'ચ'),
    ('छ', 'છ'),
    ('ज', 'જ'),
    ('झ', 'ઝ'),
    ('ञ', 'ઞ'),
    ('ट', 'ટ'),
    ('ठ', 'ઠ'),
    ('ड', 'ડ'),
    ('ढ', 'ઢ'),
    ('ण', 'ણ'),
    ('त', 'ત'),
    ('थ', 'થ'),
    ('द', 'દ'),
    ('ध', 'ધ'),
    ('न', 'ન'),
    ('प', 'પ'),
    ('फ', 'ફ'),
    ('ब', 'બ'),
    ('भ', 'ભ'),
    ('म', 'મ'),
    ('य', 'ય'),
    ('र', 'ર'),
    ('ल', 'લ'),
    ('ळ', 'ળ'),
    ('व', 'વ'),
    ('श', 'શ'),
    ('ष', 'ષ'),
    ('स', 'સ'),
    ('ह', 'હ'),
    ('ऽ', 'ઽ'),
    ('ा', 'ા'),
    ('ि', 'િ'),
    ('ी', 'ી'),
    ('ु', 'ુ'),
    ('ू', 'ૂ'),
    ('ृ', 'ૃ'),
    ('ॄ', 'ૄ'),
    ('े', 'ે'),
    ('ै', 'ૈ'),
    ('ो', 'ો'),
    ('ौ', 'ૌ'),
    ('्', '્'),
    ('ॐ', 'ૐ'),
    ('ॠ', 'ૠ'),
    ('ॡ', 'ૡ'),
    ('ॢ', 'ૢ'),
    ('ॣ', 'ૣ'),
    ('।', '।'),
    ('॥', '॥'),
    ('०', '૦'),
    ('१', '૧'),
    ('२', '૨'),
    ('३', '૩'),
    ('४', '૪'),
    ('५', '૫'),
    ('६', '૬'),
    ('७', '૭'),
    ('८', '૮'),
    ('९', '૯'),
    ('॰', '૰'),
];

static LOOKUP: [Option<char>; BLOCK_SIZE] = lookup_table(CHAR_DICT, DEVANĀGARĪ_START);

fn get_char(c: char) -> Option<char> {
    LOOKUP
        .get((c as usize).wrapping_sub(DEVANĀGARĪ_START))
        .copied()
        .flatten()
}

fn convertor(dn: &str, out: &mut String) {
    out.extend(dn.chars().filter_map(get_char));
}

/// This function converts देवनागरी to ગુજરાતી.
///
/// ```
/// use uast::devanāgarī_to_gujarātī;
///
/// let s = "ॐ भूर्भुवः स्वः तत्सवितुर्वरेण्यं भर्गो देवस्य धीमहि। धियो यो नः प्रचोदयात्॥";
/// assert_eq!(
///     "ૐ ભૂર્ભુવઃ સ્વઃ તત્સવિતુર્વરેણ્યં ભર્ગો દેવસ્ય ધીમહિ। ધિયો યો નઃ પ્રચોદયાત્॥",
///     devanāgarī_to_gujarātī(&s)
/// );
/// ```
pub fn devanāgarī_to_gujarātī(dn: &str) -> String {
    split_line_and_convert(convertor, dn)
}

#[cfg(test)]
mod invariants {
    use super::*;
    use crate::utils::keys_strictly_increasing;

    #[test]
    fn table_is_strictly_sorted() {
        assert!(keys_strictly_increasing(CHAR_DICT));
    }
}
