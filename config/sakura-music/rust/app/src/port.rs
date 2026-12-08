//! The Rust port of `lyrics.py` (the pure parts: parsing, title cleanup, wrapping, drawing).
//!
//! Python semantics that matter here and are reproduced exactly:
//! * `\w`, `\d`, `\s` / `str.isspace` and `re.IGNORECASE` use Python's own Unicode tables
//!   (generated from Python, below) instead of the `regex` crate's slightly different ones.
//! * `textwrap.wrap` (expand_tabs, ASCII whitespace munging, hyphen-aware chunking with
//!   look-behinds, long-word breaking) is ported line by line.
//! * `round()` rounds half to even; `%` on floats takes the divisor's sign; `int()` truncates.

#![forbid(unsafe_code)]

use fancy_regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

const LEAD_MS: i64 = 250;
const MARQUEE_PAUSE: f64 = 2.0;
const MARQUEE_SPEED: f64 = 8.0;
pub(crate) const EDGE_ROWS: i64 = 3;
pub(crate) type Rgb = [i64; 3];
pub(crate) const C_CUR: Rgb = [255, 255, 255];
pub(crate) const C_PAST: Rgb = [125, 142, 161];
pub(crate) const C_NEXT: Rgb = [183, 194, 207];
pub(crate) const C_TITLE: Rgb = [244, 167, 185];
pub(crate) const C_ARTIST: Rgb = [154, 167, 182];
pub(crate) const C_GLASS: Rgb = [123, 131, 145];

