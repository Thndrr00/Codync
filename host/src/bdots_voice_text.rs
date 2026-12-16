#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/kokoroText.ts`
//! (Apache 2.0): text as the voice engine reads it — numbers, money, times, percentages, ordinals and
//! years as words, and words the lexicon lacks read as letters or split into theirs. Only
//! `botInsights` uses this.

/// The ones, in order.
pub const ONES: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];

/// The tens, from twenty.
pub const TENS: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];

/// The scales a number spells with, largest first.
pub const SCALES: [(u64, &str); 4] =
    [(1_000_000_000_000, "trillion"), (1_000_000_000, "billion"), (1_000_000, "million"), (1_000, "thousand")];

/// Ordinals that are not made with `th`.
pub const ORDINALS: [(&str, &str); 5] =
    [("one", "first"), ("two", "second"), ("three", "third"), ("five", "fifth"), ("nine", "ninth")];

/// Money symbols and what each is called.
pub const CURRENCY: [(char, &str, &str); 5] = [
    ('$', "dollar", "dollars"),
    ('€', "euro", "euros"),
    ('£', "pound", "pounds"),
    ('₹', "rupee", "rupees"),
    ('¥', "yen", "yen"),
];

/// The largest whole number spelled by its scales; past it, digit by digit.
pub const SCALE_MAX: u64 = 1_000_000_000_000_000;

/// Longest word read letter by letter.
pub const LETTERS_MAX: u8 = 6;

/// The numbers under a thousand, in words.
pub fn under_1000(mut n: u64) -> String {
    let mut parts: Vec<String> = Vec::new();
    if n >= 100 {
        parts.push(format!("{} hundred", ONES[(n / 100) as usize]));
        n %= 100;
    }
    if n >= 20 {
        let tens = TENS[((n / 10) - 2) as usize];
        parts.push(if n % 10 == 0 { tens.to_owned() } else { format!("{tens} {}", ONES[(n % 10) as usize]) });
    } else if n > 0 || parts.is_empty() {
        parts.push(ONES[n as usize].to_owned());
    }
    parts.join(" ")
}

/// A whole number in words (`1234` → "one thousand two hundred thirty four").
pub fn number_words(n: u64) -> String {
    if n >= SCALE_MAX {
        return n
            .to_string()
            .chars()
            .filter_map(|digit| digit.to_digit(10).map(|d| ONES[d as usize]))
            .collect::<Vec<_>>()
            .join(" ");
    }
    if n < 1000 {
        return under_1000(n);
    }
    let mut rest = n;
    let mut parts: Vec<String> = Vec::new();
    for (size, name) in SCALES {
        if rest >= size {
            parts.push(format!("{} {name}", under_1000(rest / size)));
            rest %= size;
        }
    }
    if rest > 0 {
        parts.push(under_1000(rest));
    }
    parts.join(" ")
}

/// A year in words: "nineteen ninety", "twenty twenty six", "two thousand five".
pub fn year_words(year: u64) -> String {
    if (2000..2010).contains(&year) {
        return number_words(year);
    }
    let hi = year / 100;
    let lo = year % 100;
    if lo == 0 {
        format!("{} hundred", number_words(hi))
    } else if lo < 10 {
        format!("{} oh {}", number_words(hi), ONES[lo as usize])
    } else {
        format!("{} {}", number_words(hi), number_words(lo))
    }
}

/// A number as an ordinal: "twenty first", "twelfth", "hundredth".
pub fn ordinal_words(n: u64) -> String {
    let words = number_words(n);
    let mut parts: Vec<String> = words.split_whitespace().map(str::to_owned).collect();
    let Some(last) = parts.pop() else {
        return words;
    };
    let ordinal = ORDINALS
        .iter()
        .find(|(cardinal, _)| *cardinal == last)
        .map(|(_, ordinal)| (*ordinal).to_owned())
        .unwrap_or_else(|| {
            if let Some(stem) = last.strip_suffix('y') { format!("{stem}ieth") } else { format!("{last}th") }
        });
    parts.push(ordinal);
    parts.join(" ")
}

