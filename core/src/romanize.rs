//! Romanization of lyrics written in other scripts, so a song can be sung along
//! without reading the script.
//!
//! - Japanese: words are segmented with Lindera and its embedded IPADIC
//!   dictionary (behind the `romanize-ja` feature), which gives each word's
//!   reading in katakana; readings become modified Hepburn ("kyou", "tobitatte").
//!   Without the feature, kana is still converted and kanji falls back to the
//!   generic rule below.
//! - Korean: Revised Romanization, syllable by syllable, with consonants carried
//!   into a following silent ㅇ ("음악이" → "eumagi").
//! - Chinese: toneless pinyin, one syllable per character, space-separated.
//! - Everything else that isn't Latin (Cyrillic, Greek, Thai, Arabic...): AnyAscii.
//!
//! Latin text, digits, punctuation and emoji pass through untouched, so mixed
//! lines ("Baby, 愛してる") keep their English as written.
//!
//! The language is judged across a whole song, not per line: a line of kanji
//! alone in a Japanese song is read as Japanese, not as Chinese.

/// Which reading kanji (Han characters) get.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HanAs {
    Japanese,
    Chinese,
}

/// Romanizes each line; `None` where a line has nothing to romanize (it is
/// already Latin, or empty). The result has one entry per input line.
pub fn romanize_lines<S: AsRef<str>>(lines: &[S]) -> Vec<Option<String>> {
    let kana = lines.iter().any(|l| l.as_ref().chars().any(is_kana));
    let han = if kana { HanAs::Japanese } else { HanAs::Chinese };
    lines.iter().map(|l| romanize_with(l.as_ref(), han)).collect()
}

/// Romanizes one line on its own. Prefer [`romanize_lines`] for lyrics, which
/// tells Japanese kanji from Chinese by looking at the whole song.
pub fn romanize(text: &str) -> Option<String> {
    let han = if text.chars().any(is_kana) { HanAs::Japanese } else { HanAs::Chinese };
    romanize_with(text, han)
}

fn romanize_with(text: &str, han: HanAs) -> Option<String> {
    if !text.chars().any(is_foreign) {
        return None;
    }
    let out = if han == HanAs::Japanese && text.chars().any(|c| is_kana(c) || is_han(c)) {
        japanese(text)
    } else {
        generic(text)
    };
    let out = tidy_spaces(&out);
    (!out.is_empty() && out != text).then_some(out)
}

// ── Script tests ────────────────────────────────────────────────────────────

fn is_hiragana(c: char) -> bool {
    ('\u{3041}'..='\u{309F}').contains(&c)
}

fn is_katakana(c: char) -> bool {
    ('\u{30A0}'..='\u{30FF}').contains(&c) || ('\u{31F0}'..='\u{31FF}').contains(&c) || ('\u{FF66}'..='\u{FF9F}').contains(&c)
}

fn is_kana(c: char) -> bool {
    is_hiragana(c) || is_katakana(c)
}

fn is_han(c: char) -> bool {
    matches!(c as u32,
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3134F | 0x3005 | 0x3007)
}

fn is_hangul(c: char) -> bool {
    ('\u{AC00}'..='\u{D7A3}').contains(&c) || ('\u{1100}'..='\u{11FF}').contains(&c) || ('\u{3130}'..='\u{318F}').contains(&c)
}

fn is_latin(c: char) -> bool {
    matches!(c as u32,
        0x0000..=0x024F | 0x1E00..=0x1EFF | 0x2C60..=0x2C7F | 0xA720..=0xA7FF | 0xAB30..=0xAB6F | 0xFB00..=0xFB06)
}

/// CJK punctuation and full-width forms: converted to their ASCII look-alikes.
fn is_cjk_punct(c: char) -> bool {
    matches!(c as u32, 0x3000..=0x303F | 0xFF01..=0xFF65 | 0x30FB)
}

/// A letter of a script other than Latin: what this module romanizes.
fn is_foreign(c: char) -> bool {
    is_kana(c) || is_han(c) || is_hangul(c) || (c.is_alphabetic() && !is_latin(c))
}

/// Combining marks belong to the letter before them (Devanagari vowel signs, Thai tone marks).
fn is_mark(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05C7 | 0x0610..=0x061A | 0x064B..=0x065F
        | 0x0900..=0x0DFF | 0x0E31 | 0x0E34..=0x0E3A | 0x0E47..=0x0E4E | 0x0EB1 | 0x0EB4..=0x0EBC | 0x0EC8..=0x0ECD)
        && !c.is_alphabetic()
}

