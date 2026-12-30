//! Lower beginner scripts into the ordinary typed token stream. No rewriting
//! of source strings, extra passes on systems files, or runtime interpreter.
use super::{lex_z0_sys, SysSpan, SysTok, SysTokKind, SysTokKind::*};
use std::collections::HashMap;

type Result<T> = std::result::Result<T, (SysSpan, String)>;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Value {
    Number(usize),
    Text,
}
use Value::*;

#[derive(Clone)]
struct Function {
    params: Vec<Value>,
    result: usize,
}

struct Script {
    input: Vec<SysTok>,
    pos: usize,
    output: Vec<SysTok>,
    locals: Vec<(String, Value)>,
    functions: HashMap<String, Function>,
    result: Option<usize>,
    decimal: Vec<bool>,
    changed: bool,
    decimal_print: bool,
    printed_result: bool,
    text_equal: bool,
}

fn id(s: &str) -> SysTokKind {
    Ident(s.to_owned())
}
macro_rules! emit {
    ($s:ident, $($kind:expr),+ $(,)?) => {{
        let span=$s.here();
        $($s.output.push(SysTok{kind:$kind,span});)+
    }};
}

pub(super) fn lower(tokens: Vec<SysTok>) -> Result<Vec<SysTok>> {
    if !matches!(tokens[0].kind, Ident(_) | Let | If | While) {
        return Ok(tokens);
    }
    let mut s = Script {
        decimal: vec![false; tokens.len()],
        input: tokens,
        pos: 0,
        output: Vec::new(),
        locals: Vec::new(),
        functions: HashMap::new(),
        result: None,
        changed: false,
        decimal_print: false,
        printed_result: false,
        text_equal: false,
    };
    // A later assignment or a call can make an earlier binding decimal.
    // Each pass only promotes slots. Integer programs need one pass.
    for _ in 0..64 {
        s.pos = 0;
        s.output.clear();
        s.functions.clear();
        s.changed = false;
        s.printed_result = false;
        s.decimal_print = false;
        while s.eat_word("function") {
            s.function()?
        }
        emit!(s, Fn, id("main"), LParen, RParen, Arrow, TyI64, LBrace);
        s.block(0, 0)?;
        if s.peek() != &Eof {
            return s.fail("There is no matching block for this end or else.");
        }
        if s.changed {
            continue;
        }
        if !s.printed_result {
            emit!(
                s,
                id("win_exit"),
                LParen,
                Int(0),
                RParen,
                Semi,
                Return,
                Int(0),
                Semi
            );
        }
        emit!(s, RBrace);
        if s.text_equal {
            let mut helper = lex_z0_sys(TEXT_EQUAL)?;
            helper.pop();
            s.output.extend(helper);
        }
        if s.decimal_print {
            let mut helper = lex_z0_sys(DECIMAL_PRINT)?;
            helper.pop();
            s.output.extend(helper);
        }
        emit!(s, Eof);
        return Ok(s.output);
    }
    s.fail("Split this calculation into smaller functions.")
}

// Stored text is immutable: byte length (including newline), bytes, newline.
const TEXT_EQUAL:&str = "fn script_equal(a:i64,b:i64)->i64 { let n=load64(a); if n!=load64(b) { return 0; } let mut i:i64=8; while i<n+8 { if load8(a+i)!=load8(b+i) { return 0; } i=i+1; } return 1; }";

// The caller supplies a private 32-byte scratch area in the PE image.
// Build the line backwards, skipping insignificant fractional zeroes.
const DECIMAL_PRINT:&str = "fn script_decimal(x:i64,p:i64)->i64 { let mut v=x; if v<0 { v=-v; } let mut i=p+31; store8(i,10); let mut n=9; while n>0 { let d=v%10; if d!=0 || i!=p+31 { i=i-1; store8(i,d+48); } v=v/10; n=n-1; } if i!=p+31 { i=i-1; store8(i,46); } i=i-1; store8(i,v%10+48); v=v/10; while v>0 { i=i-1; store8(i,v%10+48); v=v/10; } if x<0 { i=i-1; store8(i,45); } win_print_str(i,p+32-i); return 0; }";