/// A decimal in words: "3.5" → "three point five"; "1,250" → its whole words.
pub fn decimal_words(text: &str) -> String {
    let cleaned = text.replace(',', "");
    match cleaned.split_once('.') {
        Some((whole, fraction)) => {
            let whole = number_words(whole.parse().unwrap_or(0));
            let digits: Vec<&str> = fraction.chars().filter_map(|c| c.to_digit(10).map(|d| ONES[d as usize])).collect();
            if digits.is_empty() { whole } else { format!("{whole} point {}", digits.join(" ")) }
        }
        None => number_words(cleaned.parse().unwrap_or(0)),
    }
}

/// Whether a character is a money symbol's side.
pub fn currency_name(symbol: char) -> Option<(&'static str, &'static str)> {
    CURRENCY.iter().find(|(found, _, _)| *found == symbol).map(|(_, one, many)| (*one, *many))
}

/// Money in words: `$45` → "forty five dollars"; cents when they are not zero.
pub fn money_words(symbol: char, whole: &str, cents: Option<&str>) -> String {
    match currency_name(symbol) {
        Some((one, many)) => {
            let n: u64 = whole.replace(',', "").parse().unwrap_or(0);
            let main = format!("{} {}", number_words(n), if n == 1 { one } else { many });
            match cents.and_then(|cents| cents.parse::<u64>().ok()).filter(|cents| *cents > 0) {
                Some(cents) => format!("{main} {}", number_words(cents)),
                None => main,
            }
        }
        None => match cents {
            Some(cents) => format!("{whole} {cents}"),
            None => whole.to_owned(),
        },
    }
}

/// A clock time in words: "3:30" → "three thirty"; "10:05" → "ten oh five"; "9:00" → "nine o'clock".
pub fn time_words(hour: u64, minute: u64, half: Option<char>) -> String {
    let half = half.map(|x| format!(" {} m", x.to_ascii_lowercase()));
    let body = if minute == 0 {
        if half.is_some() { number_words(hour) } else { format!("{} o'clock", number_words(hour)) }
    } else if minute < 10 {
        format!("{} oh {}", number_words(hour), ONES[minute as usize])
    } else {
        format!("{} {}", number_words(hour), number_words(minute))
    };
    format!("{body}{}", half.unwrap_or_default())
}

/// A dotted name split into the words it is made of (`GitHub` → `["Git", "Hub"]`), or none.
pub fn split_joined(word: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = word.chars().collect();
    for (index, ch) in chars.iter().enumerate() {
        let previous = index.checked_sub(1).and_then(|at| chars.get(at));
        let next = chars.get(index + 1);
        let boundary = (!current.is_empty())
            && (((previous.is_some_and(|c| c.is_lowercase())) && ch.is_uppercase())
                || (previous.is_some_and(|c| c.is_uppercase())
                    && ch.is_uppercase()
                    && next.is_some_and(|c| c.is_lowercase())));
        if boundary {
            parts.push(std::mem::take(&mut current));
        }
        current.push(*ch);
    }
    if !current.is_empty() {
        parts.push(current);
    }
    parts.retain(|part| !part.is_empty());
    parts
}

/// Whether a bare word is one read letter by letter (two to six capitals, maybe an `s`).
pub fn is_letters_word(word: &str) -> Option<String> {
    let bare = word.strip_suffix('s').unwrap_or(word);
    let capitals = bare.chars().count();
    if (2..=usize::from(LETTERS_MAX)).contains(&capitals) && bare.chars().all(|c| c.is_ascii_uppercase()) {
        Some(bare.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(" "))
    } else {
        None
    }
}

/// A word as the voice reads it: itself when the lexicon has it, else its letters or its parts.
pub fn read_word(word: &str, known: impl Fn(&str) -> bool) -> String {
    let lower = word.to_lowercase().replace('’', "'");
    if known(&lower) {
        return word.to_owned();
    }
    let bare = word.strip_suffix("'s").or_else(|| word.strip_suffix("’s")).unwrap_or(word);
    if bare != word && known(&bare.to_lowercase().replace('’', "'")) {
        return word.to_owned();
    }
    if let Some(letters) = is_letters_word(bare) {
        return letters;
    }
    let parts = split_joined(bare);
    if parts.len() > 1
        && parts.iter().all(|part| {
            known(&part.to_lowercase()) || (part.chars().count() == 1 && part.chars().all(|c| c.is_ascii_uppercase()))
        })
    {
        return parts.join(" ");
    }
    word.to_owned()
}