// ── Generic: Korean, Chinese, and every other non-Latin script ──────────────

fn generic(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if is_hangul(c) {
            let start = i;
            while i < chars.len() && is_hangul(chars[i]) {
                i += 1;
            }
            space_before(&mut out);
            out.push_str(&hangul(&chars[start..i]));
            space_after(&mut out, chars.get(i));
            continue;
        }
        if is_han(c) {
            space_before(&mut out);
            let start = i;
            while i < chars.len() && is_han(chars[i]) {
                if i > start {
                    out.push(' ');
                }
                out.push_str(&any_ascii::any_ascii_char(chars[i]).to_lowercase());
                i += 1;
            }
            space_after(&mut out, chars.get(i));
            continue;
        }
        if is_kana(c) {
            let start = i;
            while i < chars.len() && is_kana(chars[i]) {
                i += 1;
            }
            space_before(&mut out);
            out.push_str(&kana_to_romaji(&chars[start..i].iter().collect::<String>()));
            space_after(&mut out, chars.get(i));
            continue;
        }
        if matches!(c, '「' | '」' | '『' | '』') {
            // Japanese quotation marks (AnyAscii would make them brackets).
            out.push('"');
        } else if is_foreign(c) || is_mark(c) || is_cjk_punct(c) {
            out.push_str(any_ascii::any_ascii_char(c));
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

/// A space before a romanized run, unless one is there already (or the line starts).
fn space_before(out: &mut String) {
    if out.chars().last().is_some_and(|c| c.is_alphanumeric() || ",.!?:;)]}".contains(c)) {
        out.push(' ');
    }
}

fn space_after(out: &mut String, next: Option<&char>) {
    if next.is_some_and(|c| c.is_alphanumeric() && !is_han(*c) && !is_hangul(*c) && !is_kana(*c)) {
        out.push(' ');
    }
}

/// Revised Romanization of a run of Hangul syllables, written as one word.
fn hangul(run: &[char]) -> String {
    const INITIAL: [&str; 19] = ["g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t", "p", "h"];
    const MEDIAL: [&str; 21] = [
        "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo", "we", "wi", "yu", "eu", "ui", "i",
    ];
    // A final consonant at the end of a syllable, and the sound it carries into a
    // following ㅇ (silent initial): 음악이 → eu-ma-gi.
    const FINAL: [&str; 28] = [
        "", "k", "k", "k", "n", "n", "n", "t", "l", "k", "m", "l", "l", "l", "p", "l", "m", "p", "p", "t", "t", "ng", "t", "t", "k", "t", "p", "t",
    ];
    const CARRIED: [&str; 28] = [
        "", "g", "kk", "ks", "n", "nj", "n", "d", "r", "lg", "lm", "lb", "ls", "lt", "lp", "r", "m", "b", "ps", "s", "ss", "ng", "j", "ch", "k", "t", "p", "",
    ];
    let mut out = String::new();
    let syllables: Vec<Option<(usize, usize, usize)>> = run
        .iter()
        .map(|&c| {
            let s = (c as u32).checked_sub(0xAC00).filter(|s| *s < 11172)? as usize;
            Some((s / 588, s % 588 / 28, s % 28))
        })
        .collect();
    for (k, syl) in syllables.iter().enumerate() {
        let Some((l, v, t)) = *syl else {
            // A lone jamo (ㅋㅋ): AnyAscii spells it.
            out.push_str(&any_ascii::any_ascii_char(run[k]).to_lowercase());
            continue;
        };
        // An initial ㅇ after a carried consonant takes that consonant's sound.
        let carried_in = k > 0 && l == 11 && matches!(syllables[k - 1], Some((_, _, pt)) if pt != 0);
        if !carried_in {
            // ㄹ after ㄹ is "ll" (몰라 → molla).
            let prev_l = k > 0 && matches!(syllables[k - 1], Some((_, _, 8)));
            out.push_str(if l == 5 && prev_l { "l" } else { INITIAL[l] });
        }
        out.push_str(MEDIAL[v]);
        let carry = t != 0 && matches!(syllables.get(k + 1), Some(Some((11, _, _))));
        out.push_str(if carry { CARRIED[t] } else { FINAL[t] });
    }
    out
}

// ── Kana ────────────────────────────────────────────────────────────────────

/// Modified Hepburn for kana (hiragana or katakana): long vowels doubled
/// ("kyou", "teeze"), っ doubling the next consonant, ん as "n".
pub fn kana_to_romaji(kana: &str) -> String {
    let chars: Vec<char> = kana.chars().map(to_katakana).collect();
    let mut out = String::new();
    let mut double_next = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            'ッ' => {
                double_next = true;
                i += 1;
                continue;
            }
            'ー' => {
                if let Some(v) = out.chars().rev().find(|c| "aeiou".contains(*c)) {
                    out.push(v);
                }
                i += 1;
                continue;
            }
            ' ' => {
                // A word break between groups: っ still doubles across it ("tobitat te" is one sound).
                out.push(' ');
                i += 1;
                continue;
            }
            _ => {}
        }
        let Some(base) = mono(c) else {
            if double_next {
                double_next = false;
            }
            out.push_str(any_ascii::any_ascii_char(c));
            i += 1;
            continue;
        };
        let mut syl = base.to_string();
        if let Some(&n) = chars.get(i + 1) {
            if let Some(y) = small_y(n) {
                // キャ kya, シャ sha, チャ cha, ジャ ja.
                if let Some(stem) = syl.strip_suffix('i') {
                    syl = if matches!(stem, "sh" | "ch" | "j") { format!("{stem}{}", &y[1..]) } else { format!("{stem}{y}") };
                    i += 1;
                }
            } else if let Some(v) = small_vowel(n) {
                // ファ fa, ティ ti, ウィ wi, シェ she, ヴァ va, イェ ye.
                let stem = match syl.as_str() {
                    "u" => "w",
                    "i" => "y",
                    s => s.trim_end_matches(['a', 'e', 'i', 'o', 'u']),
                };
                syl = format!("{stem}{v}");
                i += 1;
            }
        }
        if double_next {
            double_next = false;
            if syl.starts_with("ch") {
                out.push('t');
            } else if let Some(f) = syl.chars().next().filter(|f| !"aeiou".contains(*f)) {
                out.push(f);
            }
        }
        out.push_str(&syl);
        i += 1;
    }
    out
}

