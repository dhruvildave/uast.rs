//! Tests

#[test]
fn test_uast_to_devanāgarī() {
    use crate::uast_to_devanāgarī;

    let arr = vec![
        (
            "ma/nu/gala/m/ bhagav/a/nvi/sl//nl/urma/nu/gala/m/ garu/d/adhvaja/h/. ma/nu/gala/m/ pu/nl//d/ar/i/k/a/k/sl/o ma/nu/gal/a/yatana/m/ hari/h/..ga/./ pu/./ 2.47.48..",
            "मङ्गलं भगवान्विष्णुर्मङ्गलं गरुडध्वजः। मङ्गलं पुण्डरीकाक्षो मङ्गलायतनं हरिः॥ग॰ पु॰ २।४७।४८॥",
        ),
        (
            "/om/ bhūrbhuvaḥ svaḥ tatsa/'/vi/-/turvareṇyaṃ bhargo/'/ de/-/vasya/'/ dhīmahi. dhiyo/-/ yo naḥ/'/ praco/-/dayā/'/t..",
            "ॐ भूर्भुवः स्वः तत्स॑वि॒तुर्वरेण्यं भर्गो॑ दे॒वस्य॑ धीमहि। धियो॒ यो नः॑ प्रचो॒दया॑त्॥",
        ),
        (
            "agnimīḻe purohitaṃ yajñasya devamṛtvijam. hotāraṃ ratnadhātamam.. agniḥ pūrvebhirṛṣibhirīḍyo nūtanairūta. sa devāã eha vakṣati.. agninā rayimaśnavatpoṣameva divedive. yaśasaṃ vīravattamam.. agne yaṃ yajñamadhvaraṃ viśvataḥ paribhūrasi. sa iddeveṣu gacchati.. agnirhotā kavikratuḥ satyaścitraśravastamaḥ. devo devebhirā gamat.. yadaṅga dāśuṣe tvamagne bhadraṃ kariṣyasi. tavettatsatyamaṅgiraḥ.. upa tvāgne divedive doṣāvastardhiyā vayam. namo bharanta emasi.. rājantamadhvarāṇāṃ gopāmṛtasya dīdivim. vardhamānaṃ sve dame.. sa naḥ piteva sūnave'gne sūpāyano bhava. sacasvā naḥ svastaye..",
            "अग्निमीळे पुरोहितं यज्ञस्य देवमृत्विजम्। होतारं रत्नधातमम्॥ अग्निः पूर्वेभिरृषिभिरीड्यो नूतनैरूत। स देवाँ एह वक्षति॥ अग्निना रयिमश्नवत्पोषमेव दिवेदिवे। यशसं वीरवत्तमम्॥ अग्ने यं यज्ञमध्वरं विश्वतः परिभूरसि। स इद्देवेषु गच्छति॥ अग्निर्होता कविक्रतुः सत्यश्चित्रश्रवस्तमः। देवो देवेभिरा गमत्॥ यदङ्ग दाशुषे त्वमग्ने भद्रं करिष्यसि। तवेत्तत्सत्यमङ्गिरः॥ उप त्वाग्ने दिवेदिवे दोषावस्तर्धिया वयम्। नमो भरन्त एमसि॥ राजन्तमध्वराणां गोपामृतस्य दीदिविम्। वर्धमानं स्वे दमे॥ स नः पितेव सूनवेऽग्ने सूपायनो भव। सचस्वा नः स्वस्तये॥",
        ),
        ("ai", "ऐ"),
        ("/x/", ""),
        ("x", ""),
        ("k/a", "का"),
    ];

    for (k, v) in arr {
        assert_eq!(uast_to_devanāgarī(k), v);
    }
}