// Tables generated from Python 3.14.10, Unicode 16.0.0 (`re` \w \d, `str.isspace`, decimal zeros, re.IGNORECASE).
const PY_WORD_S: &str = "30-39 41-5A 5F-5F 61-7A AA-AA B2-B3 B5-B5 B9-BA BC-BE C0-D6 D8-F6 F8-2C1 2C6-2D1 2E0-2E4 2EC-2EC 2EE-2EE 370-374 376-377 37A-37D 37F-37F 386-386 388-38A 38C-38C 38E-3A1 3A3-3F5 3F7-481 48A-52F 531-556 559-559 560-588 5D0-5EA 5EF-5F2 620-64A 660-669 66E-66F 671-6D3 6D5-6D5 6E5-6E6 6EE-6FC 6FF-6FF 710-710 712-72F 74D-7A5 7B1-7B1 7C0-7EA 7F4-7F5 7FA-7FA 800-815 81A-81A 824-824 828-828 840-858 860-86A 870-887 889-88E 8A0-8C9 904-939 93D-93D 950-950 958-961 966-96F 971-980 985-98C 98F-990 993-9A8 9AA-9B0 9B2-9B2 9B6-9B9 9BD-9BD 9CE-9CE 9DC-9DD 9DF-9E1 9E6-9F1 9F4-9F9 9FC-9FC A05-A0A A0F-A10 A13-A28 A2A-A30 A32-A33 A35-A36 A38-A39 A59-A5C A5E-A5E A66-A6F A72-A74 A85-A8D A8F-A91 A93-AA8 AAA-AB0 AB2-AB3 AB5-AB9 ABD-ABD AD0-AD0 AE0-AE1 AE6-AEF AF9-AF9 B05-B0C B0F-B10 B13-B28 B2A-B30 B32-B33 B35-B39 B3D-B3D B5C-B5D B5F-B61 B66-B6F B71-B77 B83-B83 B85-B8A B8E-B90 B92-B95 B99-B9A B9C-B9C B9E-B9F BA3-BA4 BA8-BAA BAE-BB9 BD0-BD0 BE6-BF2 C05-C0C C0E-C10 C12-C28 C2A-C39 C3D-C3D C58-C5A C5D-C5D C60-C61 C66-C6F C78-C7E C80-C80 C85-C8C C8E-C90 C92-CA8 CAA-CB3 CB5-CB9 CBD-CBD CDD-CDE CE0-CE1 CE6-CEF CF1-CF2 D04-D0C D0E-D10 D12-D3A D3D-D3D D4E-D4E D54-D56 D58-D61 D66-D78 D7A-D7F D85-D96 D9A-DB1 DB3-DBB DBD-DBD DC0-DC6 DE6-DEF E01-E30 E32-E33 E40-E46 E50-E59 E81-E82 E84-E84 E86-E8A E8C-EA3 EA5-EA5 EA7-EB0 EB2-EB3 EBD-EBD EC0-EC4 EC6-EC6 ED0-ED9 EDC-EDF F00-F00 F20-F33 F40-F47 F49-F6C F88-F8C 1000-102A 103F-1049 1050-1055 105A-105D 1061-1061 1065-1066 106E-1070 1075-1081 108E-108E 1090-1099 10A0-10C5 10C7-10C7 10CD-10CD 10D0-10FA 10FC-1248 124A-124D 1250-1256 1258-1258 125A-125D 1260-1288 128A-128D 1290-12B0 12B2-12B5 12B8-12BE 12C0-12C0 12C2-12C5 12C8-12D6 12D8-1310 1312-1315 1318-135A 1369-137C 1380-138F 13A0-13F5 13F8-13FD 1401-166C 166F-167F 1681-169A 16A0-16EA 16EE-16F8 1700-1711 171F-1731 1740-1751 1760-176C 176E-1770 1780-17B3 17D7-17D7 17DC-17DC 17E0-17E9 17F0-17F9 1810-1819 1820-1878 1880-1884 1887-18A8 18AA-18AA 18B0-18F5 1900-191E 1946-196D 1970-1974 1980-19AB 19B0-19C9 19D0-19DA 1A00-1A16 1A20-1A54 1A80-1A89 1A90-1A99 1AA7-1AA7 1B05-1B33 1B45-1B4C 1B50-1B59 1B83-1BA0 1BAE-1BE5 1C00-1C23 1C40-1C49 1C4D-1C7D 1C80-1C8A 1C90-1CBA 1CBD-1CBF 1CE9-1CEC 1CEE-1CF3 1CF5-1CF6 1CFA-1CFA 1D00-1DBF 1E00-1F15 1F18-1F1D 1F20-1F45 1F48-1F4D 1F50-1F57 1F59-1F59 1F5B-1F5B 1F5D-1F5D 1F5F-1F7D 1F80-1FB4 1FB6-1FBC 1FBE-1FBE 1FC2-1FC4 1FC6-1FCC 1FD0-1FD3 1FD6-1FDB 1FE0-1FEC 1FF2-1FF4 1FF6-1FFC 2070-2071 2074-2079 207F-2089 2090-209C 2102-2102 2107-2107 210A-2113 2115-2115 2119-211D 2124-2124 2126-2126 2128-2128 212A-212D 212F-2139 213C-213F 2145-2149 214E-214E 2150-2189 2460-249B 24EA-24FF 2776-2793 2C00-2CE4 2CEB-2CEE 2CF2-2CF3 2CFD-2CFD 2D00-2D25 2D27-2D27 2D2D-2D2D 2D30-2D67 2D6F-2D6F 2D80-2D96 2DA0-2DA6 2DA8-2DAE 2DB0-2DB6 2DB8-2DBE 2DC0-2DC6 2DC8-2DCE 2DD0-2DD6 2DD8-2DDE 2E2F-2E2F 3005-3007 3021-3029 3031-3035 3038-303C 3041-3096 309D-309F 30A1-30FA 30FC-30FF 3105-312F 3131-318E 3192-3195 31A0-31BF 31F0-31FF 3220-3229 3248-324F 3251-325F 3280-3289 32B1-32BF 3400-4DBF 4E00-A48C A4D0-A4FD A500-A60C A610-A62B A640-A66E A67F-A69D A6A0-A6EF A717-A71F A722-A788 A78B-A7CD A7D0-A7D1 A7D3-A7D3 A7D5-A7DC A7F2-A801 A803-A805 A807-A80A A80C-A822 A830-A835 A840-A873 A882-A8B3 A8D0-A8D9 A8F2-A8F7 A8FB-A8FB A8FD-A8FE A900-A925 A930-A946 A960-A97C A984-A9B2 A9CF-A9D9 A9E0-A9E4 A9E6-A9FE AA00-AA28 AA40-AA42 AA44-AA4B AA50-AA59 AA60-AA76 AA7A-AA7A AA7E-AAAF AAB1-AAB1 AAB5-AAB6 AAB9-AABD AAC0-AAC0 AAC2-AAC2 AADB-AADD AAE0-AAEA AAF2-AAF4 AB01-AB06 AB09-AB0E AB11-AB16 AB20-AB26 AB28-AB2E AB30-AB5A AB5C-AB69 AB70-ABE2 ABF0-ABF9 AC00-D7A3 D7B0-D7C6 D7CB-D7FB F900-FA6D FA70-FAD9 FB00-FB06 FB13-FB17 FB1D-FB1D FB1F-FB28 FB2A-FB36 FB38-FB3C FB3E-FB3E FB40-FB41 FB43-FB44 FB46-FBB1 FBD3-FD3D FD50-FD8F FD92-FDC7 FDF0-FDFB FE70-FE74 FE76-FEFC FF10-FF19 FF21-FF3A FF41-FF5A FF66-FFBE FFC2-FFC7 FFCA-FFCF FFD2-FFD7 FFDA-FFDC 10000-1000B 1000D-10026 10028-1003A 1003C-1003D 1003F-1004D 10050-1005D 10080-100FA 10107-10133 10140-10178 1018A-1018B 10280-1029C 102A0-102D0 102E1-102FB 10300-10323 1032D-1034A 10350-10375 10380-1039D 103A0-103C3 103C8-103CF 103D1-103D5 10400-1049D 104A0-104A9 104B0-104D3 104D8-104FB 10500-10527 10530-10563 10570-1057A 1057C-1058A 1058C-10592 10594-10595 10597-105A1 105A3-105B1 105B3-105B9 105BB-105BC 105C0-105F3 10600-10736 10740-10755 10760-10767 10780-10785 10787-107B0 107B2-107BA 10800-10805 10808-10808 1080A-10835 10837-10838 1083C-1083C 1083F-10855 10858-10876 10879-1089E 108A7-108AF 108E0-108F2 108F4-108F5 108FB-1091B 10920-10939 10980-109B7 109BC-109CF 109D2-10A00 10A10-10A13 10A15-10A17 10A19-10A35 10A40-10A48 10A60-10A7E 10A80-10A9F 10AC0-10AC7 10AC9-10AE4 10AEB-10AEF 10B00-10B35 10B40-10B55 10B58-10B72 10B78-10B91 10BA9-10BAF 10C00-10C48 10C80-10CB2 10CC0-10CF2 10CFA-10D23 10D30-10D39 10D40-10D65 10D6F-10D85 10E60-10E7E 10E80-10EA9 10EB0-10EB1 10EC2-10EC4 10F00-10F27 10F30-10F45 10F51-10F54 10F70-10F81 10FB0-10FCB 10FE0-10FF6 11003-11037 11052-1106F 11071-11072 11075-11075 11083-110AF 110D0-110E8 110F0-110F9 11103-11126 11136-1113F 11144-11144 11147-11147 11150-11172 11176-11176 11183-111B2 111C1-111C4 111D0-111DA 111DC-111DC 111E1-111F4 11200-11211 11213-1122B 1123F-11240 11280-11286 11288-11288 1128A-1128D 1128F-1129D 1129F-112A8 112B0-112DE 112F0-112F9 11305-1130C 1130F-11310 11313-11328 1132A-11330 11332-11333 11335-11339 1133D-1133D 11350-11350 1135D-11361 11380-11389 1138B-1138B 1138E-1138E 11390-113B5 113B7-113B7 113D1-113D1 113D3-113D3 11400-11434 11447-1144A 11450-11459 1145F-11461 11480-114AF 114C4-114C5 114C7-114C7 114D0-114D9 11580-115AE 115D8-115DB 11600-1162F 11644-11644 11650-11659 11680-116AA 116B8-116B8 116C0-116C9 116D0-116E3 11700-1171A 11730-1173B 11740-11746 11800-1182B 118A0-118F2 118FF-11906 11909-11909 1190C-11913 11915-11916 11918-1192F 1193F-1193F 11941-11941 11950-11959 119A0-119A7 119AA-119D0 119E1-119E1 119E3-119E3 11A00-11A00 11A0B-11A32 11A3A-11A3A 11A50-11A50 11A5C-11A89 11A9D-11A9D 11AB0-11AF8 11BC0-11BE0 11BF0-11BF9 11C00-11C08 11C0A-11C2E 11C40-11C40 11C50-11C6C 11C72-11C8F 11D00-11D06 11D08-11D09 11D0B-11D30 11D46-11D46 11D50-11D59 11D60-11D65 11D67-11D68 11D6A-11D89 11D98-11D98 11DA0-11DA9 11EE0-11EF2 11F02-11F02 11F04-11F10 11F12-11F33 11F50-11F59 11FB0-11FB0 11FC0-11FD4 12000-12399 12400-1246E 12480-12543 12F90-12FF0 13000-1342F 13441-13446 13460-143FA 14400-14646 16100-1611D 16130-16139 16800-16A38 16A40-16A5E 16A60-16A69 16A70-16ABE 16AC0-16AC9 16AD0-16AED 16B00-16B2F 16B40-16B43 16B50-16B59 16B5B-16B61 16B63-16B77 16B7D-16B8F 16D40-16D6C 16D70-16D79 16E40-16E96 16F00-16F4A 16F50-16F50 16F93-16F9F 16FE0-16FE1 16FE3-16FE3 17000-187F7 18800-18CD5 18CFF-18D08 1AFF0-1AFF3 1AFF5-1AFFB 1AFFD-1AFFE 1B000-1B122 1B132-1B132 1B150-1B152 1B155-1B155 1B164-1B167 1B170-1B2FB 1BC00-1BC6A 1BC70-1BC7C 1BC80-1BC88 1BC90-1BC99 1CCF0-1CCF9 1D2C0-1D2D3 1D2E0-1D2F3 1D360-1D378 1D400-1D454 1D456-1D49C 1D49E-1D49F 1D4A2-1D4A2 1D4A5-1D4A6 1D4A9-1D4AC 1D4AE-1D4B9 1D4BB-1D4BB 1D4BD-1D4C3 1D4C5-1D505 1D507-1D50A 1D50D-1D514 1D516-1D51C 1D51E-1D539 1D53B-1D53E 1D540-1D544 1D546-1D546 1D54A-1D550 1D552-1D6A5 1D6A8-1D6C0 1D6C2-1D6DA 1D6DC-1D6FA 1D6FC-1D714 1D716-1D734 1D736-1D74E 1D750-1D76E 1D770-1D788 1D78A-1D7A8 1D7AA-1D7C2 1D7C4-1D7CB 1D7CE-1D7FF 1DF00-1DF1E 1DF25-1DF2A 1E030-1E06D 1E100-1E12C 1E137-1E13D 1E140-1E149 1E14E-1E14E 1E290-1E2AD 1E2C0-1E2EB 1E2F0-1E2F9 1E4D0-1E4EB 1E4F0-1E4F9 1E5D0-1E5ED 1E5F0-1E5FA 1E7E0-1E7E6 1E7E8-1E7EB 1E7ED-1E7EE 1E7F0-1E7FE 1E800-1E8C4 1E8C7-1E8CF 1E900-1E943 1E94B-1E94B 1E950-1E959 1EC71-1ECAB 1ECAD-1ECAF 1ECB1-1ECB4 1ED01-1ED2D 1ED2F-1ED3D 1EE00-1EE03 1EE05-1EE1F 1EE21-1EE22 1EE24-1EE24 1EE27-1EE27 1EE29-1EE32 1EE34-1EE37 1EE39-1EE39 1EE3B-1EE3B 1EE42-1EE42 1EE47-1EE47 1EE49-1EE49 1EE4B-1EE4B 1EE4D-1EE4F 1EE51-1EE52 1EE54-1EE54 1EE57-1EE57 1EE59-1EE59 1EE5B-1EE5B 1EE5D-1EE5D 1EE5F-1EE5F 1EE61-1EE62 1EE64-1EE64 1EE67-1EE6A 1EE6C-1EE72 1EE74-1EE77 1EE79-1EE7C 1EE7E-1EE7E 1EE80-1EE89 1EE8B-1EE9B 1EEA1-1EEA3 1EEA5-1EEA9 1EEAB-1EEBB 1F100-1F10C 1FBF0-1FBF9 20000-2A6DF 2A700-2B739 2B740-2B81D 2B820-2CEA1 2CEB0-2EBE0 2EBF0-2EE5D 2F800-2FA1D 30000-3134A 31350-323AF";
const PY_DIGIT_S: &str = "30-39 660-669 6F0-6F9 7C0-7C9 966-96F 9E6-9EF A66-A6F AE6-AEF B66-B6F BE6-BEF C66-C6F CE6-CEF D66-D6F DE6-DEF E50-E59 ED0-ED9 F20-F29 1040-1049 1090-1099 17E0-17E9 1810-1819 1946-194F 19D0-19D9 1A80-1A89 1A90-1A99 1B50-1B59 1BB0-1BB9 1C40-1C49 1C50-1C59 A620-A629 A8D0-A8D9 A900-A909 A9D0-A9D9 A9F0-A9F9 AA50-AA59 ABF0-ABF9 FF10-FF19 104A0-104A9 10D30-10D39 10D40-10D49 11066-1106F 110F0-110F9 11136-1113F 111D0-111D9 112F0-112F9 11450-11459 114D0-114D9 11650-11659 116C0-116C9 116D0-116E3 11730-11739 118E0-118E9 11950-11959 11BF0-11BF9 11C50-11C59 11D50-11D59 11DA0-11DA9 11F50-11F59 16130-16139 16A60-16A69 16AC0-16AC9 16B50-16B59 16D70-16D79 1CCF0-1CCF9 1D7CE-1D7FF 1E140-1E149 1E2F0-1E2F9 1E4F0-1E4F9 1E5F1-1E5FA 1E950-1E959 1FBF0-1FBF9";
const PY_SPACE_S: &str =
    "9-D 1C-20 85-85 A0-A0 1680-1680 2000-200A 2028-2029 202F-202F 205F-205F 3000-3000";