/// Text as the voice reads it: numbers as words first, then each unknown word.
pub fn voice_text(text: &str, known: impl Fn(&str) -> bool) -> String {
    let spelled = spell_numbers(text);
    let mut out = String::with_capacity(spelled.len());
    let mut current = String::new();
    for ch in spelled.chars() {
        if ch.is_ascii_alphabetic() || ch == '\'' || ch == '’' {
            current.push(ch);
            continue;
        }
        if !current.is_empty() {
            out.push_str(&read_word(&current, &known));
            current.clear();
        }
        out.push(ch);
    }
    if !current.is_empty() {
        out.push_str(&read_word(&current, &known));
    }
    out
}

/// Numbers, money, times, percentages, ordinals and years as words.
pub fn spell_numbers(text: &str) -> String {
    let mut out = spell_money(text);
    out = spell_times(&out);
    out = spell_percents(&out);
    out = spell_ordinals(&out);
    out = spell_years(&out);
    spell_plain_numbers(&out)
}

/// Money as words (`$45`, `$1,200.50`, `₹500`).
fn spell_money(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut index = 0;
    while index < chars.len() {
        let symbol = chars[index];
        if currency_name(symbol).is_none() {
            out.push(symbol);
            index += 1;
            continue;
        }
        let mut at = index + 1;
        if chars.get(at) == Some(&' ') {
            at += 1;
        }
        let start = at;
        while chars.get(at).is_some_and(|c| c.is_ascii_digit() || *c == ',') {
            at += 1;
        }
        if at == start {
            out.push(symbol);
            index += 1;
            continue;
        }
        let whole: String = chars[start..at].iter().collect();
        let mut cents = None;
        if chars.get(at) == Some(&'.') && chars.get(at + 1).is_some_and(char::is_ascii_digit) {
            let mut end = at + 1;
            while chars.get(end).is_some_and(char::is_ascii_digit) && end - at <= 2 {
                end += 1;
            }
            cents = Some(chars[at + 1..end].iter().collect::<String>());
            at = end;
        }
        out.push_str(&money_words(symbol, &whole, cents.as_deref()));
        index = at;
    }
    out
}