fn to_katakana(c: char) -> char {
    if ('\u{3041}'..='\u{3096}').contains(&c) || ('\u{309D}'..='\u{309E}').contains(&c) {
        char::from_u32(c as u32 + 0x60).unwrap_or(c)
    } else {
        c
    }
}

fn small_y(c: char) -> Option<&'static str> {
    match c {
        'ャ' => Some("ya"),
        'ュ' => Some("yu"),
        'ョ' => Some("yo"),
        _ => None,
    }
}

fn small_vowel(c: char) -> Option<&'static str> {
    match c {
        'ァ' => Some("a"),
        'ィ' => Some("i"),
        'ゥ' => Some("u"),
        'ェ' => Some("e"),
        'ォ' => Some("o"),
        _ => None,
    }
}

/// One katakana on its own.
fn mono(c: char) -> Option<&'static str> {
    Some(match c {
        'ア' => "a", 'イ' => "i", 'ウ' => "u", 'エ' => "e", 'オ' => "o",
        'カ' => "ka", 'キ' => "ki", 'ク' => "ku", 'ケ' => "ke", 'コ' => "ko",
        'ガ' => "ga", 'ギ' => "gi", 'グ' => "gu", 'ゲ' => "ge", 'ゴ' => "go",
        'サ' => "sa", 'シ' => "shi", 'ス' => "su", 'セ' => "se", 'ソ' => "so",
        'ザ' => "za", 'ジ' => "ji", 'ズ' => "zu", 'ゼ' => "ze", 'ゾ' => "zo",
        'タ' => "ta", 'チ' => "chi", 'ツ' => "tsu", 'テ' => "te", 'ト' => "to",
        'ダ' => "da", 'ヂ' => "ji", 'ヅ' => "zu", 'デ' => "de", 'ド' => "do",
        'ナ' => "na", 'ニ' => "ni", 'ヌ' => "nu", 'ネ' => "ne", 'ノ' => "no",
        'ハ' => "ha", 'ヒ' => "hi", 'フ' => "fu", 'ヘ' => "he", 'ホ' => "ho",
        'バ' => "ba", 'ビ' => "bi", 'ブ' => "bu", 'ベ' => "be", 'ボ' => "bo",
        'パ' => "pa", 'ピ' => "pi", 'プ' => "pu", 'ペ' => "pe", 'ポ' => "po",
        'マ' => "ma", 'ミ' => "mi", 'ム' => "mu", 'メ' => "me", 'モ' => "mo",
        'ヤ' => "ya", 'ユ' => "yu", 'ヨ' => "yo",
        'ラ' => "ra", 'リ' => "ri", 'ル' => "ru", 'レ' => "re", 'ロ' => "ro",
        'ワ' => "wa", 'ヰ' => "i", 'ヱ' => "e", 'ヲ' => "o", 'ン' => "n", 'ヴ' => "vu",
        // Small kana standing alone.
        'ァ' => "a", 'ィ' => "i", 'ゥ' => "u", 'ェ' => "e", 'ォ' => "o",
        'ャ' => "ya", 'ュ' => "yu", 'ョ' => "yo", 'ヮ' => "wa", 'ヵ' => "ka", 'ヶ' => "ke",
        _ => return None,
    })
}