const ND_ZEROS_S: &str = "30 660 6F0 7C0 966 9E6 A66 AE6 B66 BE6 C66 CE6 D66 DE6 E50 ED0 F20 1040 1090 17E0 1810 1946 19D0 1A80 1A90 1B50 1BB0 1C40 1C50 A620 A8D0 A900 A9D0 A9F0 AA50 ABF0 FF10 104A0 10D30 10D40 11066 110F0 11136 111D0 112F0 11450 114D0 11650 116C0 116D0 116DA 11730 118E0 11950 11BF0 11C50 11D50 11DA0 11F50 16130 16A60 16AC0 16B50 16D70 1CCF0 1D7CE 1D7D8 1D7E2 1D7EC 1D7F6 1E140 1E2F0 1E4F0 1E5F1 1E950 1FBF0";
const PY_CASE_S: &str = "4:34;a:41,61;c:43,63;d:44,64;e:45,65;f:46,66;g:47,67;h:48,68;i:49,69,130,131;k:4B,6B,212A;l:4C,6C;m:4D,6D;n:4E,6E;o:4F,6F;r:52,72;s:53,73,17F;t:54,74;u:55,75;v:56,76;y:59,79";

fn parse_ranges(s: &str) -> Vec<(u32, u32)> {
    s.split(' ')
        .filter_map(|r| r.split_once('-'))
        .filter_map(|(a, b)| {
            Some((
                u32::from_str_radix(a, 16).ok()?,
                u32::from_str_radix(b, 16).ok()?,
            ))
        })
        .collect()
}
static PY_WORD: LazyLock<Vec<(u32, u32)>> = LazyLock::new(|| parse_ranges(PY_WORD_S));
static PY_DIGIT: LazyLock<Vec<(u32, u32)>> = LazyLock::new(|| parse_ranges(PY_DIGIT_S));
static PY_SPACE: LazyLock<Vec<(u32, u32)>> = LazyLock::new(|| parse_ranges(PY_SPACE_S));
static ND_ZEROS: LazyLock<Vec<u32>> = LazyLock::new(|| {
    ND_ZEROS_S
        .split(' ')
        .filter_map(|z| u32::from_str_radix(z, 16).ok())
        .collect()
});
static PY_CASE: LazyLock<Vec<(char, Vec<u32>)>> = LazyLock::new(|| {
    PY_CASE_S
        .split(';')
        .filter_map(|e| {
            let (p, list) = e.split_once(':')?;
            Some((
                p.chars().next()?,
                list.split(',')
                    .filter_map(|c| u32::from_str_radix(c, 16).ok())
                    .collect(),
            ))
        })
        .collect()
});

