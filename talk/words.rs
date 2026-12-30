//! Tokenize the request separately from Z3R0. Quoted text never becomes code.
use super::{Result, HELP};

#[derive(Clone, Debug)]
pub struct Word {
    pub key: String,
    pub raw: String,
    pub quoted: bool,
}

fn key(raw: &str) -> String {
    let lower = raw.to_lowercase();
    let key = match lower.as_str() {
        "zero" | "null" => "0",
        "one" | "eins" | "ein" | "eine" | "einen" => "1",
        "two" | "zwei" => "2",
        "three" | "drei" => "3",
        "four" | "vier" => "4",
        "five" | "fünf" | "fuenf" => "5",
        "six" | "sechs" => "6",
        "seven" | "sieben" => "7",
        "eight" | "acht" => "8",
        "nine" | "neun" => "9",
        "ten" | "zehn" => "10",
        "eleven" | "elf" => "11",
        "twelve" | "zwölf" => "12",
        "thirteen" | "dreizehn" => "13",
        "fourteen" | "vierzehn" => "14",
        "fifteen" | "fünfzehn" => "15",
        "sixteen" | "sechzehn" => "16",
        "seventeen" | "siebzehn" => "17",
        "eighteen" | "achtzehn" => "18",
        "nineteen" | "neunzehn" => "19",
        "twenty" | "zwanzig" => "20",
        "thirty" | "dreißig" => "30",
        "forty" | "vierzig" => "40",
        "fifty" | "fünfzig" => "50",
        "hundred" | "hundert" => "100",
        "bitte" => "please",
        "can" | "could" | "would" | "kannst" => "can",
        "du" => "you",
        "schreib" | "schreibe" => "write",
        "mach" | "mache" | "create" | "build" => "make",
        "draws" | "zeichne" | "zeichnest" => "draw",
        "dreieck" => "triangle",
        "quadrat" => "square",
        "sterne" | "sternen" => "stars",
        "zeilen" => "rows",
        "punktezahl" | "points" => "score",
        "noch" => "another",
        "alle" => "all",
        "reihe" => "table",
        "programm" | "script" => "program",
        "das" | "which" => "that",
        "ist" | "equals" | "equal" => "is",
        "sag" | "sage" | "says" | "shout" | "yell" => "say",
        "drucke" | "gib" | "prints" => "print",
        "zeig" | "zeige" | "display" | "shows" | "list" => "show",
        "und" => "and",
        "dann" => "then",
        "auch" => "also",
        "jetzt" | "nun" => "now",
        "wiederhole" | "repeats" => "repeat",
        "mal" | "times" => "times",
        "zweimal" => "twice",
        "dreimal" => "thrice",
        "zähl" | "zähle" | "zaehle" | "counts" | "counting" => "count",
        "rückwärts" | "runter" | "herunter" | "backwards" => "down",
        "hoch" => "up",
        "von" => "from",
        "bis" => "to",
        "zahlen" => "numbers",
        "gerade" | "geraden" => "even",
        "ungerade" | "ungeraden" => "odd",
        "setz" | "setze" | "sets" => "set",
        "auf" | "zu" => "to",
        "punkte" | "punktzahl" => "score",
        "starte" | "begin" => "start",
        "mit" => "with",
        "ändere" | "aendere" => "change",
        "wenn" | "falls" => "if",
        "sonst" | "otherwise" => "else",
        "mindestens" => ">=",
        "höchstens" => "<=",
        "größer" | "greater" | "higher" | "bigger" | "more" | "above" => ">",
        "kleiner" | "lower" | "less" | "below" => "<",
        "als" => "than",
        "addiere" | "adds" => "add",
        "subtrahiere" | "subtracts" => "subtract",
        "multipliziere" | "multiplies" => "multiply",
        "teile" | "divides" => "divide",
        "plus" => "+",
        "minus" => "-",
        "durch" => "divided",
        "verdopple" | "verdoppele" | "doubles" => "double",
        "halbiere" | "halves" => "half",
        "funktion" => "function",
        "namens" | "named" => "called",
        "gibt" => "gives",
        "rechne" | "berechne" | "solve" | "compute" => "calculate",
        "was" => "what",
        "soll" => "should",
        "die" | "den" => "the",
        "es" => "it",

        _ => return lower,
    };
    key.to_owned()
}

