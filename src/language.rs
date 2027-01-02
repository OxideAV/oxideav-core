//! Comparing language labels across media containers.
//!
//! A Matroska track may use `de`, `deu` or `ger` for the same language.
//! Keep the original label on [`CodecParameters`](crate::CodecParameters)
//! and use these helpers when matching tracks or packing a media header.

/// Return the three-letter primary language code of a track label.
///
/// ISO 639-1 codes and ISO 639-2 bibliographic aliases are mapped to
/// the ISO 639-2 terminology form. Other three-letter primary subtags
/// pass through in lowercase, including private-use codes. This does
/// not validate a tag against a registry or examine its suffix.
///
/// ```
/// use oxideav_core::language::primary_code;
/// assert_eq!(primary_code("de-CH"), Some(*b"deu"));
/// assert_eq!(primary_code("GER"), Some(*b"deu"));
/// assert_eq!(primary_code("ja"), Some(*b"jpn"));
/// assert_eq!(primary_code("x-private"), None);
/// ```
pub fn primary_code(tag: &str) -> Option<[u8; 3]> {
    let primary = tag.split('-').next()?.as_bytes();
    // ISO 639-1 and 639-2/B to 639-2/T code assignments (fields 3, 1 and 2).
    // https://www.loc.gov/standards/iso639-2/ascii_8bits.html
    match *primary {
        [a, b] => Some(match &[a.to_ascii_lowercase(), b.to_ascii_lowercase()] {
            b"aa" => *b"aar",
            b"ab" => *b"abk",
            b"ae" => *b"ave",
            b"af" => *b"afr",
            b"ak" => *b"aka",
            b"am" => *b"amh",
            b"an" => *b"arg",
            b"ar" => *b"ara",
            b"as" => *b"asm",
            b"av" => *b"ava",
            b"ay" => *b"aym",
            b"az" => *b"aze",
            b"ba" => *b"bak",
            b"be" => *b"bel",
            b"bg" => *b"bul",
            b"bi" => *b"bis",
            b"bm" => *b"bam",
            b"bn" => *b"ben",
            b"bo" => *b"bod",
            b"br" => *b"bre",
            b"bs" => *b"bos",
            b"ca" => *b"cat",
            b"ce" => *b"che",
            b"ch" => *b"cha",
            b"co" => *b"cos",
            b"cr" => *b"cre",
            b"cs" => *b"ces",
            b"cu" => *b"chu",
            b"cv" => *b"chv",
            b"cy" => *b"cym",
            b"da" => *b"dan",
            b"de" => *b"deu",
            b"dv" => *b"div",
            b"dz" => *b"dzo",
            b"ee" => *b"ewe",
            b"el" => *b"ell",
            b"en" => *b"eng",
            b"eo" => *b"epo",
            b"es" => *b"spa",
            b"et" => *b"est",
            b"eu" => *b"eus",
            b"fa" => *b"fas",
            b"ff" => *b"ful",
            b"fi" => *b"fin",
            b"fj" => *b"fij",
            b"fo" => *b"fao",
            b"fr" => *b"fra",
            b"fy" => *b"fry",
            b"ga" => *b"gle",
            b"gd" => *b"gla",
            b"gl" => *b"glg",
            b"gn" => *b"grn",
            b"gu" => *b"guj",
            b"gv" => *b"glv",
            b"ha" => *b"hau",
            b"he" => *b"heb",
            b"hi" => *b"hin",
            b"ho" => *b"hmo",
            b"hr" => *b"hrv",
            b"ht" => *b"hat",
            b"hu" => *b"hun",
            b"hy" => *b"hye",
            b"hz" => *b"her",
            b"ia" => *b"ina",
            b"id" => *b"ind",
            b"ie" => *b"ile",
            b"ig" => *b"ibo",
            b"ii" => *b"iii",
            b"ik" => *b"ipk",
            b"io" => *b"ido",
            b"is" => *b"isl",
            b"it" => *b"ita",
            b"iu" => *b"iku",
            b"ja" => *b"jpn",
            b"jv" => *b"jav",
            b"ka" => *b"kat",
            b"kg" => *b"kon",
            b"ki" => *b"kik",
            b"kj" => *b"kua",
            b"kk" => *b"kaz",
            b"kl" => *b"kal",
            b"km" => *b"khm",
            b"kn" => *b"kan",
            b"ko" => *b"kor",
            b"kr" => *b"kau",
            b"ks" => *b"kas",
            b"ku" => *b"kur",
            b"kv" => *b"kom",
            b"kw" => *b"cor",
            b"ky" => *b"kir",
            b"la" => *b"lat",
            b"lb" => *b"ltz",
            b"lg" => *b"lug",
            b"li" => *b"lim",
            b"ln" => *b"lin",
            b"lo" => *b"lao",
            b"lt" => *b"lit",
            b"lu" => *b"lub",
            b"lv" => *b"lav",
            b"mg" => *b"mlg",
            b"mh" => *b"mah",
            b"mi" => *b"mri",
            b"mk" => *b"mkd",
            b"ml" => *b"mal",
            b"mn" => *b"mon",
            b"mr" => *b"mar",
            b"ms" => *b"msa",
            b"mt" => *b"mlt",
            b"my" => *b"mya",
            b"na" => *b"nau",
            b"nb" => *b"nob",
            b"nd" => *b"nde",
            b"ne" => *b"nep",
            b"ng" => *b"ndo",
            b"nl" => *b"nld",
            b"nn" => *b"nno",
            b"no" => *b"nor",
            b"nr" => *b"nbl",
            b"nv" => *b"nav",
            b"ny" => *b"nya",
            b"oc" => *b"oci",
            b"oj" => *b"oji",
            b"om" => *b"orm",
            b"or" => *b"ori",
            b"os" => *b"oss",
            b"pa" => *b"pan",
            b"pi" => *b"pli",
            b"pl" => *b"pol",
            b"ps" => *b"pus",
            b"pt" => *b"por",
            b"qu" => *b"que",
            b"rm" => *b"roh",
            b"rn" => *b"run",
            b"ro" => *b"ron",
            b"ru" => *b"rus",
            b"rw" => *b"kin",
            b"sa" => *b"san",
            b"sc" => *b"srd",
            b"sd" => *b"snd",
            b"se" => *b"sme",
            b"sg" => *b"sag",
            b"si" => *b"sin",
            b"sk" => *b"slk",
            b"sl" => *b"slv",
            b"sm" => *b"smo",
            b"sn" => *b"sna",
            b"so" => *b"som",
            b"sq" => *b"sqi",
            b"sr" => *b"srp",
            b"ss" => *b"ssw",
            b"st" => *b"sot",
            b"su" => *b"sun",
            b"sv" => *b"swe",
            b"sw" => *b"swa",
            b"ta" => *b"tam",
            b"te" => *b"tel",
            b"tg" => *b"tgk",
            b"th" => *b"tha",
            b"ti" => *b"tir",
            b"tk" => *b"tuk",
            b"tl" => *b"tgl",
            b"tn" => *b"tsn",
            b"to" => *b"ton",
            b"tr" => *b"tur",
            b"ts" => *b"tso",
            b"tt" => *b"tat",
            b"tw" => *b"twi",
            b"ty" => *b"tah",
            b"ug" => *b"uig",
            b"uk" => *b"ukr",
            b"ur" => *b"urd",
            b"uz" => *b"uzb",
            b"ve" => *b"ven",
            b"vi" => *b"vie",
            b"vo" => *b"vol",
            b"wa" => *b"wln",
            b"wo" => *b"wol",
            b"xh" => *b"xho",
            b"yi" => *b"yid",
            b"yo" => *b"yor",
            b"za" => *b"zha",
            b"zh" => *b"zho",
            b"zu" => *b"zul",
            _ => return None,
        }),
        [a, b, c] if primary.iter().all(u8::is_ascii_alphabetic) => {
            let code = [a, b, c].map(|v| v.to_ascii_lowercase());
            Some(match &code {
                b"alb" => *b"sqi",
                b"arm" => *b"hye",
                b"baq" => *b"eus",
                b"bur" => *b"mya",
                b"chi" => *b"zho",
                b"cze" => *b"ces",
                b"dut" => *b"nld",
                b"fre" => *b"fra",
                b"geo" => *b"kat",
                b"ger" => *b"deu",
                b"gre" => *b"ell",
                b"ice" => *b"isl",
                b"mac" => *b"mkd",
                b"mao" => *b"mri",
                b"may" => *b"msa",
                b"per" => *b"fas",
                b"rum" => *b"ron",
                b"slo" => *b"slk",
                b"tib" => *b"bod",
                b"wel" => *b"cym",
                _ => code,
            })
        }
        _ => None,
    }
}