// ----------------------------------------------------------------- Python character classes
fn in_table(t: &[(u32, u32)], c: char) -> bool {
    let c = c as u32;
    t.binary_search_by(|&(lo, hi)| {
        if hi < c {
            std::cmp::Ordering::Less
        } else if lo > c {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    })
    .is_ok()
}
fn is_space(c: char) -> bool {
    in_table(&PY_SPACE, c)
}
fn class_body(t: &[(u32, u32)]) -> String {
    t.iter()
        .map(|&(a, b)| format!("\\x{{{a:X}}}-\\x{{{b:X}}}"))
        .collect()
}
/// `[...]` class for one letter that matches what Python's `(?i)` matches.
fn ci_letter(c: char) -> String {
    match PY_CASE.iter().find(|(p, _)| *p == c) {
        Some((_, eq)) => format!(
            "[{}]",
            eq.iter()
                .map(|u| format!("\\x{{{u:X}}}"))
                .collect::<String>()
        ),
        None => fancy_regex::escape(&c.to_string()).into_owned(),
    }
}
fn ci_word(w: &str) -> String {
    w.chars().map(ci_letter).collect()
}
fn py_strip(s: &str) -> &str {
    s.trim_matches(is_space)
}
/// Value of one Unicode decimal digit (Python's `int()` / `float()` accept them all).
fn digit_value(c: char) -> Option<u32> {
    let u = c as u32;
    let i = ND_ZEROS.partition_point(|&z| z <= u);
    let zero = *ND_ZEROS.get(i.checked_sub(1)?)?;
    (u - zero < 10 && in_table(&PY_DIGIT, c)).then_some(u - zero)
}
fn ascii_digits(s: &str) -> String {
    s.chars()
        .map(|c| digit_value(c).map_or(c, |d| char::from(b'0' + d as u8)))
        .collect()
}
pub(crate) fn chars_len(s: &str) -> i64 {
    s.chars().count() as i64
}
/// Python slice `s[start:end]` on code points (negative indexes count from the end).
fn py_slice(s: &str, start: i64, end: i64) -> String {
    let n = chars_len(s);
    let norm = |i: i64| if i < 0 { (i + n).max(0) } else { i.min(n) };
    let (a, b) = (norm(start), norm(end));
    if b <= a {
        String::new()
    } else {
        s.chars().skip(a as usize).take((b - a) as usize).collect()
    }
}
fn py_float_mod(a: f64, b: f64) -> f64 {
    let r = a % b;
    if r != 0.0 && ((r < 0.0) != (b < 0.0)) {
        r + b
    } else {
        r
    }
}
pub(crate) fn floor_div(a: i64, b: i64) -> i64 {
    let q = a / b;
    if a % b != 0 && ((a < 0) != (b < 0)) {
        q - 1
    } else {
        q
    }
}
fn tup(v: Vec<Value>) -> Value {
    json!({ "$tuple": v })
}
/// A list, or a Python tuple as it crosses the bridge (`{"$tuple": [...]}`).
fn seq(v: &Value) -> Option<&Vec<Value>> {
    v.as_array()
        .or_else(|| v.get("$tuple").and_then(Value::as_array))
}
fn type_err(what: &str) -> String {
    format!("TypeError: {what}")
}
fn line_parts(v: &Value) -> Result<(i64, String), String> {
    let s = seq(v).ok_or_else(|| type_err("cannot unpack lyric line"))?;
    let ms = s
        .first()
        .and_then(Value::as_i64)
        .ok_or_else(|| type_err("ms must be int"))?;
    let text = s
        .get(1)
        .and_then(Value::as_str)
        .ok_or_else(|| type_err("text must be str"))?;
    Ok((ms, text.to_owned()))
}

// ----------------------------------------------------------------- colours
pub(crate) fn mix_rgb(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [0, 1, 2].map(|i| (a[i] as f64 + (b[i] - a[i]) as f64 * t).trunc() as i64)
}
pub(crate) fn fg_rgb(c: Rgb) -> String {
    format!("\x1b[38;2;{};{};{}m", c[0], c[1], c[2])
}
fn num_text(v: &Value) -> String {
    match v {
        Value::Number(n) if n.is_f64() => {
            let f = n.as_f64().unwrap_or(0.0);
            if f.fract() == 0.0 && f.abs() < 1e16 {
                format!("{f:.1}")
            } else {
                f.to_string()
            }
        }
        other => other.to_string(),
    }
}

/// Port of `rgb` (`lyrics.py:22`).
pub fn rgb(h: Value) -> Result<Value, String> {
    let h = h.as_str().ok_or_else(|| type_err("'rgb' needs a str"))?;
    Ok(tup(rgb_of(h)?.iter().map(|&v| json!(v)).collect()))
}

/// `rgb` on a `#rrggbb` string, as Python's `int(h[i:i + 2], 16)` reads each pair.
pub(crate) fn rgb_of(h: &str) -> Result<Rgb, String> {
    let mut out = [0; 3];
    for (o, i) in out.iter_mut().zip([1, 3, 5]) {
        let p = py_slice(h, i, i + 2);
        let lit = ascii_digits(py_strip(&p)).replace('_', "");
        *o = i64::from_str_radix(&lit, 16)
            .map_err(|_| format!("ValueError: invalid literal for int() with base 16: '{p}'"))?;
    }
    Ok(out)
}

/// Port of `fg` (`lyrics.py:28`).
pub fn fg(c: Value) -> Result<Value, String> {
    let s = seq(&c).ok_or_else(|| type_err("'fg' needs a sequence"))?;
    if s.len() < 3 {
        return Err("IndexError: tuple index out of range".into());
    }
    Ok(json!(format!(
        "\x1b[38;2;{};{};{}m",
        num_text(&s[0]),
        num_text(&s[1]),
        num_text(&s[2])
    )))
}

/// Port of `mix` (`lyrics.py:29`).
pub fn mix(a: Value, b: Value, t: Value) -> Result<Value, String> {
    let (sa, sb) = (
        seq(&a).ok_or_else(|| type_err("a"))?,
        seq(&b).ok_or_else(|| type_err("b"))?,
    );
    let mut out = Vec::new();
    for i in 0..3 {
        let (x, y) = (sa.get(i), sb.get(i));
        let (x, y) = x.zip(y).ok_or("IndexError: tuple index out of range")?;
        let v = match (x.as_i64(), y.as_i64(), t.as_i64()) {
            (Some(x), Some(y), Some(t)) => x + (y - x) * t,
            _ => {
                let f = |v: &Value| v.as_f64().ok_or_else(|| type_err("number expected"));
                (f(x)? + (f(y)? - f(x)?) * f(&t)?).trunc() as i64
            }
        };
        out.push(json!(v));
    }
    Ok(tup(out))
}

/// Port of `centre` (`lyrics.py:30`).
pub fn centre(text: String, cols: i64) -> Result<String, String> {
    let pad = floor_div(cols - chars_len(&text), 2).max(0);
    Ok(" ".repeat(pad as usize) + &text)
}

/// Port of `marquee` (`lyrics.py:34`).
pub fn marquee(text: String, cols: i64, elapsed: f64) -> Result<String, String> {
    let over = chars_len(&text) - cols;
    if over <= 0 {
        return Ok(text);
    }
    let scroll = over as f64 / MARQUEE_SPEED;
    let t = py_float_mod(elapsed, MARQUEE_PAUSE * 2.0 + scroll);
    let off = if t < MARQUEE_PAUSE {
        0
    } else {
        over.min(((t - MARQUEE_PAUSE) * MARQUEE_SPEED).trunc() as i64)
    };
    Ok(py_slice(&text, off, off + cols))
}

// ----------------------------------------------------------------- parsing
/// `str.splitlines()` (no keepends).
fn splitlines(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\r' => {
                if it.peek() == Some(&'\n') {
                    it.next();
                }
                out.push(std::mem::take(&mut cur));
            }
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}'
            | '\u{2029}' => {
                out.push(std::mem::take(&mut cur));
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

static D: LazyLock<String> = LazyLock::new(|| format!("[{}]", class_body(&PY_DIGIT)));
static STAMP_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"\[({d}+):({d}+(?:\.{d}+)?)\]", d = *D)).expect("static pattern")
});
static TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[[^\]]*\]").expect("static pattern"));