// ── Japanese ────────────────────────────────────────────────────────────────

/// One word of a segmented line.
struct Word {
    surface: String,
    /// Katakana reading; `None` for words the dictionary doesn't know.
    reading: Option<String>,
    /// Joins the word before it without a space (auxiliaries, suffixes, て).
    attach: bool,
    particle: bool,
}

fn japanese(text: &str) -> String {
    let words = segment(text);
    // Romanize readings in groups (a word plus what attaches to it), so っ at the
    // end of one word doubles the next ("飛び立っ" + "て" → "tobitatte").
    let mut out = String::new();
    let mut kana = String::new();
    let flush = |kana: &mut String, out: &mut String| {
        if !kana.is_empty() {
            space_before(out);
            out.push_str(&kana_to_romaji(kana));
            kana.clear();
        }
    };
    for w in words {
        let reading = match (&w.reading, w.particle) {
            // Particles are written は, へ, を but sung wa, e, o.
            (_, true) if w.surface == "は" => Some("ワ".to_string()),
            (_, true) if w.surface == "へ" => Some("エ".to_string()),
            (r, _) => r.clone().or_else(|| w.surface.chars().all(is_kana).then(|| w.surface.clone())),
        };
        match reading {
            Some(r) => {
                if !w.attach && !kana.is_empty() {
                    kana.push(' ');
                }
                kana.push_str(&r);
            }
            None => {
                flush(&mut kana, &mut out);
                let t = generic(&w.surface);
                let opens = t.chars().all(|c| "([{\"'".contains(c));
                let closes = t.chars().all(|c| ",.!?)]}:;\"'~".contains(c));
                if !closes && !t.trim().is_empty() {
                    space_before(&mut out);
                }
                out.push_str(&t);
                if opens {
                    // Stuck to the next word.
                    out.push('\u{0}');
                }
            }
        }
    }
    flush(&mut kana, &mut out);
    out.replace("\u{0} ", "").replace('\u{0}', "")
}

#[cfg(feature = "romanize-ja")]
fn segment(text: &str) -> Vec<Word> {
    use lindera::dictionary::load_dictionary;
    use lindera::mode::Mode;
    use lindera::segmenter::Segmenter;
    use std::sync::OnceLock;

    static SEGMENTER: OnceLock<Option<Segmenter>> = OnceLock::new();
    let seg = SEGMENTER.get_or_init(|| load_dictionary("embedded://ipadic").ok().map(|d| Segmenter::new(Mode::Normal, d, None)));
    let Some(seg) = seg else { return segment_plain(text) };

    let mut words = Vec::new();
    // Lindera drops whitespace; keep the line's own word breaks by segmenting each chunk.
    for chunk in text.split_whitespace() {
        let Ok(tokens) = seg.segment(std::borrow::Cow::Borrowed(chunk)) else {
            words.extend(segment_plain(chunk));
            continue;
        };
        for mut t in tokens {
            let surface = t.surface.to_string();
            let pos = t.get_detail(0).unwrap_or("").to_string();
            let pos1 = t.get_detail(1).unwrap_or("").to_string();
            // Symbols (、。「」！) go through the punctuation path, not the kana one.
            let reading = (pos != "記号").then(|| t.get_detail(7).filter(|r| !r.is_empty() && *r != "*").map(str::to_string)).flatten();
            // IPADIC readings are katakana; an unknown word written in kana reads as written.
            let reading = reading.or_else(|| surface.chars().all(is_kana).then(|| surface.clone()));
            let attach = !words.is_empty()
                && (pos == "助動詞"
                    || pos1 == "接尾"
                    || (pos == "助詞" && pos1 == "接続助詞" && matches!(surface.as_str(), "て" | "で" | "ちゃ" | "じゃ"))
                    // Contracted ～てる, ～ちゃう: 愛してる → aishiteru.
                    || (pos == "動詞" && pos1 == "非自立" && ["て", "で", "ちゃ", "じゃ"].iter().any(|p| surface.starts_with(p))));
            words.push(Word { surface, reading, attach, particle: pos == "助詞" });
        }
    }
    words
}