/// Match a track against a case-insensitive language preference.
///
/// A bare language accepts regional and script variants. A request
/// with subtags requires those same subtags on the track. Two- and
/// three-letter language codes are compared via [`primary_code`].
///
/// ```
/// use oxideav_core::language::matches_language;
/// assert!(matches_language("en-GB", "eng"));
/// assert!(matches_language("fre", "fr"));
/// assert!(!matches_language("en-GB", "en-US"));
/// ```
pub fn matches_language(track: &str, preference: &str) -> bool {
    if preference.is_empty() {
        return false;
    }
    if track.eq_ignore_ascii_case(preference) {
        return true;
    }
    let Some(code) = primary_code(preference) else {
        return false;
    };
    primary_code(track) == Some(code)
        && preference.split_once('-').is_none_or(|(_, suffix)| {
            track
                .split_once('-')
                .is_some_and(|(_, actual)| actual.eq_ignore_ascii_case(suffix))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_codes_have_unique_stable_terminology_forms() {
        let mut terms = std::collections::BTreeSet::new();
        for a in b'a'..=b'z' {
            for b in b'a'..=b'z' {
                let short = [a, b];
                if let Some(term) = primary_code(std::str::from_utf8(&short).unwrap()) {
                    assert!(terms.insert(term));
                    assert_eq!(
                        primary_code(std::str::from_utf8(&term).unwrap()),
                        Some(term)
                    );
                }
            }
        }
        assert_eq!(terms.len(), 183);
        for tag in ["", "aaab", "z9", "q0a", "ë", "-eng", "zz"] {
            assert_eq!(primary_code(tag), None);
        }
    }

    #[test]
    fn tag_specificity_and_aliases() {
        for (tag, preference) in [
            ("zho-Hant", "ZH"),
            ("chi-Hant", "zh-hant"),
            ("Wel", "cy"),
            ("jpn", "JA"),
            ("ja-JP", "jpn"),
            ("qaa", "QAA"),
            ("x-A", "x-a"),
        ] {
            assert!(matches_language(tag, preference));
        }
        for (tag, preference) in [
            ("en", "en-US"),
            ("chi-Hans", "zh-Hant"),
            ("jpn", "jp"),
            ("", ""),
            ("x-A", "x"),
            ("EN", "fr"),
            ("qaa", "qab"),
        ] {
            assert!(!matches_language(tag, preference));
        }
    }
}