/// Port of `parse_lrc` (`lyrics.py:46`).
pub fn parse_lrc(lrc: String) -> Result<Vec<Value>, String> {
    let mut out: Vec<(i64, String)> = Vec::new();
    for raw in splitlines(&lrc) {
        let text = TAG_RE.replace_all(&raw, "");
        let text = py_strip(&text);
        for cap in STAMP_RE.captures_iter(&raw) {
            let cap = cap.map_err(|e| format!("RuntimeError: {e}"))?;
            let (m, s) = (&cap[1], &cap[2]);
            let minutes: f64 = ascii_digits(m)
                .parse::<i64>()
                .map_err(|e| format!("ValueError: {e}"))? as f64;
            let seconds: f64 = ascii_digits(s)
                .parse()
                .map_err(|e| format!("ValueError: {e}"))?;
            let ms = ((minutes * 60.0 + seconds) * 1000.0).trunc() as i64;
            out.push((
                ms,
                if text.is_empty() {
                    "♪".to_owned()
                } else {
                    text.to_owned()
                },
            ));
        }
    }
    out.sort();
    Ok(out
        .into_iter()
        .map(|(ms, t)| tup(vec![json!(ms), json!(t)]))
        .collect())
}

// ----------------------------------------------------------------- titles
static S_CLASS: LazyLock<String> = LazyLock::new(|| class_body(&PY_SPACE));
static W_CLASS: LazyLock<String> = LazyLock::new(|| class_body(&PY_WORD));
/// Python `$` without MULTILINE: end of string, or just before a final newline.
const PY_END: &str = r"(?=\n?\z)";
static HASHTAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("#[^{}]+", *S_CLASS)).expect("static pattern"));
static BRACKET_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\(\[][^\)\]]*[\)\]]").expect("static pattern"));
static NOISE_RE: LazyLock<Regex> = LazyLock::new(|| {
    let words = [
        "official", "lyrics?", "audio", "video", "mv", "hd", "4k", "cover",
    ]
    .map(|w| match w.strip_suffix('?') {
        Some(base) => format!("{}{}?", ci_word(base), ci_letter('s')),
        None => ci_word(w),
    })
    .join("|");
    let w = &*W_CLASS;
    Regex::new(&format!("(?<![{w}])(?:{words})(?![{w}])[^\\n]*{PY_END}")).expect("static pattern")
});
static FEAT_RE: LazyLock<Regex> = LazyLock::new(|| {
    let s = &*S_CLASS;
    let alt = format!(
        "{}\\.?|{}\\.?|{}",
        ci_word("ft"),
        ci_word("feat"),
        ci_word("featuring")
    );
    Regex::new(&format!("[{s}]+(?:{alt})[{s}][^\\n]*{PY_END}")).expect("static pattern")
});
static SPACES_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("[{}]+", *S_CLASS)).expect("static pattern"));