/// Times as words (`3:30`, `10:05 pm`, `9:00 a.m.`).
fn spell_times(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        if !chars[index].is_ascii_digit() || (index > 0 && chars[index - 1].is_ascii_digit()) {
            out.push(chars[index]);
            index += 1;
            continue;
        }
        let mut at = index;
        while chars.get(at).is_some_and(char::is_ascii_digit) && at - index < 2 {
            at += 1;
        }
        let hour: String = chars[index..at].iter().collect();
        if chars.get(at) == Some(&':')
            && chars.get(at + 1).is_some_and(char::is_ascii_digit)
            && chars.get(at + 2).is_some_and(char::is_ascii_digit)
        {
            let minute: String = chars[at + 1..at + 3].iter().collect();
            let mut end = at + 3;
            let mut half = None;
            let mut probe = end;
            while chars.get(probe) == Some(&' ') {
                probe += 1;
            }
            if let Some(mark @ ('a' | 'A' | 'p' | 'P')) = chars.get(probe).copied() {
                let mut close = probe + 1;
                if chars.get(close) == Some(&'.') {
                    close += 1;
                }
                if matches!(chars.get(close).map(|c| c.to_ascii_lowercase()), Some('m')) {
                    half = Some(mark);
                    end = close + 1;
                    if chars.get(end) == Some(&'.') {
                        end += 1;
                    }
                }
            }
            out.push_str(&time_words(hour.parse().unwrap_or(0), minute.parse().unwrap_or(0), half));
            index = end;
            continue;
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// Percentages as words.
fn spell_percents(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index].is_ascii_digit() {
            let start = index;
            let mut at = index;
            while chars.get(at).is_some_and(|c| c.is_ascii_digit() || *c == ',') {
                at += 1;
            }
            if chars.get(at) == Some(&'.') && chars.get(at + 1).is_some_and(char::is_ascii_digit) {
                at += 1;
                while chars.get(at).is_some_and(char::is_ascii_digit) {
                    at += 1;
                }
            }
            let mut probe = at;
            while chars.get(probe) == Some(&' ') {
                probe += 1;
            }
            if chars.get(probe) == Some(&'%') {
                let number: String = chars[start..at].iter().collect();
                out.push_str(&format!("{} percent", decimal_words(&number)));
                index = probe + 1;
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// Ordinals as words (`3rd` → "third").
fn spell_ordinals(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index].is_ascii_digit() {
            let start = index;
            let mut at = index;
            while chars.get(at).is_some_and(char::is_ascii_digit) {
                at += 1;
            }
            let suffix: String = chars[at..(at + 2).min(chars.len())].iter().flat_map(|c| c.to_lowercase()).collect();
            if ["st", "nd", "rd", "th"].contains(&suffix.as_str()) {
                let number: String = chars[start..at].iter().collect();
                out.push_str(&ordinal_words(number.parse().unwrap_or(0)));
                index = at + 2;
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// A year on its own as words (`1990`, `2026`), not `1,990` or `2026.5`.
fn spell_years(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index].is_ascii_digit()
            && (index == 0 || (!chars[index - 1].is_ascii_digit() && !matches!(chars[index - 1], ',' | '.')))
        {
            let start = index;
            let mut at = index;
            while chars.get(at).is_some_and(char::is_ascii_digit) {
                at += 1;
            }
            let digits: String = chars[start..at].iter().collect();
            let plain = !chars.get(at).is_some_and(|c| matches!(c, ',' | '.'))
                && !chars.get(at + 1).is_some_and(char::is_ascii_digit);
            let year = digits.len() == 4 && (digits.starts_with("19") || digits.starts_with("20"));
            if plain && year {
                out.push_str(&year_words(digits.parse().unwrap_or(0)));
                index = at;
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// Anything else numeric as words.
fn spell_plain_numbers(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index].is_ascii_digit() && (index == 0 || !chars[index - 1].is_ascii_digit()) {
            let start = index;
            let mut at = index;
            while chars.get(at).is_some_and(|c| c.is_ascii_digit() || *c == ',') {
                at += 1;
            }
            if chars.get(at) == Some(&'.') && chars.get(at + 1).is_some_and(char::is_ascii_digit) {
                at += 1;
                while chars.get(at).is_some_and(char::is_ascii_digit) {
                    at += 1;
                }
            }
            let number: String = chars[start..at].iter().collect();
            out.push_str(&decimal_words(&number));
            index = at;
            continue;
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// A voice row for the card.
pub fn voice_row(text: &str, spoken: &str) -> Value {
    json!({
        "text": crate::bdots_agent_input::clip(text, 120),
        "spoken": crate::bdots_agent_input::clip(spoken, 160),
        "words": word_count(spoken),
        "seconds": seconds(spoken),
    })
}

/// How many words a reading has.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Whether a reading still has digits (nothing left unspelled).
pub fn has_digits(text: &str) -> bool {
    text.chars().any(|c| c.is_ascii_digit())
}

/// Roughly how a reading sounds, in seconds (about 165 words a minute).
pub fn seconds(text: &str) -> u64 {
    ((word_count(text) as u64) * 60).div_ceil(165)
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(spoken: usize, letters: usize, seconds: u64) -> Vec<(&'static str, String)> {
    vec![
        ("words", count_label(spoken)),
        ("letters", count_label(letters)),
        ("seconds", count_label(usize::try_from(seconds).unwrap_or(usize::MAX))),
        ("max", count_label(LETTERS_MAX as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(ONES.len(), 20);
        assert_eq!(TENS.len(), 8);
        assert_eq!(SCALES.len(), 4);
        assert_eq!(ORDINALS.len(), 5);
        assert_eq!(CURRENCY.len(), 5);
        assert_eq!(LETTERS_MAX, 6);
        assert_eq!(under_1000(0), "zero");
        assert_eq!(under_1000(7), "seven");
        assert_eq!(under_1000(13), "thirteen");
        assert_eq!(under_1000(20), "twenty");
        assert_eq!(under_1000(42), "forty two");
        assert_eq!(under_1000(100), "one hundred");
        assert_eq!(under_1000(365), "three hundred sixty five");
        assert_eq!(number_words(1_234), "one thousand two hundred thirty four");
        assert_eq!(number_words(1_000_000), "one million");
        assert_eq!(number_words(2_000_003), "two million three");
        assert_eq!(
            number_words(SCALE_MAX),
            "one zero zero zero zero zero zero zero zero zero zero zero zero zero zero zero"
        );
        assert_eq!(year_words(1990), "nineteen ninety");
        assert_eq!(year_words(2026), "twenty twenty six");
        assert_eq!(year_words(2005), "two thousand five");
        assert_eq!(year_words(1900), "nineteen hundred");
        assert_eq!(year_words(1905), "nineteen oh five");
        assert_eq!(ordinal_words(1), "first");
        assert_eq!(ordinal_words(2), "second");
        assert_eq!(ordinal_words(12), "twelfth");
        assert_eq!(ordinal_words(20), "twentieth");
        assert_eq!(ordinal_words(23), "twenty third");
        assert_eq!(ordinal_words(100), "one hundredth");
        assert_eq!(decimal_words("3.5"), "three point five");
        assert_eq!(decimal_words("1,250"), "one thousand two hundred fifty");
        assert_eq!(decimal_words("7"), "seven");
    }

    #[test]
    fn money_and_times() {
        assert_eq!(money_words('$', "45", None), "forty five dollars");
        assert_eq!(money_words('$', "1", None), "one dollar");
        assert_eq!(money_words('$', "1,200", Some("50")), "one thousand two hundred dollars fifty");
        assert_eq!(money_words('¥', "500", Some("00")), "five hundred yen");
        assert_eq!(money_words('?', "5", None), "5");
        assert_eq!(money_words('?', "5", Some("25")), "5 25");
        assert_eq!(time_words(3, 30, None), "three thirty");
        assert_eq!(time_words(10, 5, None), "ten oh five");
        assert_eq!(time_words(9, 0, None), "nine o'clock");
        assert_eq!(time_words(9, 0, Some('a')), "nine a m");
        assert_eq!(time_words(3, 30, Some('P')), "three thirty p m");
    }

    #[test]
    fn words() {
        assert_eq!(split_joined("GitHub"), ["Git", "Hub"]);
        assert_eq!(split_joined("iPhone"), ["i", "Phone"]);
        assert_eq!(split_joined("APIKey"), ["API", "Key"]);
        assert_eq!(split_joined("plain"), ["plain"]);
        assert_eq!(is_letters_word("API").as_deref(), Some("A P I"));
        assert_eq!(is_letters_word("PDFs").as_deref(), Some("P D F"));
        assert!(is_letters_word("ALLCAPSANDLONG").is_none());
        assert!(is_letters_word("lower").is_none());
        let known = |word: &str| matches!(word, "git" | "hub" | "phone" | "i" | "api" | "key" | "the");
        assert_eq!(read_word("the", known), "the");
        assert_eq!(read_word("GitHub", known), "Git Hub");
        assert_eq!(read_word("API", &|_: &str| false), "A P I");
        assert_eq!(read_word("theirs", &|word: &str| word == "theirs"), "theirs");
        assert_eq!(read_word("Ada's", &|word: &str| word == "ada"), "Ada's");
    }

    #[test]
    fn spelling() {
        assert_eq!(spell_numbers("Call at 3:30 pm"), "Call at three thirty p m");
        assert_eq!(spell_numbers("It costs $45"), "It costs forty five dollars");
        assert_eq!(spell_numbers("Up 12% this year"), "Up twelve percent this year");
        assert_eq!(spell_numbers("The 3rd item"), "The third item");
        assert_eq!(spell_numbers("In 1990 we began"), "In nineteen ninety we began");
        assert_eq!(spell_numbers("Room 12"), "Room twelve");
        let spoken = voice_text("The API ships in 1990 at $5", |_| false);
        assert!(spoken.contains("A P I"));
        assert!(spoken.contains("nineteen ninety"));
        assert!(spoken.contains("five dollars"));
        assert!(!has_digits(&spell_numbers("Version 2 of 2026 at 10:05")));
        assert_eq!(word_count("a b c"), 3);
        assert_eq!(seconds("a b c"), 1);
        let row = voice_row("Room 12", "Room twelve");
        assert_eq!(row["words"], 2);
        assert_eq!(row["seconds"], 1);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(3, 1, 2).len(), 4);
    }
}
