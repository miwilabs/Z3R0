//! Offline request-to-source writer. Does not participate in compilation.
//! The CLI and browser check a proposed script in the bounded playground
//! before displaying or saving it. The existing draft is read-only input.
mod math;
mod words;
use math::{calc, condition, formula};
use words::{count, identifier, keys, line, number, tokenize, Word};

type Result<T> = std::result::Result<T, &'static str>;
const HELP: &str = "Try Count down from five and say Go! or Say hello three times.";
const EDIT: &str = "Tell me which value to change. Try Change 3 to 5.";
const LONG: &str = "Try a shorter program or split the request into two steps.";

fn indent(s: &str) -> String {
    s.lines()
        .map(|l| format!("  {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn prefix(mut w: &[Word]) -> &[Word] {
    loop {
        let k = keys(w);
        let n = match &k[..] {
            ["please" | "now" | "just" | "," | "then" | "also", ..] => 1,
            ["can", "you", ..] => 2,

            ["make" | "write", "it", "so", "that", ..] => 4,
            ["make" | "write", "it", "so", ..] => 3,
            ["make" | "write", "a" | "1", "simple", "program", "that", ..] => 5,
            ["will", "you", ..] => 2,
            ["i", "want" | "need", "you", "to", ..] => 4,
            ["i", "want" | "need" | "would", "to" | "like", ..] => 3,
            ["i", "want" | "need", ..] => 2,
            ["make" | "write" | "give", "me", ..] => 2,
            ["make" | "write", "a" | "1", "program" | "code", "that" | "to", ..] => 4,
            ["a" | "1", "program" | "code", "that" | "to", ..] => 3,
            ["write" | "make", "code" | "program", "that" | "to", ..] => 3,
            ["make", "it", verb, ..]
                if matches!(*verb, "count" | "print" | "show" | "say" | "repeat") =>
            {
                2
            }
            ["write" | "make", "a" | "1", verb, ..]
                if matches!(
                    *verb,
                    "function" | "countdown" | "loop" | "triangle" | "square"
                ) =>
            {
                2
            }
            ["a" | "1", verb, ..]
                if matches!(
                    *verb,
                    "function" | "countdown" | "loop" | "triangle" | "square"
                ) =>
            {
                1
            }
            _ => return w,
        };
        w = &w[n..];
    }
}
fn action(x: &str) -> bool {
    matches!(
        x,
        "say"
            | "print"
            | "show"
            | "count"
            | "countdown"
            | "set"
            | "add"
            | "calculate"
            | "start"
            | "double"
            | "subtract"
            | "multiply"
            | "divide"
            | "if"
            | "make"
            | "repeat"
            | "change"
            | "draw"
            | "then"
            | "also"
            | "now"
    )
}
fn times<'a>(k: &'a [&'a str]) -> Option<(&'a [&'a str], &'a str)> {
    match k {
        [body @ .., n, "times"] if number(n) => Some((body, n)),
        [body @ .., "twice"] => Some((body, "2")),
        [body @ .., "thrice"] => Some((body, "3")),
        _ => None,
    }
}
fn range(k: &[&str]) -> Result<String> {
    let down = k.contains(&"down") || k.contains(&"countdown");
    let parity = if k.contains(&"even") {
        Some(0)
    } else if k.contains(&"odd") {
        Some(1)
    } else {
        None
    };
    let mut nums = Vec::new();
    let mut step = 1;
    let mut by = false;
    for &word in k {
        match word {
            "by" | "in" => by = true,
            x if number(x) => {
                let n = count(x)?;
                if by {
                    step = n;
                    by = false;
                } else {
                    nums.push(n)
                }
            }
            "numbers" | "number" | "all" | "each" | "every" | "only" | "the" | "count" | "down"
            | "up" | "from" | "to" | "even" | "odd" | "countdown" | "between" | "and" | "me"
            | "back" | "backwards" => {}
            _ => return Err("Try Count from 1 to 10 by 2."),
        }
    }
    if step == 0 || by {
        return Err("Choose a step of at least one.");
    }
    let (a, b) = match nums.as_slice() {
        [a, b] => (*a, *b),
        [a] if down || k.contains(&"from") => (*a, 0),
        [b] => (1, *b),
        [] if down => (5, 0),
        _ => return Err("Where should I start and stop? Try Count from 1 to 10."),
    };
    let desc = a > b;
    let (test, op) = if desc { (">=", "-") } else { ("<=", "+") };
    let show = match parity {
        Some(n) => format!("if number % 2 == {n} then\n  print number\nend"),
        None => "print number".to_owned(),
    };
    Ok(format!(
        "number = {a}\nwhile number {test} {b} do\n{}\n  number = number {op} {step}\nend",
        indent(&show)
    ))
}

fn function(k: &[&str]) -> Result<String> {
    let k = k.strip_prefix(&["called"]).unwrap_or(k);
    let hint = "Try Make a function called double that multiplies a number by 2.";
    let Some((&name, rest)) = k.split_first() else {
        return Err(hint);
    };
    if !identifier(name) {
        return Err(hint);
    }
    let mut args = rest;
    while matches!(
        args.first(),
        Some(&"that" | &"which" | &"returns" | &"return" | &"to" | &"does" | &"should")
    ) {
        args = &args[1..];
    }
    let mut body = Vec::new();
    for &x in args {
        if matches!(x, "a" | "the") {
            continue;
        }
        body.push(match x {
            "number" | "input" | "it" | "x" => "n",
            "squares" => "square",
            _ => x,
        });
    }
    if body.is_empty() && matches!(name, "double" | "triple" | "half" | "square") {
        body.extend([name, "n"]);
    }
    let expression = match body.as_slice() {
        ["multiply", "n", "by" | "with", n] => formula(&["n", "*", n], "n = 0"),
        ["divide", "n", "by", n] => formula(&["n", "/", n], "n = 0"),
        ["add", x, "to", "n"] => formula(&["n", "+", x], "n = 0"),
        _ => formula(&body, "n = 0"),
    }
    .map_err(|_| hint)?;
    Ok(format!("function {name}(n)\n  return {expression}\nend"))
}

fn single(words: &[Word], code: &str, depth: usize) -> Result<String> {
    if depth > 6 {
        return Err(LONG);
    }
    let w = prefix(words);
    let ks = keys(w);
    let k = ks.as_slice();
    let Some(&head) = k.first() else {
        return Err(HELP);
    };
    if head == "if" {
        let pivot = k
            .iter()
            .position(|x| matches!(*x, "then" | "say" | "print" | "show" | ","))
            .ok_or("Try If score is at least 5 then say Win else say Try again.")?;
        let start = pivot + usize::from(matches!(k[pivot], "then" | ","));
        let split = k.iter().position(|x| *x == "else").unwrap_or(k.len());
        if start >= split {
            return Err(HELP);
        }
        let mut finish = split;
        if k[finish - 1] == "," {
            finish -= 1;
        }
        let cond = if pivot == 4 && w[3].quoted && matches!(k[2], "is" | "==" | "=") {
            format!("{} is {}", calc(&k[1..2], code)?, line(&w[3..4])?)
        } else {
            condition(&k[1..pivot], code)?
        };
        let yes = single(&w[start..finish], code, depth + 1)?;
        let mut result = format!("if {cond} then\n{}", indent(&yes));
        if split < k.len() {
            let no = single(&w[split + 1..], code, depth + 1)?;
            result.push_str(&format!("\nelse\n{}", indent(&no)));
        }
        return Ok(result + "\nend");
    }
    if let ["function", body @ ..] = k {
        return function(body);
    }
    if let ["repeat" | "loop", n, "times", body @ ..] = k {
        let n = count(n)?;
        let sub = if matches!(body.first(), Some(&"that" | &"it" | &"do")) {
            4
        } else {
            3
        };
        let inner = if body
            .first()
            .is_some_and(|x| !action(x) && !matches!(*x, "that" | "it" | "do" | ","))
        {
            format!("print {}", line(&w[3..])?)
        } else {
            single(w.get(sub..).ok_or(HELP)?, code, depth + 1)?
        };
        return Ok(format!("repeat {n} times\n{}\nend", indent(&inner)));
    }
    if let Some((body, n)) = times(k) {
        let n = count(n)?;
        let inner = if head == "repeat" && !body.get(1).is_some_and(|x| action(x)) {
            format!("print {}", line(w.get(1..body.len()).ok_or(HELP)?)?)
        } else {
            single(
                &w[usize::from(head == "repeat")..body.len()],
                code,
                depth + 1,
            )?
        };
        return Ok(format!("repeat {n} times\n{}\nend", indent(&inner)));
    }
    let simple = match k {
        ["show" | "print" | "give", "me" | "the", tail @ ..] => tail,
        ["show" | "print", tail @ ..] => tail,
        _ => k,
    };
    let simple = simple.strip_prefix(&["the"]).unwrap_or(simple);
    if let ["first", num, "fibonacci", "numbers"] | [num, "fibonacci", "numbers"] = simple {
        let n = count(num)?;
        if n > 91 {
            return Err("Try up to 91 Fibonacci numbers.");
        }
        return Ok(format!(
            "a = 0\nb = 1\nrepeat {n} times\n  print a\n  next = a + b\n  a = b\n  b = next\nend"
        ));
    }
    if let ["sum", "of" | "the", "numbers", "from", a, "to", b]
    | ["sum", "of", "the", "numbers", "from", a, "to", b]
    | ["sum", "from", a, "to", b]
    | ["add", "numbers", "from", a, "to", b] = simple
    {
        let (a, b) = (count(a)?, count(b)?);
        if b < a {
            return Err("Start with the smaller number.");
        }
        return Ok(format!("total = 0\nnumber = {a}\nwhile number <= {b} do\n  total = total + number\n  number = number + 1\nend\nprint total"));
    }
    if let [x, "times", "table"]
    | ["times", "table", "of" | "for", x]
    | ["multiplication", "table", "of" | "for", x] = simple
    {
        let n = count(x)?;
        return Ok(format!(
            "number = 1\nrepeat 10 times\n  print number * {n}\n  number = number + 1\nend"
        ));
    }
    if matches!(head, "count" | "countdown")
        || (simple.contains(&"from")
            && simple.contains(&"to")
            && simple
                .iter()
                .any(|x| matches!(*x, "numbers" | "even" | "odd")))
    {
        return range(simple);
    }
    if matches!(head, "draw" | "make" | "square" | "triangle") {
        let tail = if matches!(head, "draw" | "make") {
            &k[1..]
        } else {
            k
        };
        let tail = match tail {
            ["a" | "1", xs @ ..] => xs,
            _ => tail,
        };
        if let [shape, "of" | "with", n, "stars" | "rows" | "lines"]
        | [shape, "of", "stars", "with", n, "rows"] = tail
        {
            let n = count(n)? as usize;
            if n > 32 || n == 0 {
                return Err("Choose a size from 1 to 32.");
            }
            match *shape {
                "triangle" => {
                    return Ok((1..=n)
                        .map(|i| format!("print \"{}\"", "*".repeat(i)))
                        .collect::<Vec<_>>()
                        .join("\n"))
                }
                "square" => {
                    return Ok(format!(
                        "repeat {n} times\n  print \"{}\"\nend",
                        "*".repeat(n)
                    ))
                }
                _ => {}
            }
        }
    }
    if let ["how", "much", "are" | "for" | "is", num, _, "at" | "for", price, "each"]
    | ["how", "much", "do", num, _, "cost", "at", price, "each"]
    | [num, _, "at", price, "each"] = k
    {
        if number(num) && number(price) {
            return Ok(format!(
                "items = {num}\nprice = {price}\nprint items * price"
            ));
        }
    }
    if let ["start", "with", amount, name] | ["i", "have", amount, name] = k {
        if number(amount) && identifier(name) {
            return Ok(format!("{name} = {amount}"));
        }
    }
    let assign = match k {
        ["set", "my" | "the", name, "to" | "=" | "is", ..] => Some((*name, 4)),
        ["make" | "set", "a" | "the", "variable", "called", name, "to" | "with" | "=" | "is", ..] => {
            Some((*name, 6))
        }
        ["set", "variable", name, "to" | "=", ..] => Some((*name, 3)),
        ["set" | "make" | "let", name, "to" | "be" | "=" | "is", ..] => Some((*name, 3)),
        ["start", name, "at" | "with", ..] => Some((*name, 3)),
        ["my", name, "is", ..] => Some((*name, 3)),
        [name, "is" | "=", ..] if !matches!(*name, "what" | "how") => Some((*name, 2)),
        _ => None,
    };
    if let Some((name, start)) = assign {
        if !identifier(name) || start >= w.len() {
            return Err("Try Set score to 5.");
        }
        let value = if w[start].quoted || name == "name" {
            line(&w[start..])?
        } else {
            formula(&k[start..], code)?
        };
        return Ok(format!("{name} = {value}"));
    }
    let target = match k {
        ["add", n, "to", "my" | "the", name] => Some((*name, "+", *n)),
        ["add", n, "to", name] => Some((*name, "+", *n)),
        ["subtract", n, "from", name] => Some((*name, "-", *n)),
        ["multiply", name, "by" | "with", n] => Some((*name, "*", *n)),
        ["divide", name, "by", n] => Some((*name, "/", *n)),
        ["increase", name, "by", n] => Some((*name, "+", *n)),
        ["decrease", name, "by", n] => Some((*name, "-", *n)),
        ["add", n] => Some(("it", "+", *n)),
        ["subtract", n] => Some(("it", "-", *n)),
        ["double", name] => Some((*name, "*", "2")),
        _ => None,
    };
    if let Some((name, op, rhs)) = target {
        if !number(name) && name != "(" {
            let name = calc(&[name], code)?;
            if identifier(&name) {
                let val = if op == "/" && number(rhs) && !rhs.contains('.') {
                    format!("{rhs}.0")
                } else {
                    calc(&[rhs], code)?
                };
                return Ok(format!("{name} = {name} {op} {val}"));
            }
        }
    }
    if head == "write" && matches!(k.get(1), Some(&"a" | &"program" | &"code" | &"me")) {
        return Err(HELP);
    }
    if head == "say" || head == "write" {
        let mut body = &w[1..];
        if matches!(k.get(1), Some(&"the"))
            && matches!(k.get(2), Some(&"words" | &"word" | &"message"))
        {
            body = &w[3..];
        }
        if body.len() == 1 && !body[0].quoted && !number(&body[0].key) {
            if let Ok(name) = calc(&[&body[0].key], code) {
                return Ok(format!("print {name}"));
            }
        }
        return Ok(format!("print {}", line(body)?));
    }
    if matches!(head, "show" | "print") {
        if let Ok(value) = formula(simple, code) {
            return Ok(format!("print {value}"));
        }
        if simple.first().is_some_and(|x| number(x))
            || simple
                .iter()
                .any(|x| matches!(*x, "/" | "*" | "+" | "-" | "%" | "(" | ")" | "="))
        {
            return Err(HELP);
        }
        return Ok(format!("print {}", line(&w[k.len() - simple.len()..])?));
    }
    let expr = match k {
        ["what", "is", expr @ ..]
        | ["how", "much", "is", expr @ ..]
        | ["what's", expr @ ..]
        | ["calculate", expr @ ..] => expr,
        _ => k,
    };
    if let Ok(value) = formula(expr, code) {
        return Ok(format!("print {value}"));
    }
    Err(HELP)
}

fn edit(words: &[Word], old: &str) -> Result<Option<String>> {
    let ks = keys(words);
    let mut k = ks.as_slice();
    while matches!(
        k.first(),
        Some(&"now" | &"please" | &"and" | &"then" | &"also")
    ) {
        k = &k[1..];
    }
    let w = &words[words.len() - k.len()..];
    if matches!(k.last(), Some(&"instead" | &"please")) {
        k = &k[..k.len() - 1];
    }
    let once = |prefix: &str, suffix: &str, value: &str| -> Result<Option<String>> {
        let mut edits = 0;
        let lines = old
            .lines()
            .map(|line| {
                // An initial value and its loop update share a name.
                // Change the numeric initializer, never the update expression.
                let matches = line
                    .trim()
                    .strip_prefix(prefix)
                    .and_then(|s| s.strip_suffix(suffix))
                    .is_some_and(|body| {
                        if prefix.ends_with(" = ") {
                            number(body.trim())
                        } else if prefix == "print " {
                            body.starts_with('"')
                        } else {
                            true
                        }
                    });
                if matches {
                    edits += 1;
                    format!(
                        "{}{prefix}{value}{suffix}",
                        &line[..line.len() - line.trim_start().len()]
                    )
                } else {
                    line.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        if edits != 1 {
            return Err(EDIT);
        }
        Ok(Some(lines))
    };
    if let ["make" | "change", "it", "to", n] | ["make", "it", n] = k {
        if number(n) && old.lines().any(|l| l.starts_with("repeat ")) {
            count(n)?;
            return once("repeat ", " times", n);
        }
    }
    if let Some((verb, t)) = times(k) {
        if matches!(
            verb,
            ["make", "it"]
                | ["do", "it" | "that"]
                | ["repeat", "that" | "it"]
                | ["change", "it", "to"]
                | ["repeat"]
                | []
        ) {
            if old.is_empty() {
                return Err(EDIT);
            }
            count(t)?;
            if old.lines().any(|s| s.trim_start().starts_with("repeat ")) {
                return once("repeat ", " times", t);
            }
            return Ok(Some(format!("repeat {t} times\n{}\nend", indent(old))));
        }
    }
    match k {
        ["start" | "begin", "at" | "from", n] | ["make", "it", "start", "at" | "from", n]
            if number(n) =>
        {
            count(n)?;
            once("number = ", "", n)
        }
        ["make", "it", "say", ..]
            if !old.is_empty()
                && old.lines().any(|l| l.trim().starts_with("print \""))
                && !k.contains(&"times")
                && !k.contains(&"and") =>
        {
            let value = line(&w[3..k.len()])?;
            once("print ", "", &value)
        }
        ["change" | "replace", from, "to" | "with", to] if !old.is_empty() => {
            if identifier(from) && number(to) {
                return once(&format!("{from} = "), "", to);
            }
            let (a, b) = if number(from) && number(to) {
                (from.to_string(), to.to_string())
            } else if w[1].quoted && w[3].quoted {
                (line(&w[1..2])?, line(&w[3..4])?)
            } else {
                return Err(EDIT);
            };
            let mut out = String::new();
            let mut found = 0;
            let mut input = old;
            while !input.is_empty() {
                let (len, eligible) = if input.starts_with('"') {
                    let mut escape = false;
                    let mut end = input.len();
                    for (i, c) in input.char_indices().skip(1) {
                        if escape {
                            escape = false;
                            continue;
                        }
                        if c == '\\' {
                            escape = true;
                        }
                        if c == '"' {
                            end = i + 1;
                            break;
                        }
                    }
                    (end, true)
                } else if input.starts_with("//") {
                    (input.find('\n').unwrap_or(input.len()), false)
                } else if input
                    .starts_with(|ch: char| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.'))
                {
                    (
                        input
                            .find(|ch: char| {
                                !ch.is_ascii_alphanumeric() && !matches!(ch, '_' | '.')
                            })
                            .unwrap_or(input.len()),
                        true,
                    )
                } else {
                    (input.chars().next().unwrap().len_utf8(), false)
                };
                let token = &input[..len];
                if eligible && token == a {
                    found += 1;
                    out.push_str(&b);
                } else {
                    out.push_str(token);
                }
                input = &input[len..];
            }
            if found != 1 {
                return Err(EDIT);
            }
            Ok(Some(out))
        }
        ["change" | "replace", ..] => Err(EDIT),
        _ => Ok(None),
    }
}

fn generate(prompt: &str, current: &str) -> Result<String> {
    let mut words = tokenize(prompt)?;
    while words
        .last()
        .is_some_and(|x| matches!(x.key.as_str(), ";" | "," | "please"))
    {
        words.pop();
    }
    if words.is_empty() {
        return Err(HELP);
    }
    if words.last().unwrap().key == "!"
        && words.len() > 1
        && matches!(
            words[words.len() - 2].key.as_str(),
            "times" | "twice" | "thrice" | "#text"
        )
    {
        words.pop();
    }
    // Short spoken arithmetic stories can supply a quantity and a change.
    let mut story = keys(&words);
    while matches!(story.last(), Some(&";")) {
        story.pop();
    }
    if let ["i", "have", a, item, "and" | ";", "i", op, b, tail @ ..] = story.as_slice() {
        let verb = match *op {
            "find" | "get" | "buy" | "win" | "gain" => "+",
            "give" | "lose" | "eat" | "spend" => "-",
            _ => return Err(HELP),
        };
        let tail = match tail {
            [">" | "away", more @ ..] => more,
            _ => tail,
        };
        let tail = match tail {
            [same, more @ ..] if same == item => more,
            _ => tail,
        };
        if identifier(item)
            && number(a)
            && number(b)
            && matches!(
                tail,
                [] | [";", "how", "many", "do", "i", "have"]
                    | [";", "how", "many", "are", "left"]
                    | [";", "how", "many", "do", "i", "have", "left"]
            )
        {
            return Ok(format!(
                "{item} = {a}\n{item} = {item} {verb} {b}\nprint {item}"
            ));
        }
    }
    if let Some(revised) = edit(&words, current)? {
        return Ok(revised);
    }
    let mut input = words.as_slice();
    let k = keys(input);
    let mut append = matches!(k[0], "also" | "then" | "and");
    if matches!(k.as_slice(), ["add", "a" | "another", "line", "that", ..]) {
        append = true;
        input = &input[4..];
    }
    if k[0] == "and" {
        input = &input[1..];
    }
    let mut rest = prefix(input);
    if rest.is_empty() {
        return Err(HELP);
    }
    let keys0 = keys(rest);
    if !current.is_empty() {
        append |= matches!(
            keys0[0],
            "add" | "subtract" | "increase" | "decrease" | "if" | "double" | "divide" | "multiply"
        ) && ((keys0.len() == 2 && !number(keys0[1]))
            || keys0.contains(&"it")
            || keys0.iter().any(|name| {
                current
                    .lines()
                    .any(|s| s.starts_with(&format!("{name} = ")))
            }));
        append |= matches!(keys0[0], "show" | "print" | "say" | "set")
            && (keys0.contains(&"it")
                || keys0.get(1).is_some_and(|name| {
                    current.lines().any(|s| {
                        s.starts_with(&format!("{name} = "))
                            || s.starts_with(&format!("function {name}("))
                    })
                }));
    }
    let mut code = if append {
        current.to_owned()
    } else {
        String::new()
    };
    let mut last = String::new();
    let mut steps = 0;
    while !rest.is_empty() {
        rest = prefix(rest);
        if rest.is_empty() {
            return Err(HELP);
        }
        steps += 1;
        if steps > 16 || code.len() > 4096 {
            return Err(LONG);
        }
        let keys = keys(rest);
        let mut end = keys.len();
        let mut next = end;
        let mut conditional = keys[0] == "if";
        for i in 1..keys.len() {
            if keys[i] == ";" {
                end = i;
                next = i + 1;
                break;
            }
            if conditional && keys[i] == "then" {
                conditional = false;
                continue;
            }
            if matches!(keys[i], "then" | "and" | ",") && keys.get(i + 1).is_some_and(|x| action(x))
            {
                if conditional && keys[i] == "," {
                    conditional = false;
                    continue;
                }
                end = i;
                next = i + 1;
                break;
            }
        }
        if end > 0 && keys[end - 1] == "," {
            end -= 1;
        }
        last = single(&rest[..end], &code, 0)?;
        if !code.is_empty() {
            code.push('\n');
        }
        code.push_str(&last);
        rest = &rest[next..];
        while rest
            .first()
            .is_some_and(|w| matches!(w.key.as_str(), ";" | "," | "and"))
        {
            rest = &rest[1..];
        }
    }
    if !last.contains('\n') {
        if let Some((name, _)) = last.split_once(" = ") {
            if identifier(name) {
                code.push_str(&format!("\nprint {name}"));
            }
        }
    }
    Ok(code)
}

pub fn write(prompt: &str, current: &str) -> Result<String> {
    if current.len() > 4096 || prompt.contains('\0') || current.contains('\0') {
        return Err(LONG);
    }
    let src = generate(prompt, current.trim_end())?;
    if src.is_empty() || src.len() > 4096 {
        return Err(LONG);
    }
    Ok(src)
}