/// Port of `clean_title` (`lyrics.py:60`).
pub fn clean_title(t: String) -> Result<String, String> {
    let t = t.split('|').next().unwrap_or_default();
    let t = HASHTAG_RE.replace_all(t, "");
    let t = BRACKET_RE.replace_all(&t, "");
    let t = NOISE_RE.replace_all(&t, "");
    let t = FEAT_RE.replace_all(&t, "");
    let t = SPACES_RE.replace_all(&t, " ");
    Ok(t.trim_matches(|c| matches!(c, ' ' | '-' | '–' | '—'))
        .to_owned())
}

/// Port of `candidates` (`lyrics.py:69`).
pub fn candidates(artist: String, title: String) -> Result<Value, String> {
    let mut out = vec![(artist.clone(), title.clone())];
    let ct = clean_title(title.clone())?;
    if !ct.is_empty() && ct != title {
        out.push((artist, ct.clone()));
    }
    for sep in [" - ", " – ", " — "] {
        if let Some((a, b)) = ct.split_once(sep) {
            let (a, b) = (py_strip(a).to_owned(), py_strip(b).to_owned());
            out.push((a.clone(), b.clone()));
            out.push((b, a));
            break;
        }
    }
    let mut uniq: Vec<(String, String)> = Vec::new();
    for c in out {
        if !c.1.is_empty() && !uniq.contains(&c) {
            uniq.push(c);
        }
    }
    let pairs = uniq
        .into_iter()
        .map(|(a, t)| tup(vec![json!(a), json!(t)]))
        .collect::<Vec<_>>();
    Ok(tup(vec![
        json!(pairs),
        json!(if ct.is_empty() { title } else { ct }),
    ]))
}