impl Script {
    fn peek(&self) -> &SysTokKind {
        &self.input[self.pos].kind
    }
    fn here(&self) -> SysSpan {
        self.input[self.pos].span
    }
    fn next(&self) -> &SysTokKind {
        &self.input[self.pos + 1].kind
    }
    fn fail<T>(&self, msg: &str) -> Result<T> {
        Err((self.here(), msg.into()))
    }
    fn eat(&mut self, k: SysTokKind) -> bool {
        if self.peek() != &k {
            return false;
        }
        self.pos += 1;
        true
    }
    fn word(&self, name: &str) -> bool {
        matches!(self.peek(),Ident(s) if s==name)
    }
    fn eat_word(&mut self, name: &str) -> bool {
        if !self.word(name) {
            return false;
        }
        self.pos += 1;
        true
    }
    fn need(&mut self, k: SysTokKind, hint: &str) -> Result<()> {
        if !self.eat(k) {
            return self.fail(hint);
        }
        Ok(())
    }
    fn name(&mut self) -> Result<String> {
        match self.peek() {
            Ident(name)
                if !matches!(
                    name.as_str(),
                    "print"
                        | "repeat"
                        | "times"
                        | "function"
                        | "end"
                        | "then"
                        | "do"
                        | "and"
                        | "or"
                        | "not"
                        | "is"
                ) =>
            {
                let name = name.clone();
                self.pos += 1;
                Ok(name)
            }
            _ => self.fail("Choose a name such as score or points."),
        }
    }
    fn local(&self, name: &str) -> Option<Value> {
        self.locals.iter().rev().find(|v| v.0 == name).map(|v| v.1)
    }
    fn function(&mut self) -> Result<()> {
        let result = self.pos;
        let name = self.name()?;
        if self.functions.contains_key(&name) {
            return self.fail("Choose a different function name.");
        }
        self.need(LParen, "Put the inputs in parentheses, like double(n).")?;
        // Private names cannot collide with system primitives or the generated entry point.
        emit!(self, Fn, Ident(format!("$f{name}")), LParen);
        let mut params = Vec::new();
        if self.peek() != &RParen {
            loop {
                if params.len() == 6 {
                    return self.fail("A function can take up to six inputs.");
                }
                let ty = if self.word("text") && matches!(self.next(), Ident(_)) {
                    self.pos += 1;
                    Text
                } else {
                    Number(self.pos)
                };
                let arg = self.name()?;
                if self.local(&arg).is_some() {
                    return self.fail("Each input needs a different name.");
                }
                emit!(self, id(&arg), Colon, TyI64);
                params.push(ty);
                self.locals.push((arg, ty));
                if !self.eat(Comma) {
                    break;
                }
                emit!(self, Comma);
            }
        }
        self.need(RParen, "Finish the inputs with ).")?;
        emit!(self, RParen, Arrow, TyI64, LBrace);
        self.functions.insert(name, Function { params, result });
        self.result = Some(result);
        self.block(1, 0)?;
        self.end()?;
        self.result = None;
        self.locals.clear();
        Ok(())
    }
    fn call(&mut self, level: usize) -> Result<bool> {
        let line = self.here();
        let name = self.name()?;
        let Some(Function { params, result }) = self.functions.get(&name).cloned() else {
            return Err((line, format!("Define function {name} before calling it.")));
        };
        self.need(LParen, "Add ( after the function name.")?;
        emit!(self, Ident(format!("$f{name}")), LParen);
        for (i, ty) in params.iter().enumerate() {
            if i > 0 {
                self.need(Comma, "Separate the inputs with a comma.")?;
                emit!(self, Comma);
            }
            match ty {
                Text => self.text()?,
                Number(slot) => self.bind(*slot, level + 1)?,
            }
        }
        self.need(RParen, "Check the number of inputs and finish with ).")?;
        emit!(self, RParen);
        Ok(self.decimal[result])
    }
    fn is_text(&self) -> bool {
        match self.peek() {
            Str(_) => true,
            Ident(n) => self.next() != &LParen && self.local(n) == Some(Text),
            _ => false,
        }
    }
    fn plain_text(&self) -> bool {
        self.is_text()
            && !matches!(self.next(), EqEq | NotEq)
            && !matches!(self.next(),Ident(n) if n=="is")
    }
    fn text(&mut self) -> Result<()> {
        match self.peek() {
            Str(data) => {
                let mut bytes = ((data.len() + 1) as u64).to_le_bytes().to_vec();
                bytes.extend(data);
                bytes.push(b'\n');
                emit!(self, Str(bytes));
            }
            Ident(n) if self.local(n) == Some(Text) => {
                let v = id(n);
                emit!(self, v);
            }
            _ => return self.fail("Expected text, like \"Hello\"."),
        }
        self.pos += 1;
        Ok(())
    }
    fn bind(&mut self, slot: usize, level: usize) -> Result<()> {
        let at = self.output.len();
        if self.expr(level)? {
            if !self.decimal[slot] {
                self.decimal[slot] = true;
                self.changed = true;
            }
        } else if self.decimal[slot] {
            self.scale(at, self.output.len());
        }
        Ok(())
    }