#[test]
fn test_devanāgarī_to_iast() {
    use crate::devanāgarī_to_iast;

    let arr = vec![
        (
            "मङ्गलं भगवान्विष्णुर्मङ्गलं गरुडध्वजः। मङ्गलं पुण्डरीकाक्षो मङ्गलायतनं हरिः॥",
            "maṅgalaṃ bhagavānviṣṇurmaṅgalaṃ garuḍadhvajaḥ. maṅgalaṃ puṇḍarīkākṣo maṅgalāyatanaṃ hariḥ..",
        ),
        (
            "ॐ भूर्भुवः स्वः तत्सवितुर्वरेण्यं भर्गो देवस्य धीमहि। धियो यो नः प्रचोदयात्॥",
            "ॐ bhūrbhuvaḥ svaḥ tatsaviturvareṇyaṃ bhargo devasya dhīmahi. dhiyo yo naḥ pracodayāt..",
        ),
        (
            "अग्निमीळे पुरोहितं यज्ञस्य देवमृत्विजम्। होतारं रत्नधातमम्॥ अग्निः पूर्वेभिरृषिभिरीड्यो नूतनैरूत। स देवाँ एह वक्षति॥ अग्निना रयिमश्नवत्पोषमेव दिवेदिवे। यशसं वीरवत्तमम्॥ अग्ने यं यज्ञमध्वरं विश्वतः परिभूरसि। स इद्देवेषु गच्छति॥ अग्निर्होता कविक्रतुः सत्यश्चित्रश्रवस्तमः। देवो देवेभिरा गमत्॥ यदङ्ग दाशुषे त्वमग्ने भद्रं करिष्यसि। तवेत्तत्सत्यमङ्गिरः॥ उप त्वाग्ने दिवेदिवे दोषावस्तर्धिया वयम्। नमो भरन्त एमसि॥ राजन्तमध्वराणां गोपामृतस्य दीदिविम्। वर्धमानं स्वे दमे॥ स नः पितेव सूनवेऽग्ने सूपायनो भव। सचस्वा नः स्वस्तये॥",
            "agnimīḻe purohitaṃ yajñasya devamṛtvijam. hotāraṃ ratnadhātamam.. agniḥ pūrvebhirṛṣibhirīḍyo nūtanairūta. sa devāã eha vakṣati.. agninā rayimaśnavatpoṣameva divedive. yaśasaṃ vīravattamam.. agne yaṃ yajñamadhvaraṃ viśvataḥ paribhūrasi. sa iddeveṣu gacchati.. agnirhotā kavikratuḥ satyaścitraśravastamaḥ. devo devebhirā gamat.. yadaṅga dāśuṣe tvamagne bhadraṃ kariṣyasi. tavettatsatyamaṅgiraḥ.. upa tvāgne divedive doṣāvastardhiyā vayam. namo bharanta emasi.. rājantamadhvarāṇāṃ gopāmṛtasya dīdivim. vardhamānaṃ sve dame.. sa naḥ piteva sūnave'gne sūpāyano bhava. sacasvā naḥ svastaye..",
        ),
        ("ક્", ""),
        ("कँ", "kaã"),
    ];

    for (k, v) in arr {
        assert_eq!(devanāgarī_to_iast(k), v);
    }
}

