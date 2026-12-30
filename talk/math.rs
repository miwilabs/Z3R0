use super::words::{identifier, number};
use super::{Result, HELP};

// Only a known variable, a checked numeric literal or a whitelisted operator
// can enter a calculation. Arbitrary request text never becomes a call.
pub fn calc(k: &[&str], code: &str) -> Result<String> {
    let last = code
        .lines()
        .rev()
        .find_map(|s| s.trim().split_once(" = ").map(|(name, _)| name));
    let mut terms: Vec<String> = Vec::new();
    let mut rest = k;
    let mut expect = true;
    let mut depth = 0;
    while !rest.is_empty() {
        let (token, used) = match rest {
            ["the" | "my" | "of" | "than" | "by" | "a" | "an", ..] => {
                rest = &rest[1..];
                continue;
            }
            ["is" | "are", ..]
                if rest.len() > 1
                    && matches!(rest[1], ">" | "<" | ">=" | "<=" | "at" | "not" | "exactly") =>
            {
                rest = &rest[1..];
                continue;
            }
            ["at", "least", ..] => (">=", 2),
            ["at", "most", ..] => ("<=", 2),
            [">", "than", "or", "is", "to", ..] => (">=", 4),
            ["<", "than", "or", "is", "to", ..] => ("<=", 4),
            ["not", "is", "to", ..] => ("!=", 3),
            ["not", ..] if !expect => ("!=", 1),
            ["is", "to", ..] => ("==", 2),
            ["is" | "are" | "exactly" | "=", ..] => ("==", 1),
            ["multiplied" | "multiply" | "times" | "x" | "×", ..] if !expect => ("*", 1),
            ["divided" | "divide" | "over" | "÷", ..] => ("/", 1),
            ["mod" | "modulo", ..] => ("%", 1),
            ["it" | "that" | "result", ..] if expect => (
                last.ok_or("Give a number a name first. Try Set score to 3.")?,
                1,
            ),
            [x, "point" | "komma", y, ..] if number(x) && number(y) && expect => {
                terms.push(format!("{x}.{y}"));
                rest = &rest[3..];
                expect = false;
                continue;
            }
            [x, ..] => (*x, 1),
            [] => break,
        };
        rest = &rest[used..];
        match token {
            "(" if expect => {
                depth += 1;
                if depth > 12 {
                    return Err(HELP);
                }
            }
            ")" if !expect && depth > 0 => depth -= 1,
            "-" | "not" if expect => {}
            "+" | "-" | "*" | "/" | "%" | ">" | "<" | "==" | "!=" | ">=" | "<=" | "and" | "or"
                if !expect =>
            {
                if token == "/" {
                    if let Some(n) = terms.last_mut() {
                        if number(n) && !n.contains('.') {
                            n.push_str(".0");
                        }
                    }
                }
                expect = true
            }
            x if expect
                && (number(x)
                    || matches!(x, "true" | "false")
                    || (identifier(x)
                        && code
                            .lines()
                            .any(|s| s.trim().starts_with(&format!("{x} = "))))) =>
            {
                expect = false
            }
            _ => {
                return Err("Try a calculation like 3 plus 4, or use a name you have already set.")
            }
        }
        terms.push(token.to_owned());
    }
    if expect || depth != 0 {
        return Err("Finish the calculation. Try 2 plus 3 times 4.");
    }
    Ok(terms.join(" "))
}

pub fn formula(k: &[&str], code: &str) -> Result<String> {
    let k = k.strip_prefix(&["the"]).unwrap_or(k);
    if let [name, "of", args @ ..] = k {
        if identifier(name)
            && code
                .lines()
                .any(|line| line.starts_with(&format!("function {name}(")))
        {
            return Ok(format!("{name}({})", calc(args, code)?));
        }
    }
    match k {
        ["double" | "twice", x @ ..] => Ok(format!("({}) * 2", calc(x, code)?)),
        ["triple", x @ ..] => Ok(format!("({}) * 3", calc(x, code)?)),
        ["half", x @ ..] => Ok(format!("({}) / 2.0", calc(x, code)?)),
        ["square", x @ ..] => {
            let v = calc(x, code)?;
            Ok(format!("({v}) * ({v})"))
        }
        ["add", x, "and" | "to", y] => calc(&[x, "+", y], code),
        ["subtract", x, "from", y] => calc(&[y, "-", x], code),
        ["multiply", x, "by" | "and" | "with", y] => calc(&[x, "*", y], code),
        ["divide", x, "by", y] => calc(&[x, "/", y], code),
        ["sum", "of", x, "and", y] => calc(&[x, "+", y], code),
        _ => calc(k, code),
    }
}

pub fn condition(k: &[&str], code: &str) -> Result<String> {
    let k = match k {
        [body @ .., "sind" | "is"] => body,
        _ => k,
    };
    match k {
        [x, "is", "even"] => Ok(format!("{} % 2 == 0", calc(&[x], code)?)),
        [x, "is", "odd"] => Ok(format!("{} % 2 != 0", calc(&[x], code)?)),
        _ => calc(k, code),
    }
}