    // Wrap already validated tokens. No script identifier can contain '$'.
    fn wrap(&mut self, at: usize, end: usize, name: &str) {
        let span = self.output[at].span;
        self.output.insert(end, SysTok { kind: RParen, span });
        self.output.insert(at, SysTok { kind: LParen, span });
        self.output.insert(
            at,
            SysTok {
                kind: id(name),
                span,
            },
        );
    }
    fn scale(&mut self, at: usize, end: usize) {
        if end == at + 1 {
            if let Int(n) = self.output[at].kind {
                if let Some(x) = n.checked_mul(1_000_000_000) {
                    self.output[at].kind = Int(x);
                    return;
                }
            }
        }
        self.wrap(at, end, "$dscale");
    }
    fn expr(&mut self, level: usize) -> Result<bool> {
        self.binary(level, 1, self.pos)
    }
    // Match the systems parser's precedence. Only decimal operations need
    // different tokens. Comparisons and logical operations yield integers.
    fn binary(&mut self, level: usize, min: u8, start: usize) -> Result<bool> {
        if level > 32 {
            return self.fail("Use fewer nested parentheses or calls.");
        }
        if self.pos - start > 256 {
            return self.fail("Split this calculation into shorter steps.");
        }
        let at = self.output.len();
        let mut unary = 0;
        let mut negate = false;
        while self.peek() == &Minus || self.peek() == &Bang || self.word("not") {
            if unary == 32 {
                return self.fail("Use fewer signs.");
            }
            let k = if self.peek() == &Minus {
                Minus
            } else {
                negate = true;
                Bang
            };
            emit!(self, k);
            self.pos += 1;
            unary += 1;
        }
        let mut dec = false;
        if self.is_text() {
            if self.next() == &NotEq {
                emit!(self, Bang);
            }
            emit!(self, id("script_equal"), LParen);
            self.text()?;
            if !(self.eat(EqEq) || self.eat(NotEq) || self.eat_word("is")) {
                return self.fail("Compare two texts with == or !=.");
            }
            emit!(self, Comma);
            self.text()?;
            emit!(self, RParen);
            self.text_equal = true;
        } else {
            match self.peek() {
                LParen => {
                    self.pos += 1;
                    emit!(self, LParen);
                    dec = self.expr(level + 1)?;
                    self.need(RParen, "Close this calculation with ).")?;
                    emit!(self, RParen);
                }
                Decimal(v) => {
                    let n = *v;
                    emit!(self, Int(n));
                    dec = true;
                    self.pos += 1;
                }
                Int(_) | True | False => {
                    self.output.push(self.input[self.pos].clone());
                    self.pos += 1;
                }
                Ident(_) if self.next() == &LParen => dec = self.call(level)?,
                Ident(n) => {
                    let Some(Number(slot)) = self.local(n) else {
                        return self.fail(&format!("Give {n} a value first, like {n} = 5."));
                    };
                    dec = self.decimal[slot];
                    self.output.push(self.input[self.pos].clone());
                    self.pos += 1;
                }
                _ => return self.fail("Expected a number, a name or a calculation."),
            }
        }
        if negate {
            dec = false;
        }
        loop {
            let op = match self.peek() {
                Ident(s) if s == "and" => AndAnd,
                Ident(s) if s == "or" => OrOr,
                Ident(s) if s == "is" => EqEq,
                k => k.clone(),
            };
            let prec = match op {
                OrOr => 1,
                AndAnd => 2,
                Pipe => 3,
                Caret => 4,
                Amp => 5,
                EqEq | NotEq => 6,
                Lt | Le | Gt | Ge => 7,
                Shl | Shr => 8,
                Plus | Minus => 9,
                Star | Slash | Percent => 10,
                _ => break,
            };
            if prec < min {
                break;
            }
            if matches!(op, Slash | Percent) && matches!(self.next(), Int(0) | Decimal(0)) {
                return self.fail("You cannot divide by zero.");
            }
            let mid = self.output.len();
            emit!(self, op.clone());
            self.pos += 1;
            let rhs = self.binary(level, prec + 1, start)?;
            if matches!(op, AndAnd | OrOr) {
                dec = false;
                continue;
            }
            if !dec && !rhs {
                continue;
            }
            let builtin = match op {
                Star if dec != rhs => Some("$dmix"),
                Slash if !rhs => Some("$dwhole"),
                Shl | Shr | Pipe | Caret | Amp => {
                    return self.fail("Use whole numbers for bit operations.")
                }
                _ => {
                    if !rhs {
                        self.scale(mid + 1, self.output.len());
                    }
                    let name = match op {
                        Plus => Some("$dadd"),
                        Minus => Some("$dsub"),
                        Star => Some("$dmul"),
                        Slash => Some("$ddiv"),
                        Percent => Some("$drem"),
                        _ => None,
                    };
                    if name.is_some() {
                        self.output[mid].kind = Comma;
                    }
                    if !dec {
                        self.scale(at, mid);
                    }
                    name
                }
            };
            if let Some(name) = builtin {
                if matches!(name, "$dmix" | "$dwhole") {
                    self.output[mid].kind = Comma;
                }
                self.wrap(at, self.output.len(), name);
                dec = true;
            } else {
                dec = false;
            }
        }
        Ok(dec)
    }
    fn assign(&mut self) -> Result<()> {
        self.eat(Let);
        let slot = self.pos;
        let name = self.name()?;
        self.need(Eq, "Use = to give a name a value.")?;
        let ty = if self.plain_text() {
            Text
        } else {
            Number(slot)
        };
        let prior = self.local(&name);
        if let Some(old) = prior {
            if (old == Text) != (ty == Text) {
                return self.fail("Use a different name when switching between text and numbers.");
            }
            emit!(self, id(&name), Eq);
        } else {
            emit!(self, Let, Mut, id(&name), Colon, TyI64, Eq);
        }
        match prior.unwrap_or(ty) {
            Text => self.text()?,
            Number(s) => self.bind(s, 0)?,
        }
        if prior.is_none() {
            self.locals.push((name, ty))
        }
        emit!(self, Semi);
        Ok(())
    }
    fn print(&mut self, depth: usize) -> Result<()> {
        if self.plain_text() {
            emit!(self, id("win_print_str"), LParen);
            if let Str(data) = self.peek() {
                let mut line = data.clone();
                line.push(b'\n');
                let n = line.len();
                emit!(self, Str(line), Comma, Int(n as i64));
                self.pos += 1;
            } else {
                let name = self.name()?;
                emit!(
                    self,
                    id(&name),
                    Plus,
                    Int(8),
                    Comma,
                    id("load64"),
                    LParen,
                    id(&name),
                    RParen
                );
            }
        } else {
            let at = self.output.len();
            emit!(self, id("$number"), LParen);
            if self.expr(0)? {
                self.output[at].kind = id("script_decimal");
                emit!(self, Comma, id("$buf"), LParen, RParen);
                self.decimal_print = true;
            } else if depth == 0 && self.peek() == &Eof {
                self.output[at].kind = Return;
                self.printed_result = true;
            }
        }
        emit!(self, RParen, Semi);
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        if !self.eat_word("end") {
            return self.fail("Add end to close this block.");
        }
        emit!(self, RBrace);
        Ok(())
    }
    fn block(&mut self, depth: usize, loops: usize) -> Result<()> {
        if depth > 32 {
            return self.fail("Use fewer nested blocks.");
        }
        let saved = self.locals.len();
        let mut counter_declared = false;
        while self.peek() != &Eof && self.peek() != &Else && !self.word("end") {
            if self.eat_word("print") {
                self.print(depth)?;
            } else if self.eat_word("repeat") {
                if loops == 8 {
                    return self.fail("Use at most eight nested repeats.");
                }
                if matches!(self.peek(),Int(n) if !(0..=10000).contains(n))
                    && matches!(self.next(),Ident(n) if n=="times")
                    || self.peek() == &Minus
                {
                    return self.fail("Use a repeat count from 0 to 10000.");
                }
                let counter = || Ident(format!("$loop{loops}"));
                if !counter_declared {
                    emit!(self, Let, Mut, counter(), Colon, TyI64);
                    counter_declared = true;
                } else {
                    emit!(self, counter());
                }
                emit!(self, Eq);
                if self.expr(0)? {
                    return self.fail("Use a whole number of repeats.");
                }
                if !self.eat_word("times") {
                    return self.fail("Write repeat 3 times, then finish with end.");
                }
                emit!(
                    self,
                    Semi,
                    While,
                    counter(),
                    Gt,
                    Int(0),
                    LBrace,
                    counter(),
                    Eq,
                    counter(),
                    Minus,
                    Int(1),
                    Semi
                );
                self.block(depth + 1, loops + 1)?;
                self.end()?;
            } else if self.eat(If) {
                emit!(self, If);
                self.expr(0)?;
                self.eat_word("then");
                emit!(self, LBrace);
                self.block(depth + 1, loops)?;
                if self.eat(Else) {
                    emit!(self, RBrace, Else, LBrace);
                    self.block(depth + 1, loops)?;
                }
                self.end()?;
            } else if self.eat(While) {
                emit!(self, While);
                self.expr(0)?;
                self.eat_word("do");
                emit!(self, LBrace);
                self.block(depth + 1, loops)?;
                self.end()?;
            } else if self.eat(Return) {
                let Some(slot) = self.result else {
                    return self.fail("Use return inside a function. Use print to show a result.");
                };
                emit!(self, Return);
                self.bind(slot, 0)?;
                emit!(self, Semi);
            } else if self.word("function") {
                return self.fail("Put function definitions at the beginning of the file.");
            } else if matches!(self.peek(), Ident(_)) && self.next() == &LParen {
                self.call(0)?;
                emit!(self, Semi);
            } else {
                self.assign()?;
            }
        }
        self.locals.truncate(saved);
        Ok(())
    }
}