#[test]
fn test_devanāgarī_to_gujarātī() {
    use crate::devanāgarī_to_gujarātī;

    let arr = vec![
        (
            "मङ्गलं भगवान्विष्णुर्मङ्गलं गरुडध्वजः। मङ्गलं पुण्डरीकाक्षो मङ्गलायतनं हरिः॥",
            "મઙ્ગલં ભગવાન્વિષ્ણુર્મઙ્ગલં ગરુડધ્વજઃ। મઙ્ગલં પુણ્ડરીકાક્ષો મઙ્ગલાયતનં હરિઃ॥",
        ),
        (
            "ॐ भूर्भुवः स्वः तत्सवितुर्वरेण्यं भर्गो देवस्य धीमहि। धियो यो नः प्रचोदयात्॥",
            "ૐ ભૂર્ભુવઃ સ્વઃ તત્સવિતુર્વરેણ્યં ભર્ગો દેવસ્ય ધીમહિ। ધિયો યો નઃ પ્રચોદયાત્॥",
        ),
        (
            "अग्निमीळे पुरोहितं यज्ञस्य देवमृत्विजम्। होतारं रत्नधातमम्॥ अग्निः पूर्वेभिरृषिभिरीड्यो नूतनैरूत। स देवाँ एह वक्षति॥ अग्निना रयिमश्नवत्पोषमेव दिवेदिवे। यशसं वीरवत्तमम्॥ अग्ने यं यज्ञमध्वरं विश्वतः परिभूरसि। स इद्देवेषु गच्छति॥ अग्निर्होता कविक्रतुः सत्यश्चित्रश्रवस्तमः। देवो देवेभिरा गमत्॥ यदङ्ग दाशुषे त्वमग्ने भद्रं करिष्यसि। तवेत्तत्सत्यमङ्गिरः॥ उप त्वाग्ने दिवेदिवे दोषावस्तर्धिया वयम्। नमो भरन्त एमसि॥ राजन्तमध्वराणां गोपामृतस्य दीदिविम्। वर्धमानं स्वे दमे॥ स नः पितेव सूनवेऽग्ने सूपायनो भव। सचस्वा नः स्वस्तये॥",
            "અગ્નિમીળે પુરોહિતં યજ્ઞસ્ય દેવમૃત્વિજમ્। હોતારં રત્નધાતમમ્॥ અગ્નિઃ પૂર્વેભિરૃષિભિરીડ્યો નૂતનૈરૂત। સ દેવાઁ એહ વક્ષતિ॥ અગ્નિના રયિમશ્નવત્પોષમેવ દિવેદિવે। યશસં વીરવત્તમમ્॥ અગ્ને યં યજ્ઞમધ્વરં વિશ્વતઃ પરિભૂરસિ। સ ઇદ્દેવેષુ ગચ્છતિ॥ અગ્નિર્હોતા કવિક્રતુઃ સત્યશ્ચિત્રશ્રવસ્તમઃ। દેવો દેવેભિરા ગમત્॥ યદઙ્ગ દાશુષે ત્વમગ્ને ભદ્રં કરિષ્યસિ। તવેત્તત્સત્યમઙ્ગિરઃ॥ ઉપ ત્વાગ્ને દિવેદિવે દોષાવસ્તર્ધિયા વયમ્। નમો ભરન્ત એમસિ॥ રાજન્તમધ્વરાણાં ગોપામૃતસ્ય દીદિવિમ્। વર્ધમાનં સ્વે દમે॥ સ નઃ પિતેવ સૂનવેઽગ્ને સૂપાયનો ભવ। સચસ્વા નઃ સ્વસ્તયે॥",
        ),
        // U+0931 (ऱ) is unmapped between र and ल. Both daṇḍas remain unchanged.
        ("रऱल।॥", "રલ।॥"),
        ("મઙ્ગલં", ""),
    ];

    for (k, v) in arr {
        assert_eq!(devanāgarī_to_gujarātī(k), v);
    }
}

#[test]
fn test_slp_to_iast() {
    use crate::slp_to_iast;

    let arr = vec![
        (
            "maNgalaM BagavAnvizRurmaNgalaM garuqaDvajaH. maNgalaM puRqarIkAkzo maNgalAyatanaM hariH..",
            "maṅgalaṃ bhagavānviṣṇurmaṅgalaṃ garuḍadhvajaḥ. maṅgalaṃ puṇḍarīkākṣo maṅgalāyatanaṃ hariḥ..",
        ),
        (
            "om BUrBuvaH svaH tatsaviturvareRyaM Bargo devasya DImahi. Diyo yo naH pracodayAt..",
            "om bhūrbhuvaḥ svaḥ tatsaviturvareṇyaṃ bhargo devasya dhīmahi. dhiyo yo naḥ pracodayāt..",
        ),
        (
            "agnimILe purohitaM yajYasya devamftvijam. hotAraM ratnaDAtamam.. agniH pUrveBirfziBirIqyo nUtanErUta. sa devA~ eha vakzati.. agninA rayimaSnavatpozameva divedive. yaSasaM vIravattamam.. agne yaM yajYamaDvaraM viSvataH pariBUrasi. sa iddevezu gacCati.. agnirhotA kavikratuH satyaScitraSravastamaH. devo deveBirA gamat.. yadaNga dASuze tvamagne BadraM karizyasi. tavettatsatyamaNgiraH.. upa tvAgne divedive dozAvastarDiyA vayam. namo Baranta emasi.. rAjantamaDvarARAM gopAmftasya dIdivim. varDamAnaM sve dame.. sa naH piteva sUnave'gne sUpAyano Bava. sacasvA naH svastaye..",
            "agnimīḻe purohitaṃ yajñasya devamṛtvijam. hotāraṃ ratnadhātamam.. agniḥ pūrvebhirṛṣibhirīḍyo nūtanairūta. sa devāã eha vakṣati.. agninā rayimaśnavatpoṣameva divedive. yaśasaṃ vīravattamam.. agne yaṃ yajñamadhvaraṃ viśvataḥ paribhūrasi. sa iddeveṣu gacchati.. agnirhotā kavikratuḥ satyaścitraśravastamaḥ. devo devebhirā gamat.. yadaṅga dāśuṣe tvamagne bhadraṃ kariṣyasi. tavettatsatyamaṅgiraḥ.. upa tvāgne divedive doṣāvastardhiyā vayam. namo bharanta emasi.. rājantamadhvarāṇāṃ gopāmṛtasya dīdivim. vardhamānaṃ sve dame.. sa naḥ piteva sūnave'gne sūpāyano bhava. sacasvā naḥ svastaye..",
        ),
        ("મઙ્ગલં", ""),
    ];

    for (k, v) in arr {
        assert_eq!(slp_to_iast(k), v);
    }
}