pub fn tokenize(input: &str) -> Result<Vec<Word>> {
    if input.len() > 1024 {
        return Err("Try a shorter request, up to 1,024 bytes.");
    }
    let mut chars = input.chars().peekable();
    let mut out = Vec::new();
    while let Some(c) = chars.next() {
        if c == '\r' || c == ':' || c == '?' || (c.is_whitespace() && c != '\n') {
            continue;
        }
        if out.len() >= 160 {
            return Err("Try fewer words at once.");
        }
        let mut quoted = false;
        let mut raw = String::new();
        if matches!(c, '"' | '“' | '„' | '«' | '\'' | '‘') {
            quoted = true;
            let mut closed = false;
            while let Some(ch) = chars.next() {
                if matches!(
                    (c, ch),
                    ('"', '"')
                        | ('“', '”')
                        | ('„', '“')
                        | ('„', '”')
                        | ('«', '»')
                        | ('\'', '\'')
                        | ('‘', '’')
                ) {
                    closed = true;
                    break;
                }
                if ch == '\\' && matches!(chars.peek(), Some('"' | '\\' | '\'')) {
                    raw.push(chars.next().unwrap());
                } else {
                    raw.push(ch);
                }
            }
            if !closed {
                return Err("Close the quotation marks around your words.");
            }
        } else if c.is_ascii_digit()
            || (c == '.' && chars.peek().is_some_and(|x| x.is_ascii_digit()))
        {
            raw.push(c);
            while chars.peek().is_some_and(|x| x.is_ascii_digit()) {
                raw.push(chars.next().unwrap());
            }
            if c != '.'
                && matches!(chars.peek(), Some('.' | ','))
                && chars.clone().nth(1).is_some_and(|x| x.is_ascii_digit())
            {
                chars.next();
                raw.push('.');
                while chars.peek().is_some_and(|x| x.is_ascii_digit()) {
                    raw.push(chars.next().unwrap());
                }
            }
        } else if c.is_alphabetic() || c == '_' {
            raw.push(c);
            while chars
                .peek()
                .is_some_and(|x| x.is_alphanumeric() || matches!(x, '_' | '\'' | '’'))
            {
                raw.push(chars.next().unwrap());
            }
        } else if matches!(c, ';' | '.' | '\n') {
            raw.push(';');
        } else {
            raw.push(c);
            if matches!(c, '>' | '<' | '=' | '!') && chars.peek() == Some(&'=') {
                raw.push(chars.next().unwrap());
            }
        }
        let k = if quoted { "#text".into() } else { key(&raw) };
        out.push(Word {
            raw,
            key: k,
            quoted,
        });
    }
    if out.is_empty() {
        return Err(HELP);
    }
    Ok(out)
}

pub fn keys(w: &[Word]) -> Vec<&str> {
    w.iter().map(|v| v.key.as_str()).collect()
}
pub fn quote(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    )
}
pub fn line(w: &[Word]) -> Result<String> {
    if w.is_empty() {
        return Err("What should I say? Try Say hello three times.");
    }
    let mut text = String::new();
    for token in w {
        if !text.is_empty() && !matches!(token.key.as_str(), "," | "!" | "." | "?" | "’s") {
            text.push(' ');
        }
        text.push_str(&token.raw);
    }
    Ok(quote(&text))
}
pub fn number(x: &str) -> bool {
    !x.is_empty()
        && x != "."
        && x.bytes().all(|c| c.is_ascii_digit() || c == b'.')
        && x.matches('.').count() <= 1
}
pub fn count(x: &str) -> Result<u32> {
    x.parse::<u32>()
        .ok()
        .filter(|n| *n <= 1000)
        .ok_or("Use a whole number from 0 to 1000.")
}
pub fn identifier(s: &str) -> bool {
    s.len() <= 40
        && s.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        && !matches!(
            s,
            "print"
                | "repeat"
                | "if"
                | "then"
                | "else"
                | "end"
                | "function"
                | "let"
                | "return"
                | "while"
                | "do"
                | "times"
                | "fn"
                | "struct"
                | "is"
                | "and"
                | "or"
                | "not"
                | "true"
                | "false"
        )
}