// ----------------------------------------------------------------- textwrap.wrap
const WRAP_WS: &str = "\t\n\x0b\x0c\r ";
static WORDSEP_RE: LazyLock<Regex> = LazyLock::new(|| {
    let w = &*W_CLASS;
    let wp = format!("[{w}!\"'&.,?]");
    let lt = format!("[{}]", letter_class());
    let ws = r"[\t\n\x0b\x0c\r ]";
    let nws = r"[^\t\n\x0b\x0c\r ]";
    Regex::new(&format!(
        "({ws}+|(?<={wp})-{{2,}}(?=[{w}])|{nws}+?(?:-(?:(?<={lt}{{2}}-)|(?<={lt}-{lt}-))(?={lt}-?{lt})|(?={ws}|\\z)|(?<={wp})(?=-{{2,}}[{w}])))"
    ))
    .expect("static pattern")
});
/// Python's `[^\d\W]`: word characters that are not digits.
fn letter_class() -> String {
    let mut out = Vec::new();
    for &(a, b) in PY_WORD.iter() {
        let mut start = None;
        for u in a..=b {
            let is_letter = char::from_u32(u).is_some_and(|c| !in_table(&PY_DIGIT, c));
            match (is_letter, start) {
                (true, None) => start = Some(u),
                (false, Some(s)) => {
                    out.push((s, u - 1));
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(s) = start {
            out.push((s, b));
        }
    }
    class_body(&out)
}
fn expand_tabs(text: &str) -> String {
    let mut out = String::new();
    let mut col = 0usize;
    for c in text.chars() {
        match c {
            '\t' => {
                let n = 8 - col % 8;
                out.push_str(&" ".repeat(n));
                col += n;
            }
            '\n' | '\r' => {
                out.push(c);
                col = 0;
            }
            _ => {
                out.push(c);
                col += 1;
            }
        }
    }
    out
}
fn split_chunks(text: &str) -> Result<Vec<String>, String> {
    let text: String = expand_tabs(text)
        .chars()
        .map(|c| if WRAP_WS.contains(c) { ' ' } else { c })
        .collect();
    let mut chunks = Vec::new();
    let mut last = 0;
    for m in WORDSEP_RE.find_iter(&text) {
        let m = m.map_err(|e| format!("RuntimeError: {e}"))?;
        chunks.push(text[last..m.start()].to_owned());
        chunks.push(m.as_str().to_owned());
        last = m.end();
    }
    chunks.push(text[last..].to_owned());
    Ok(chunks.into_iter().filter(|c| !c.is_empty()).collect())
}
fn blank(s: &str) -> bool {
    py_strip(s).is_empty()
}
fn handle_long_word(
    chunks: &mut Vec<String>,
    cur_line: &mut Vec<String>,
    cur_len: i64,
    width: i64,
) {
    let space_left = if width < 1 { 1 } else { width - cur_len };
    if space_left > 0 {
        let Some(chunk) = chunks.last_mut() else {
            return;
        };
        let chars: Vec<char> = chunk.chars().collect();
        let mut end = space_left;
        if chars.len() as i64 > space_left {
            let lim = (space_left as usize).min(chars.len());
            if let Some(h) = chars[..lim].iter().rposition(|&c| c == '-')
                && h > 0
                && chars[..h].iter().any(|&c| c != '-')
            {
                end = h as i64 + 1;
            }
        }
        let end = (end as usize).min(chars.len());
        cur_line.push(chars[..end].iter().collect());
        *chunk = chars[end..].iter().collect();
    } else if cur_line.is_empty() {
        cur_line.extend(chunks.pop());
    }
}
fn wrap(text: &str, width: i64) -> Result<Vec<String>, String> {
    let mut chunks = split_chunks(text)?;
    if width <= 0 {
        return Err(format!("ValueError: invalid width {width} (must be > 0)"));
    }
    chunks.reverse();
    let mut lines: Vec<String> = Vec::new();
    while !chunks.is_empty() {
        let mut cur_line: Vec<String> = Vec::new();
        let mut cur_len = 0i64;
        if chunks.last().is_some_and(|c| blank(c)) && !lines.is_empty() {
            chunks.pop();
        }
        while let Some(c) = chunks.last() {
            let l = chars_len(c);
            if cur_len + l <= width {
                cur_line.extend(chunks.pop());
                cur_len += l;
            } else {
                break;
            }
        }
        if chunks.last().is_some_and(|c| chars_len(c) > width) {
            handle_long_word(&mut chunks, &mut cur_line, cur_len, width);
        }
        // Python also keeps cur_len up to date here, but only its max_lines path reads it.
        if cur_line.last().is_some_and(|c| blank(c)) {
            cur_line.pop();
        }
        if !cur_line.is_empty() {
            lines.push(cur_line.concat());
        }
    }
    Ok(lines)
}

/// Port of `blocks_for` (`lyrics.py:162`).
pub fn blocks_for(lines: Vec<Value>, width: i64) -> Result<Vec<Value>, String> {
    Ok(blocks(&lines, width)?
        .into_iter()
        .map(|(r, w)| tup(vec![json!(r), json!(w)]))
        .collect())
}
pub(crate) type Blocks = Vec<(i64, Vec<String>)>;
thread_local! {
    /// The last wrap result: the panel redraws 30 times a second with the same lyrics and width.
    static LAST_BLOCKS: std::cell::RefCell<Option<(Vec<Value>, i64, Blocks)>> = const { std::cell::RefCell::new(None) };
}
pub(crate) fn blocks(lines: &[Value], width: i64) -> Result<Blocks, String> {
    let hit = LAST_BLOCKS.with_borrow(|c| {
        c.as_ref()
            .filter(|(l, w, _)| *w == width && l.as_slice() == lines)
            .map(|(_, _, b)| b.clone())
    });
    if let Some(b) = hit {
        return Ok(b);
    }
    let out = wrap_all(lines, width)?;
    LAST_BLOCKS.set(Some((lines.to_vec(), width, out.clone())));
    Ok(out)
}
fn wrap_all(lines: &[Value], width: i64) -> Result<Blocks, String> {
    let mut out = Vec::new();
    let mut row = 0;
    for line in lines {
        let (_, text) = line_parts(line)?;
        let mut wrapped = wrap(&text, width)?;
        if wrapped.is_empty() {
            wrapped.push(String::new());
        }
        let n = wrapped.len() as i64;
        out.push((row, wrapped));
        row += n + 1;
    }
    Ok(out)
}

// ----------------------------------------------------------------- animation + drawing
/// Port of `current_index` (`lyrics.py:171`).
pub fn current_index(lines: Vec<Value>, pos: i64) -> Result<i64, String> {
    let mut idx = -1;
    for (i, line) in lines.iter().enumerate() {
        let (ms, _) = line_parts(line)?;
        if ms <= pos + LEAD_MS {
            idx = i as i64;
        } else {
            break;
        }
    }
    Ok(idx)
}

/// Port of `scroll_target` (`lyrics.py:179`).
pub fn scroll_target(lines: Vec<Value>, idx: i64, cols: i64, rows: i64) -> Result<i64, String> {
    let blocks = blocks(&lines, cols)?;
    let anchor = floor_div(rows - 3, 3).max(1);
    let first = if idx >= 0 {
        blocks
            .get(idx as usize)
            .ok_or("IndexError: list index out of range")?
            .0
    } else {
        0
    };
    Ok(first - anchor)
}

/// Port of `ease` (`lyrics.py:185`). Snapping returns the int target, like Python.
pub fn ease(disp: f64, target: i64) -> Result<Value, String> {
    let disp = disp + (target as f64 - disp) * 0.30;
    Ok(if (target as f64 - disp).abs() < 0.05 {
        json!(target)
    } else {
        json!(disp)
    })
}

/// Port of `render` (`lyrics.py:191`).
#[expect(
    clippy::too_many_arguments,
    reason = "mirrors the Python signature the cases were recorded with"
)]
pub fn render(
    cols: i64,
    rows: i64,
    title: String,
    artist: String,
    lines: Option<Vec<Value>>,
    loading: bool,
    idx: i64,
    prev_idx: i64,
    disp: f64,
    fade_elapsed: f64,
    marquee_elapsed: f64,
) -> Result<String, String> {
    const ASSIGN_ERR: &str = "IndexError: list assignment index out of range";
    let mut screen = vec![String::new(); rows.max(0) as usize];
    let head = format!(
        "{}\x1b[1m{}\x1b[22m",
        fg_rgb(C_TITLE),
        centre(marquee(format!("♪ {title}"), cols, marquee_elapsed)?, cols)?
    );
    *screen.get_mut(0).ok_or(ASSIGN_ERR)? = head;
    if !artist.is_empty() {
        let a = fg_rgb(C_ARTIST) + &centre(marquee(artist, cols, marquee_elapsed)?, cols)?;
        *screen.get_mut(1).ok_or(ASSIGN_ERR)? = a;
    }
    let top = 3;
    let area = rows - top;
    match &lines {
        Some(lines) if !lines.is_empty() => {
            let blocks = blocks(lines, cols)?;
            let off = disp.round_ties_even() as i64;
            let fade = (fade_elapsed / 0.35).min(1.0);
            let fade = fade * fade * (3.0 - 2.0 * fade);
            for (i, (r0, wrapped)) in blocks.iter().enumerate() {
                let (i, d) = (i as i64, i as i64 - idx);
                let (mut col, bold) = if i == idx {
                    (mix_rgb(C_NEXT, C_CUR, fade), true)
                } else if i == prev_idx && fade < 1.0 {
                    (mix_rgb(C_CUR, C_PAST, fade), false)
                } else if i < idx {
                    (C_PAST, false)
                } else {
                    (C_NEXT, false)
                };
                if d != 0 {
                    let strength = if d > 0 { 0.85 } else { 0.80 } - 0.17 * (d.abs() - 1) as f64;
                    col = mix_rgb(C_GLASS, col, if strength > 0.18 { strength } else { 0.18 });
                }
                for (j, text) in wrapped.iter().enumerate() {
                    let y = top + r0 + j as i64 - off;
                    if top <= y && y < rows {
                        let edge = ((y - top + 1) as f64 / EDGE_ROWS as f64)
                            .min((rows - y) as f64 / EDGE_ROWS as f64)
                            .min(1.0);
                        let c = mix_rgb(C_GLASS, col, edge.max(0.0));
                        screen[y as usize] = format!(
                            "{}{}{}\x1b[22m",
                            fg_rgb(c),
                            if bold { "\x1b[1m" } else { "" },
                            centre(text.clone(), cols)?
                        );
                    }
                }
            }
        }
        _ => {
            let msg = if loading || lines.is_none() {
                "Loading lyrics…"
            } else {
                "No synced lyrics for this song"
            };
            let at = (top + floor_div(area, 3).max(0)) as usize;
            *screen.get_mut(at).ok_or(ASSIGN_ERR)? =
                fg_rgb(C_ARTIST) + &centre(msg.to_owned(), cols)?;
        }
    }
    let body: Vec<String> = screen
        .iter()
        .map(|s| format!("\x1b[2K{s}\x1b[0m"))
        .collect();
    Ok(format!("\x1b[H{}", body.join("\r\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_like_python_textwrap() {
        // hyphenated words break after the hyphen; long words are split
        assert_eq!(
            wrap("well-known words", 8).unwrap(),
            ["well-", "known", "words"]
        );
        assert_eq!(wrap("abcdefghij", 4).unwrap(), ["abcd", "efgh", "ij"]);
        // tabs expand to the next multiple of 8, then whitespace collapses at line ends
        assert_eq!(wrap("a\tb", 20).unwrap(), ["a       b"]);
        // a non-breaking space is not whitespace for textwrap
        assert_eq!(
            wrap("no\u{a0}break here", 9).unwrap(),
            ["no\u{a0}break", "here"]
        );
        assert!(wrap("x", 0).is_err());
    }

    #[test]
    fn python_numbers() {
        assert_eq!(digit_value('٣'), Some(3));
        assert_eq!(digit_value('x'), None);
        assert_eq!(floor_div(-7, 2), -4);
        assert_eq!(py_float_mod(-1.0, 4.0), 3.0);
        assert_eq!(2.5_f64.round_ties_even(), 2.0);
        assert_eq!(py_slice("abcdef", 1, -1), "bcde");
    }

    #[test]
    fn python_ignorecase_and_spaces() {
        assert_eq!(
            clean_title("Song (x) OFFİCİAL VIDEO".into()).unwrap(),
            "Song"
        );
        assert!(is_space('\u{1c}'));
        assert!(!is_space('\u{200b}'));
    }
}