/// All four public converters, for property-style tests.
fn converters() -> [(&'static str, fn(&str) -> String); 4] {
    [
        ("uast_to_devanāgarī", crate::uast_to_devanāgarī),
        ("devanāgarī_to_iast", crate::devanāgarī_to_iast),
        ("devanāgarī_to_gujarātī", crate::devanāgarī_to_gujarātī),
        ("slp_to_iast", crate::slp_to_iast),
    ]
}

/// The converters emit only table characters and spaces: never control, format, or markup
/// characters. See "Output" in the crate docs.
fn output_is_in_alphabet(out: &str) -> bool {
    out.chars().all(|c| {
        !c.is_control()
            && !matches!(
                c,
                '\u{200B}'..='\u{200F}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2060}'..='\u{2069}'
                    | '\u{FEFF}'
                    | '\u{FFFD}'
                    | '<'
                    | '>'
                    | '&'
                    | '"'
                    | '`'
                    | '\\'
                    | '/'
            )
    })
}

/// Runs every converter on `input` and checks that the output stays in the documented alphabet.
fn check_all_converters(input: &str) {
    for (name, f) in converters() {
        let out = f(input);
        assert!(
            output_is_in_alphabet(&out),
            "{name}({input:?}) produced {out:?}"
        );
    }
}

/// Inputs that exercise empty words, the `/.../` escape syntax, case folding, missing
/// normalization, and characters every converter drops.
const EDGE_CASES: &[&str] = &[
    "",
    " ",
    "\n",
    "/",
    "//",
    "///",
    "/om",
    "/om/",
    "a/",
    "/a",
    "'i",
    ".",
    "..",
    "...",
    "h",
    "kh",
    "ai",
    "au",
    "aia",
    "KA",
    "\u{212A}a",        // KELVIN SIGN lowercases to 'k'
    "a\u{0304}",        // decomposed ā
    "k\u{200D}a",       // ZERO WIDTH JOINER
    "\u{FEFF}k",        // BYTE ORDER MARK
    "\u{0915}\u{094D}", // क्
    "\u{0915}\u{093F}", // कि
    "\u{0950}",         // ॐ
    "\u{0902}",         // ं
    "\u{094D}",         // ्
    "\u{1F600}",        // emoji
    "\u{0000}",         // NUL
    "\u{001B}[31m",     // terminal escape sequence
    "<script>&\"'`\\</script>",
];

#[test]
fn edge_cases_do_not_panic_and_stay_in_the_output_alphabet() {
    for input in EDGE_CASES {
        check_all_converters(input);
    }
}

#[test]
fn short_strings_over_a_mixed_alphabet_do_not_panic() {
    // Every string of up to three characters drawn from table keys, escape syntax, case-folding
    // and normalization edge cases, and characters that every converter drops.
    const ALPHABET: &[char] = &[
        'a', 'i', 'u', 'h', 'k', 'd', 'o', 'm', 'l', 'n', 's', 'A', 'B', 'K', '/', '.', '\'', '-',
        '~', '0', '\u{1E0D}', // ḍ
        '\u{212A}', // KELVIN SIGN
        '\u{0304}', // COMBINING MACRON
        '\u{200D}', // ZERO WIDTH JOINER
        '\u{0951}', // Vedic udātta accent
        '\u{0950}', // ॐ
        '\u{0915}', // क
        '\u{094D}', // ्
        '\u{093F}', // ि
        '\u{0902}', // ं
        '\u{0964}', // ।
        '\u{0970}', // ॰
    ];

    let options: Vec<Option<char>> = std::iter::once(None)
        .chain(ALPHABET.iter().copied().map(Some))
        .collect();

    for &a in &options {
        for &b in &options {
            for &c in &options {
                let word: String = [a, b, c].into_iter().flatten().collect();
                check_all_converters(&word);
            }
        }
    }
}

#[test]
fn uast_distinguishes_plain_and_aspirated_retroflex_stops() {
    // A final consonant takes a halanta. A following vowel replaces it.
    assert_eq!(
        crate::uast_to_devanāgarī("ṭ ṭa ṭi ṭh ṭha ṭhi"),
        "ट् ट टि ठ् ठ ठि"
    );
}

#[test]
fn uast_distinguishes_decimal_digits_from_vedic_accents() {
    use crate::uast_to_devanāgarī as convert;

    assert_eq!(convert("0123456789"), "०१२३४५६७८९");
    assert_eq!(convert("/0//1//2//3//4//5//6//7//8//9/"), "꣠꣡꣢꣣꣤꣥꣦꣧꣨꣩");
}

#[test]
fn uast_escape_edge_cases() {
    use crate::uast_to_devanāgarī as f;

    assert_eq!(f(""), "");
    assert_eq!(f("/"), "");
    assert_eq!(f("//"), "");
    // An unterminated escape still decodes.
    assert_eq!(f("/om"), "\u{0950}"); // ॐ
    // An apostrophe becomes avagraha, and the following vowel becomes a dependent sign.
    assert_eq!(f("'i"), "\u{093D}\u{093F}"); // ऽि
}

#[test]
fn uast_lowercases_and_does_not_normalize() {
    use crate::uast_to_devanāgarī as f;

    assert_eq!(f("R/A/MA"), f("r/a/ma"));
    // KELVIN SIGN (U+212A) lowercases to ASCII 'k'.
    assert_eq!(f("\u{212A}a"), f("ka"));
    // No normalization: a decomposed ā (a + U+0304) loses its combining mark.
    assert_eq!(f("a\u{0304}"), f("a"));
    assert_ne!(f("a\u{0304}"), f("\u{0101}"));
}

#[test]
fn word_boundaries_and_lookahead() {
    assert_eq!(crate::uast_to_devanāgarī(" k/x/h  🪷  a "), "ख्  अ");
    assert_eq!(crate::uast_to_devanāgarī("İ kİ ā ā"), "इ कि अ आ");
    assert_eq!(
        crate::devanāgarī_to_iast("क् कक कॐ क🪷ि कं कः"),
        "k kaka kॐ k kaṃ kaḥ"
    );
    assert_eq!(crate::devanāgarī_to_gujarātī("कऄ।॥०"), "ક।॥૦");
    assert_eq!(crate::slp_to_iast("K 🪷 k"), "kh  k");
}

#[test]
fn whitespace_preserves_unmapped_words_and_resets_syllables() {
    // An unmapped word still creates a boundary, even at either end of the line.
    let input = "  🪷\tक\u{2003}\n🪷  अ\r\n🪷 ";
    assert_eq!(crate::devanāgarī_to_iast(input), " ka  a ");
    assert_eq!(crate::devanāgarī_to_gujarātī(input), " ક  અ ");
    assert_eq!(
        crate::slp_to_iast("  🪷\tK\u{2003}\n🪷  A\r\n🪷 "),
        " kh  ā "
    );
    // A sign after whitespace cannot attach to the preceding consonant.
    assert_eq!(crate::devanāgarī_to_iast("क  ि क्\tक"), "ka  k ka");
}

#[test]
fn iast_long_passages_and_dense_consonants() {
    // Exercise both compact output and output that outgrows the estimate.
    // Use an odd count and cross the large-input threshold in both cases.
    const REPEATS: usize = 44_001;
    assert_eq!(
        crate::devanāgarī_to_iast(&"क्".repeat(REPEATS)),
        "k".repeat(REPEATS)
    );
    assert_eq!(
        crate::devanāgarī_to_iast(&"भ".repeat(REPEATS)),
        "bha".repeat(REPEATS)
    );
}