#[cfg(not(feature = "romanize-ja"))]
fn segment(text: &str) -> Vec<Word> {
    segment_plain(text)
}

/// Without a dictionary: runs of kana read as written, everything else as one word each.
fn segment_plain(text: &str) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    for c in text.chars() {
        let kana = is_kana(c);
        match words.last_mut() {
            Some(w) if kana && w.reading.is_some() => {
                w.surface.push(c);
                w.reading.as_mut().unwrap().push(c);
            }
            _ if c.is_whitespace() => {}
            _ => words.push(Word { surface: c.to_string(), reading: kana.then(|| c.to_string()), attach: false, particle: false }),
        }
    }
    words
}

/// One space between words, none before closing punctuation, trimmed.
fn tidy_spaces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c == ' ' && (out.is_empty() || out.ends_with(' ')) {
            continue;
        }
        if ",.!?)]}:;".contains(c) && out.ends_with(' ') {
            out.pop();
        }
        out.push(c);
    }
    out.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin_is_left_alone() {
        assert_eq!(romanize("Hello, world"), None);
        assert_eq!(romanize("Café déjà vu"), None);
        assert_eq!(romanize(""), None);
        assert_eq!(romanize("♪ 🎵"), None);
    }

    #[test]
    fn kana_hepburn() {
        assert_eq!(kana_to_romaji("きょう"), "kyou");
        assert_eq!(kana_to_romaji("しゃしん"), "shashin");
        assert_eq!(kana_to_romaji("ちょっと"), "chotto");
        assert_eq!(kana_to_romaji("まっちゃ"), "matcha");
        assert_eq!(kana_to_romaji("テーゼ"), "teeze");
        assert_eq!(kana_to_romaji("ファイト"), "faito");
        assert_eq!(kana_to_romaji("パーティー"), "paatii");
        assert_eq!(kana_to_romaji("ウィンドウ"), "windou");
        assert_eq!(kana_to_romaji("ヴァイオリン"), "vaiorin");
        assert_eq!(kana_to_romaji("ジェット"), "jetto");
    }

    #[test]
    fn korean() {
        assert_eq!(romanize("안녕하세요").as_deref(), Some("annyeonghaseyo"));
        assert_eq!(romanize("사랑해").as_deref(), Some("saranghae"));
        assert_eq!(romanize("음악이 좋아").as_deref(), Some("eumagi joa"));
        assert_eq!(romanize("몰라").as_deref(), Some("molla"));
    }

    #[test]
    fn chinese() {
        assert_eq!(romanize("你好世界").as_deref(), Some("ni hao shi jie"));
        assert_eq!(romanize("我爱你 baby").as_deref(), Some("wo ai ni baby"));
    }

    #[test]
    fn other_scripts() {
        assert_eq!(romanize("Привет, мир").as_deref(), Some("Privet, mir"));
        assert_eq!(romanize("Ελληνικά").as_deref(), Some("Ellinika"));
    }

    #[test]
    fn song_context_decides_kanji() {
        // A kanji-only line in a song with kana is Japanese.
        let got = romanize_lines(&["夢の中で", "世界"]);
        assert!(got[0].is_some());
        assert_ne!(got[1].as_deref(), Some("shi jie"));
        // Without kana anywhere, it's Chinese.
        assert_eq!(romanize_lines(&["世界"])[0].as_deref(), Some("shi jie"));
        assert_eq!(romanize_lines(&["hello", "世界"])[0], None);
    }

    #[cfg(feature = "romanize-ja")]
    #[test]
    fn japanese_words() {
        assert_eq!(romanize("今日は世界を変える日").as_deref(), Some("kyou wa sekai o kaeru hi"));
        assert_eq!(romanize("夢の中で会いましょう").as_deref(), Some("yume no naka de aimashou"));
        assert_eq!(romanize("窓辺からやがて飛び立って").as_deref(), Some("madobe kara yagate tobitatte"));
        assert_eq!(romanize("Baby、愛してる").as_deref(), Some("Baby, aishiteru"));
        assert_eq!(romanize("「君の名は」").as_deref(), Some("\"kimi no na wa\""));
    }

    #[test]
    fn kana_without_dictionary_reads_as_written() {
        let words = segment_plain("ありがとう!");
        assert_eq!(words[0].reading.as_deref(), Some("ありがとう"));
    }
}
