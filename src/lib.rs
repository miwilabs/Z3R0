mod simple;
use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SysSpan {
    pub line: usize,
    pub col: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SysTokKind {
    Fn,
    Struct,
    Sizeof,
    Let,
    Mut,
    If,
    Else,
    While,
    Return,
    True,
    False,
    TyI64,
    TyBool,
    At,
    Ident(String),
    Int(i64),
    Decimal(i64),
    Str(Vec<u8>),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Shl,
    Shr,
    Amp,
    Pipe,
    Caret,
    EqEq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    AndAnd,
    OrOr,
    Bang,
    Eq,
    Arrow,
    Colon,
    Semi,
    Comma,
    Dot,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Eof,
}

#[derive(Clone, Debug)]
pub struct SysTok {
    pub kind: SysTokKind,
    pub span: SysSpan,
}

pub fn lex_z0_sys(src: &str) -> Result<Vec<SysTok>, (SysSpan, String)> {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut col = 1usize;
    let mut toks = Vec::new();

    while i < n {
        let b = bytes[i];
        if b == b' ' || b == b'\t' || b == b'\r' {
            i += 1;
            col += 1;
            continue;
        }
        if b == b'\n' {
            i += 1;
            line += 1;
            col = 1;
            continue;
        }
        if b == b'/' && i + 1 < n && bytes[i + 1] == b'/' {
            while i < n && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        let span = SysSpan { line, col };

        // Dot remains field access in typed source. Short scripts accept
        // digits on both sides or a leading point, as in .25.
        if (b.is_ascii_digit() || b == b'.')
            && matches!(
                toks.first(),
                Some(SysTok {
                    kind: SysTokKind::Ident(_)
                        | SysTokKind::Let
                        | SysTokKind::If
                        | SysTokKind::While,
                    ..
                })
            )
        {
            let mut point = i;
            while point < n && (bytes[point].is_ascii_digit() || bytes[point] == b'_') {
                point += 1;
            }
            if bytes.get(point) == Some(&b'.')
                && bytes.get(point + 1).is_some_and(u8::is_ascii_digit)
            {
                let mut end = point + 1;
                let mut value = 0i64;
                let too_big = || {
                    (
                        span,
                        "Use a decimal between -9223372036.854775807 and 9223372036.854775807."
                            .to_string(),
                    )
                };
                for c in bytes[i..point].iter().filter(|c| **c != b'_') {
                    value = value
                        .checked_mul(10)
                        .and_then(|v| v.checked_add((c - b'0') as i64))
                        .ok_or_else(too_big)?;
                }
                for _ in 0..9 {
                    let mut digit = 0;
                    if end < n && bytes[end].is_ascii_digit() {
                        digit = (bytes[end] - b'0') as i64;
                        end += 1;
                    }
                    value = value
                        .checked_mul(10)
                        .and_then(|v| v.checked_add(digit))
                        .ok_or_else(too_big)?;
                }
                if bytes
                    .get(end)
                    .is_some_and(|c| c.is_ascii_digit() || *c == b'.' || *c == b'_')
                {
                    return Err((
                        span,
                        "Use one decimal point and up to nine digits after it.".into(),
                    ));
                }
                toks.push(SysTok {
                    kind: SysTokKind::Decimal(value),
                    span,
                });
                col += end - i;
                i = end;
                continue;
            }
        }

        // String literal `"..."`
        if b == b'"' {
            i += 1;
            col += 1;
            let mut out = Vec::new();
            let mut closed = false;
            while i < n {
                let c = bytes[i];
                if c == b'"' {
                    i += 1;
                    col += 1;
                    closed = true;
                    break;
                }
                if c == b'\\' && i + 1 < n {
                    let esc = bytes[i + 1];
                    let val = match esc {
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        b'0' => 0,
                        b'\\' => b'\\',
                        b'"' => b'"',
                        other => other,
                    };
                    out.push(val);
                    i += 2;
                    col += 2;
                } else {
                    if c == b'\n' {
                        line += 1;
                        col = 1;
                    } else {
                        col += 1;
                    }
                    out.push(c);
                    i += 1;
                }
            }
            if !closed {
                return Err((span, "unterminated string literal".to_string()));
            }
            toks.push(SysTok {
                kind: SysTokKind::Str(out),
                span,
            });
            continue;
        }

        // Character literal `'a'` -> Int(97)
        if b == b'\'' {
            i += 1;
            col += 1;
            if i >= n {
                return Err((span, "unterminated char literal".to_string()));
            }
            let ch = if bytes[i] == b'\\' && i + 1 < n {
                let esc = bytes[i + 1];
                i += 2;
                col += 2;
                match esc {
                    b'n' => b'\n',
                    b'r' => b'\r',
                    b't' => b'\t',
                    b'0' => 0,
                    b'\\' => b'\\',
                    b'\'' => b'\'',
                    b'"' => b'"',
                    other => other,
                }
            } else {
                let v = bytes[i];
                i += 1;
                col += 1;
                v
            };
            if i >= n || bytes[i] != b'\'' {
                return Err((span, "expected closing `'` for char literal".to_string()));
            }
            i += 1;
            col += 1;
            toks.push(SysTok {
                kind: SysTokKind::Int(ch as i64),
                span,
            });
            continue;
        }

        // Two-character tokens
        if i + 1 < n {
            let two = (b, bytes[i + 1]);
            let tk = match two {
                (b'-', b'>') => Some(SysTokKind::Arrow),
                (b'=', b'=') => Some(SysTokKind::EqEq),
                (b'!', b'=') => Some(SysTokKind::NotEq),
                (b'<', b'=') => Some(SysTokKind::Le),
                (b'>', b'=') => Some(SysTokKind::Ge),
                (b'<', b'<') => Some(SysTokKind::Shl),
                (b'>', b'>') => Some(SysTokKind::Shr),
                (b'&', b'&') => Some(SysTokKind::AndAnd),
                (b'|', b'|') => Some(SysTokKind::OrOr),
                _ => None,
            };
            if let Some(kind) = tk {
                toks.push(SysTok { kind, span });
                i += 2;
                col += 2;
                continue;
            }
        }

        let single = match b {
            b'@' => Some(SysTokKind::At),
            b'+' => Some(SysTokKind::Plus),
            b'-' => Some(SysTokKind::Minus),
            b'*' => Some(SysTokKind::Star),
            b'/' => Some(SysTokKind::Slash),
            b'%' => Some(SysTokKind::Percent),
            b'&' => Some(SysTokKind::Amp),
            b'|' => Some(SysTokKind::Pipe),
            b'^' => Some(SysTokKind::Caret),
            b'<' => Some(SysTokKind::Lt),
            b'>' => Some(SysTokKind::Gt),
            b'!' => Some(SysTokKind::Bang),
            b'=' => Some(SysTokKind::Eq),
            b':' => Some(SysTokKind::Colon),
            b';' => Some(SysTokKind::Semi),
            b',' => Some(SysTokKind::Comma),
            b'.' => Some(SysTokKind::Dot),
            b'(' => Some(SysTokKind::LParen),
            b')' => Some(SysTokKind::RParen),
            b'{' => Some(SysTokKind::LBrace),
            b'}' => Some(SysTokKind::RBrace),
            b'[' => Some(SysTokKind::LBracket),
            b']' => Some(SysTokKind::RBracket),
            _ => None,
        };
        if let Some(kind) = single {
            toks.push(SysTok { kind, span });
            i += 1;
            col += 1;
            continue;
        }

        // Hex or decimal integer literal
        if b.is_ascii_digit() {
            let start = i;
            if b == b'0' && i + 1 < n && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
                i += 2;
                col += 2;
                let hex_start = i;
                while i < n && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
                    i += 1;
                    col += 1;
                }
                let raw: String = src[hex_start..i].chars().filter(|&c| c != '_').collect();
                let val = u64::from_str_radix(&raw, 16)
                    .map_err(|_| (span, format!("invalid hex literal `0x{raw}`")))?
                    as i64;
                toks.push(SysTok {
                    kind: SysTokKind::Int(val),
                    span,
                });
                continue;
            }
            while i < n && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                i += 1;
                col += 1;
            }
            let raw: String = src[start..i].chars().filter(|&c| c != '_').collect();
            let val = raw
                .parse::<i64>()
                .map_err(|_| (span, format!("invalid i64 literal `{raw}`")))?;
            toks.push(SysTok {
                kind: SysTokKind::Int(val),
                span,
            });
            continue;
        }

        // Identifier / keyword
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            while i < n && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
                col += 1;
            }
            let word = &src[start..i];
            let kind = match word {
                "fn" => SysTokKind::Fn,
                "struct" => SysTokKind::Struct,
                "sizeof" => SysTokKind::Sizeof,
                "let" => SysTokKind::Let,
                "mut" => SysTokKind::Mut,
                "if" => SysTokKind::If,
                "else" => SysTokKind::Else,
                "while" => SysTokKind::While,
                "return" => SysTokKind::Return,
                "true" => SysTokKind::True,
                "false" => SysTokKind::False,
                "i64" => SysTokKind::TyI64,
                "bool" => SysTokKind::TyBool,
                _ => SysTokKind::Ident(word.to_string()),
            };
            toks.push(SysTok { kind, span });
            continue;
        }

        return Err((span, format!("unexpected character `{}`", b as char)));
    }
    toks.push(SysTok {
        kind: SysTokKind::Eof,
        span: SysSpan { line, col },
    });
    Ok(toks)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SysType {
    I64,
    Bool,
    Struct(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SysBinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Shl,
    Shr,
    BitAnd,
    BitOr,
    BitXor,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SysUnOp {
    Neg,
    Not,
}

#[derive(Clone, Debug)]
pub enum SysExpr {
    Int(i64, SysSpan),
    Bool(bool, SysSpan),
    Str(Vec<u8>, SysSpan),
    Var(String, SysSpan),
    Sizeof(String, SysSpan),
    Unary(SysUnOp, Box<SysExpr>, SysSpan),
    Binary(SysBinOp, Box<SysExpr>, Box<SysExpr>, SysSpan),
    Call(String, Vec<SysExpr>, SysSpan),
    Index(Box<SysExpr>, Box<SysExpr>, SysSpan),
    Field(Box<SysExpr>, String, SysSpan),
}

#[derive(Clone, Debug)]
pub enum SysStmt {
    Let {
        name: String,
        mutable: bool,
        ty: Option<SysType>,
        init: SysExpr,
        span: SysSpan,
    },
    Assign {
        name: String,
        value: SysExpr,
        span: SysSpan,
    },
    FieldAssign {
        base: String,
        field: String,
        value: SysExpr,
        span: SysSpan,
    },
    If {
        cond: SysExpr,
        then_body: Vec<SysStmt>,
        else_body: Vec<SysStmt>,
        span: SysSpan,
    },
    While {
        cond: SysExpr,
        body: Vec<SysStmt>,
        span: SysSpan,
    },
    Return {
        value: SysExpr,
        span: SysSpan,
    },
    ExprStmt {
        expr: SysExpr,
        span: SysSpan,
    },
}

#[derive(Clone, Debug)]
pub struct SysStructDef {
    pub name: String,
    pub fields: Vec<(String, SysType)>,
    pub span: SysSpan,
}

#[derive(Clone, Debug)]
pub struct SysFnDef {
    pub name: String,
    pub params: Vec<(String, SysType)>,
    pub ret_ty: SysType,
    pub body: Vec<SysStmt>,
    pub span: SysSpan,
}

#[derive(Clone, Debug)]
pub struct SysProgram {
    pub structs: Vec<SysStructDef>,
    pub functions: Vec<SysFnDef>,
}

struct SysParser {
    toks: Vec<SysTok>,
    pos: usize,
}

impl SysParser {
    fn new(toks: Vec<SysTok>) -> Self {
        Self { toks, pos: 0 }
    }

    fn peek(&self) -> &SysTok {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }

    fn peek_at(&self, delta: usize) -> &SysTok {
        &self.toks[(self.pos + delta).min(self.toks.len() - 1)]
    }

    fn advance(&mut self) -> SysTok {
        let t = self.peek().clone();
        if self.pos + 1 < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    fn expect(&mut self, exp: &SysTokKind) -> Result<SysSpan, (SysSpan, String)> {
        let t = self.peek().clone();
        if &t.kind == exp {
            self.advance();
            Ok(t.span)
        } else {
            Err((t.span, format!("expected {:?}, found {:?}", exp, t.kind)))
        }
    }

    fn expect_ident(&mut self) -> Result<(String, SysSpan), (SysSpan, String)> {
        let t = self.advance();
        match t.kind {
            SysTokKind::Ident(s) => Ok((s, t.span)),
            other => Err((t.span, format!("expected identifier, found {:?}", other))),
        }
    }

    fn parse_type(&mut self) -> Result<SysType, (SysSpan, String)> {
        let t = self.advance();
        match t.kind {
            SysTokKind::TyI64 => Ok(SysType::I64),
            SysTokKind::TyBool => Ok(SysType::Bool),
            SysTokKind::Ident(name) => Ok(SysType::Struct(name)),
            other => Err((t.span, format!("expected type, found {:?}", other))),
        }
    }

    fn parse_program(&mut self) -> Result<SysProgram, (SysSpan, String)> {
        let mut structs = Vec::new();
        let mut functions = Vec::new();
        while self.peek().kind != SysTokKind::Eof {
            while self.peek().kind == SysTokKind::At {
                self.advance();
                let _ = self.expect_ident()?;
            }
            if self.peek().kind == SysTokKind::Struct {
                structs.push(self.parse_struct()?);
            } else {
                functions.push(self.parse_fn()?);
            }
        }
        if functions.is_empty() {
            return Err((
                SysSpan { line: 1, col: 1 },
                "empty `.z0` program".to_string(),
            ));
        }
        Ok(SysProgram { structs, functions })
    }

    fn parse_struct(&mut self) -> Result<SysStructDef, (SysSpan, String)> {
        let span = self.expect(&SysTokKind::Struct)?;
        let (name, _) = self.expect_ident()?;
        self.expect(&SysTokKind::LBrace)?;
        let mut fields = Vec::new();
        while self.peek().kind != SysTokKind::RBrace && self.peek().kind != SysTokKind::Eof {
            let (fname, _) = self.expect_ident()?;
            self.expect(&SysTokKind::Colon)?;
            let fty = self.parse_type()?;
            fields.push((fname, fty));
            if self.peek().kind == SysTokKind::Comma {
                self.advance();
            } else {
                break;
            }
        }
        self.expect(&SysTokKind::RBrace)?;
        Ok(SysStructDef { name, fields, span })
    }

    fn parse_fn(&mut self) -> Result<SysFnDef, (SysSpan, String)> {
        let span = self.expect(&SysTokKind::Fn)?;
        let (name, _) = self.expect_ident()?;
        self.expect(&SysTokKind::LParen)?;
        let mut params = Vec::new();
        if self.peek().kind != SysTokKind::RParen {
            loop {
                let (pname, _) = self.expect_ident()?;
                self.expect(&SysTokKind::Colon)?;
                let pty = self.parse_type()?;
                params.push((pname, pty));
                if self.peek().kind == SysTokKind::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(&SysTokKind::RParen)?;
        let ret_ty = if self.peek().kind == SysTokKind::Arrow {
            self.advance();
            self.parse_type()?
        } else {
            SysType::I64
        };
        let body = self.parse_block()?;
        Ok(SysFnDef {
            name,
            params,
            ret_ty,
            body,
            span,
        })
    }

    fn parse_block(&mut self) -> Result<Vec<SysStmt>, (SysSpan, String)> {
        self.expect(&SysTokKind::LBrace)?;
        let mut stmts = Vec::new();
        while self.peek().kind != SysTokKind::RBrace && self.peek().kind != SysTokKind::Eof {
            stmts.push(self.parse_stmt()?);
        }
        self.expect(&SysTokKind::RBrace)?;
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<SysStmt, (SysSpan, String)> {
        let span = self.peek().span;
        match &self.peek().kind {
            SysTokKind::Let => {
                self.advance();
                let mutable = if self.peek().kind == SysTokKind::Mut {
                    self.advance();
                    true
                } else {
                    false
                };
                let (name, _) = self.expect_ident()?;
                let ty = if self.peek().kind == SysTokKind::Colon {
                    self.advance();
                    Some(self.parse_type()?)
                } else {
                    None
                };
                self.expect(&SysTokKind::Eq)?;
                let init = self.parse_expr()?;
                self.expect(&SysTokKind::Semi)?;
                Ok(SysStmt::Let {
                    name,
                    mutable,
                    ty,
                    init,
                    span,
                })
            }
            SysTokKind::If => {
                self.advance();
                let cond = self.parse_expr()?;
                let then_body = self.parse_block()?;
                let else_body = if self.peek().kind == SysTokKind::Else {
                    self.advance();
                    if self.peek().kind == SysTokKind::If {
                        vec![self.parse_stmt()?]
                    } else {
                        self.parse_block()?
                    }
                } else {
                    Vec::new()
                };
                Ok(SysStmt::If {
                    cond,
                    then_body,
                    else_body,
                    span,
                })
            }
            SysTokKind::While => {
                self.advance();
                let cond = self.parse_expr()?;
                let body = self.parse_block()?;
                Ok(SysStmt::While { cond, body, span })
            }
            SysTokKind::Return => {
                self.advance();
                let value = self.parse_expr()?;
                self.expect(&SysTokKind::Semi)?;
                Ok(SysStmt::Return { value, span })
            }
            SysTokKind::Ident(_) => {
                if self.peek_at(1).kind == SysTokKind::Eq {
                    let (name, _) = self.expect_ident()?;
                    self.expect(&SysTokKind::Eq)?;
                    let value = self.parse_expr()?;
                    self.expect(&SysTokKind::Semi)?;
                    Ok(SysStmt::Assign { name, value, span })
                } else if self.peek_at(1).kind == SysTokKind::Dot
                    && matches!(self.peek_at(2).kind, SysTokKind::Ident(_))
                    && self.peek_at(3).kind == SysTokKind::Eq
                {
                    let (base, _) = self.expect_ident()?;
                    self.expect(&SysTokKind::Dot)?;
                    let (field, _) = self.expect_ident()?;
                    self.expect(&SysTokKind::Eq)?;
                    let value = self.parse_expr()?;
                    self.expect(&SysTokKind::Semi)?;
                    Ok(SysStmt::FieldAssign {
                        base,
                        field,
                        value,
                        span,
                    })
                } else {
                    let expr = self.parse_expr()?;
                    self.expect(&SysTokKind::Semi)?;
                    Ok(SysStmt::ExprStmt { expr, span })
                }
            }
            _ => {
                let expr = self.parse_expr()?;
                self.expect(&SysTokKind::Semi)?;
                Ok(SysStmt::ExprStmt { expr, span })
            }
        }
    }

    fn parse_expr(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let mut lhs = self.parse_and()?;
        while self.peek().kind == SysTokKind::OrOr {
            let sp = self.advance().span;
            let rhs = self.parse_and()?;
            lhs = SysExpr::Binary(SysBinOp::Or, Box::new(lhs), Box::new(rhs), sp);
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let mut lhs = self.parse_bitor()?;
        while self.peek().kind == SysTokKind::AndAnd {
            let sp = self.advance().span;
            let rhs = self.parse_bitor()?;
            lhs = SysExpr::Binary(SysBinOp::And, Box::new(lhs), Box::new(rhs), sp);
        }
        Ok(lhs)
    }

    fn parse_bitor(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let mut lhs = self.parse_bitxor()?;
        while self.peek().kind == SysTokKind::Pipe {
            let sp = self.advance().span;
            let rhs = self.parse_bitxor()?;
            lhs = SysExpr::Binary(SysBinOp::BitOr, Box::new(lhs), Box::new(rhs), sp);
        }
        Ok(lhs)
    }

    fn parse_bitxor(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let mut lhs = self.parse_bitand()?;
        while self.peek().kind == SysTokKind::Caret {
            let sp = self.advance().span;
            let rhs = self.parse_bitand()?;
            lhs = SysExpr::Binary(SysBinOp::BitXor, Box::new(lhs), Box::new(rhs), sp);
        }
        Ok(lhs)
    }

    fn parse_bitand(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let mut lhs = self.parse_eq()?;
        while self.peek().kind == SysTokKind::Amp {
            let sp = self.advance().span;
            let rhs = self.parse_eq()?;
            lhs = SysExpr::Binary(SysBinOp::BitAnd, Box::new(lhs), Box::new(rhs), sp);
        }
        Ok(lhs)
    }

    fn parse_eq(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let mut lhs = self.parse_cmp()?;
        loop {
            let op = match self.peek().kind {
                SysTokKind::EqEq => SysBinOp::Eq,
                SysTokKind::NotEq => SysBinOp::Ne,
                _ => break,
            };
            let sp = self.advance().span;
            let rhs = self.parse_cmp()?;
            lhs = SysExpr::Binary(op, Box::new(lhs), Box::new(rhs), sp);
        }
        Ok(lhs)
    }

    fn parse_cmp(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let mut lhs = self.parse_shift()?;
        loop {
            let op = match self.peek().kind {
                SysTokKind::Lt => SysBinOp::Lt,
                SysTokKind::Le => SysBinOp::Le,
                SysTokKind::Gt => SysBinOp::Gt,
                SysTokKind::Ge => SysBinOp::Ge,
                _ => break,
            };
            let sp = self.advance().span;
            let rhs = self.parse_shift()?;
            lhs = SysExpr::Binary(op, Box::new(lhs), Box::new(rhs), sp);
        }
        Ok(lhs)
    }

    fn parse_shift(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let mut lhs = self.parse_add()?;
        loop {
            let op = match self.peek().kind {
                SysTokKind::Shl => SysBinOp::Shl,
                SysTokKind::Shr => SysBinOp::Shr,
                _ => break,
            };
            let sp = self.advance().span;
            let rhs = self.parse_add()?;
            lhs = SysExpr::Binary(op, Box::new(lhs), Box::new(rhs), sp);
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let mut lhs = self.parse_mul()?;
        loop {
            let op = match self.peek().kind {
                SysTokKind::Plus => SysBinOp::Add,
                SysTokKind::Minus => SysBinOp::Sub,
                _ => break,
            };
            let sp = self.advance().span;
            let rhs = self.parse_mul()?;
            lhs = SysExpr::Binary(op, Box::new(lhs), Box::new(rhs), sp);
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let mut lhs = self.parse_unary()?;
        loop {
            let op = match self.peek().kind {
                SysTokKind::Star => SysBinOp::Mul,
                SysTokKind::Slash => SysBinOp::Div,
                SysTokKind::Percent => SysBinOp::Rem,
                _ => break,
            };
            let sp = self.advance().span;
            let rhs = self.parse_unary()?;
            lhs = SysExpr::Binary(op, Box::new(lhs), Box::new(rhs), sp);
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        match self.peek().kind {
            SysTokKind::Minus => {
                let sp = self.advance().span;
                let inner = self.parse_unary()?;
                Ok(SysExpr::Unary(SysUnOp::Neg, Box::new(inner), sp))
            }
            SysTokKind::Bang => {
                let sp = self.advance().span;
                let inner = self.parse_unary()?;
                Ok(SysExpr::Unary(SysUnOp::Not, Box::new(inner), sp))
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let mut expr = self.parse_primary()?;
        loop {
            if self.peek().kind == SysTokKind::LBracket {
                let sp = self.advance().span;
                let idx = self.parse_expr()?;
                self.expect(&SysTokKind::RBracket)?;
                expr = SysExpr::Index(Box::new(expr), Box::new(idx), sp);
            } else if self.peek().kind == SysTokKind::Dot {
                let sp = self.advance().span;
                let (field, _) = self.expect_ident()?;
                expr = SysExpr::Field(Box::new(expr), field, sp);
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<SysExpr, (SysSpan, String)> {
        let tok = self.advance();
        match tok.kind {
            SysTokKind::Int(v) => Ok(SysExpr::Int(v, tok.span)),
            SysTokKind::True => Ok(SysExpr::Bool(true, tok.span)),
            SysTokKind::False => Ok(SysExpr::Bool(false, tok.span)),
            SysTokKind::Str(bytes) => Ok(SysExpr::Str(bytes, tok.span)),
            SysTokKind::Sizeof => {
                self.expect(&SysTokKind::LParen)?;
                let (sname, _) = self.expect_ident()?;
                self.expect(&SysTokKind::RParen)?;
                Ok(SysExpr::Sizeof(sname, tok.span))
            }
            SysTokKind::LParen => {
                let e = self.parse_expr()?;
                self.expect(&SysTokKind::RParen)?;
                Ok(e)
            }
            SysTokKind::Ident(name) => {
                if self.peek().kind == SysTokKind::LParen {
                    self.advance();
                    let mut args = Vec::new();
                    if self.peek().kind != SysTokKind::RParen {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.peek().kind == SysTokKind::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(&SysTokKind::RParen)?;
                    Ok(SysExpr::Call(name, args, tok.span))
                } else {
                    Ok(SysExpr::Var(name, tok.span))
                }
            }
            other => Err((
                tok.span,
                format!("unexpected token {:?} in expression", other),
            )),
        }
    }
}

pub fn parse_z0_sys(src: &str) -> Result<SysProgram, (SysSpan, String)> {
    let toks = simple::lower(lex_z0_sys(src)?)?;
    let mut p = SysParser::new(toks);
    p.parse_program()
}

/// Struct layout table computed at compile time (`v138`).
#[derive(Clone, Debug)]
pub struct StructLayout {
    pub size_bytes: i64,
    pub field_offsets: HashMap<String, (i64, SysType)>,
}

pub fn compute_struct_layouts(prog: &SysProgram) -> Result<HashMap<String, StructLayout>, String> {
    let mut map = HashMap::new();
    for s in &prog.structs {
        if map.contains_key(&s.name) {
            return Err(format!("duplicate struct `{}`", s.name));
        }
        let mut field_offsets = HashMap::new();
        let mut off = 0i64;
        for (fname, fty) in &s.fields {
            if field_offsets.contains_key(fname) {
                return Err(format!("duplicate field `{fname}` in struct `{}`", s.name));
            }
            field_offsets.insert(fname.clone(), (off, fty.clone()));
            off += 8;
        }
        map.insert(
            s.name.clone(),
            StructLayout {
                size_bytes: off.max(8),
                field_offsets,
            },
        );
    }
    Ok(map)
}

/// Typecheck struct field access, mutability, and arity (`v138`).
pub fn typecheck_z0_sys(prog: &SysProgram) -> Result<HashMap<String, StructLayout>, String> {
    let layouts = compute_struct_layouts(prog)?;
    let mut fn_arities: HashMap<&str, usize> = HashMap::new();
    for f in &prog.functions {
        if fn_arities.contains_key(f.name.as_str()) {
            return Err(format!("duplicate function `{}`", f.name));
        }
        fn_arities.insert(f.name.as_str(), f.params.len());
    }

    fn builtin_arity(name: &str) -> Option<usize> {
        match name {
            "$buf" => Some(0),
            "$dscale" => Some(1),
            "$dadd" | "$dsub" | "$dmix" | "$dmul" | "$ddiv" | "$dwhole" | "$drem" => Some(2),
            "rdtsc_now" => Some(0),
            "$number" | "mem_alloc" | "load8" | "load32" | "load64" | "win_exit" | "f64_sqrt"
            | "f64_load" | "i64_to_f64" | "f64_to_i64" | "f64_to_f32_bits" | "f32_bits_to_f64"
            | "fn_addr" | "win_close_handle" => Some(1),
            "store8" | "store32" | "store64" | "win_print_str" | "win_get_arg" | "f64_add"
            | "f64_sub" | "f64_mul" | "f64_div" | "f64_store" | "win_create_thread"
            | "win_wait_object" => Some(2),
            "win_read_file" | "win_write_file" => Some(3),
            "avx2_fma8" => Some(4),
            "avx2_fma_tile1x32" => Some(5),
            _ => None,
        }
    }

    fn check_expr(
        e: &SysExpr,
        vars: &HashMap<String, (SysType, bool)>,
        layouts: &HashMap<String, StructLayout>,
        fn_arities: &HashMap<&str, usize>,
    ) -> Result<SysType, String> {
        match e {
            SysExpr::Int(_, _) | SysExpr::Str(_, _) => Ok(SysType::I64),
            SysExpr::Bool(_, _) => Ok(SysType::Bool),
            SysExpr::Sizeof(sname, sp) => {
                if !layouts.contains_key(sname) {
                    return Err(format!(
                        "{}:{}: unknown struct `{sname}` in sizeof",
                        sp.line, sp.col
                    ));
                }
                Ok(SysType::I64)
            }
            SysExpr::Var(name, sp) => vars
                .get(name)
                .map(|(t, _)| t.clone())
                .ok_or_else(|| format!("{}:{}: undefined variable `{name}`", sp.line, sp.col)),
            SysExpr::Unary(_, inner, _) => {
                let t = check_expr(inner, vars, layouts, fn_arities)?;
                Ok(t)
            }
            SysExpr::Binary(op, a, b, _) => {
                let _ = check_expr(a, vars, layouts, fn_arities)?;
                let _ = check_expr(b, vars, layouts, fn_arities)?;
                match op {
                    SysBinOp::Eq
                    | SysBinOp::Ne
                    | SysBinOp::Lt
                    | SysBinOp::Le
                    | SysBinOp::Gt
                    | SysBinOp::Ge
                    | SysBinOp::And
                    | SysBinOp::Or => Ok(SysType::Bool),
                    _ => Ok(SysType::I64),
                }
            }
            SysExpr::Call(name, args, sp) => {
                if name == "fn_addr" {
                    if args.len() != 1 {
                        return Err(format!("{}:{}: `fn_addr` expects 1 arg", sp.line, sp.col));
                    }
                    match &args[0] {
                        SysExpr::Var(fname, _) if fn_arities.contains_key(fname.as_str()) => {
                            return Ok(SysType::I64);
                        }
                        _ => {
                            return Err(format!(
                                "{}:{}: `fn_addr` requires a defined function name",
                                sp.line, sp.col
                            ));
                        }
                    }
                }
                for a in args {
                    let _ = check_expr(a, vars, layouts, fn_arities)?;
                }
                let expected = builtin_arity(name)
                    .or_else(|| fn_arities.get(name.as_str()).copied())
                    .ok_or_else(|| format!("{}:{}: unknown function `{name}`", sp.line, sp.col))?;
                if expected != args.len() {
                    return Err(format!(
                        "{}:{}: `{name}` expects {expected} args, got {}",
                        sp.line,
                        sp.col,
                        args.len()
                    ));
                }
                Ok(SysType::I64)
            }
            SysExpr::Index(base, idx, _) => {
                let _ = check_expr(base, vars, layouts, fn_arities)?;
                let _ = check_expr(idx, vars, layouts, fn_arities)?;
                Ok(SysType::I64)
            }
            SysExpr::Field(base, field, sp) => {
                let bt = check_expr(base, vars, layouts, fn_arities)?;
                match bt {
                    SysType::Struct(sname) => {
                        let lay = layouts.get(&sname).ok_or_else(|| {
                            format!("{}:{}: unknown struct `{sname}`", sp.line, sp.col)
                        })?;
                        let (_, fty) = lay.field_offsets.get(field).ok_or_else(|| {
                            format!(
                                "{}:{}: Z0030 struct `{sname}` has no field `{field}`",
                                sp.line, sp.col
                            )
                        })?;
                        Ok(fty.clone())
                    }
                    other => Err(format!(
                        "{}:{}: Z0030 field access `.{field}` on non-struct type {:?}",
                        sp.line, sp.col, other
                    )),
                }
            }
        }
    }

    fn check_stmts(
        stmts: &[SysStmt],
        vars: &mut HashMap<String, (SysType, bool)>,
        layouts: &HashMap<String, StructLayout>,
        fn_arities: &HashMap<&str, usize>,
    ) -> Result<(), String> {
        for st in stmts {
            match st {
                SysStmt::Let {
                    name,
                    mutable,
                    ty,
                    init,
                    span,
                } => {
                    let it = check_expr(init, vars, layouts, fn_arities)?;
                    let final_ty = if let Some(decl) = ty {
                        if let SysType::Struct(sn) = decl {
                            if !layouts.contains_key(sn) {
                                return Err(format!(
                                    "{}:{}: unknown struct type `{sn}`",
                                    span.line, span.col
                                ));
                            }
                        }
                        decl.clone()
                    } else {
                        it
                    };
                    vars.insert(name.clone(), (final_ty, *mutable));
                }
                SysStmt::Assign { name, value, span } => {
                    let _ = check_expr(value, vars, layouts, fn_arities)?;
                    match vars.get(name) {
                        None => {
                            return Err(format!(
                                "{}:{}: assign to undefined `{name}`",
                                span.line, span.col
                            ))
                        }
                        Some((_, false)) => {
                            return Err(format!(
                                "{}:{}: Z0013 cannot assign immutable `{name}`",
                                span.line, span.col
                            ))
                        }
                        Some((_, true)) => {}
                    }
                }
                SysStmt::FieldAssign {
                    base,
                    field,
                    value,
                    span,
                } => {
                    let _ = check_expr(value, vars, layouts, fn_arities)?;
                    let (bt, _) = vars.get(base).ok_or_else(|| {
                        format!("{}:{}: undefined struct var `{base}`", span.line, span.col)
                    })?;
                    match bt {
                        SysType::Struct(sn) => {
                            let lay = layouts.get(sn).ok_or_else(|| {
                                format!("{}:{}: unknown struct `{sn}`", span.line, span.col)
                            })?;
                            if !lay.field_offsets.contains_key(field) {
                                return Err(format!(
                                    "{}:{}: Z0030 struct `{sn}` has no field `{field}`",
                                    span.line, span.col
                                ));
                            }
                        }
                        _ => {
                            return Err(format!(
                                "{}:{}: Z0030 field assign `.{field}` on non-struct `{base}`",
                                span.line, span.col
                            ))
                        }
                    }
                }
                SysStmt::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    let _ = check_expr(cond, vars, layouts, fn_arities)?;
                    let mut tv = vars.clone();
                    check_stmts(then_body, &mut tv, layouts, fn_arities)?;
                    let mut ev = vars.clone();
                    check_stmts(else_body, &mut ev, layouts, fn_arities)?;
                }
                SysStmt::While { cond, body, .. } => {
                    let _ = check_expr(cond, vars, layouts, fn_arities)?;
                    let mut bv = vars.clone();
                    check_stmts(body, &mut bv, layouts, fn_arities)?;
                }
                SysStmt::Return { value, .. } => {
                    let _ = check_expr(value, vars, layouts, fn_arities)?;
                }
                SysStmt::ExprStmt { expr, .. } => {
                    let _ = check_expr(expr, vars, layouts, fn_arities)?;
                }
            }
        }
        Ok(())
    }

    for f in &prog.functions {
        let mut vars = HashMap::new();
        for (pn, pt) in &f.params {
            vars.insert(pn.clone(), (pt.clone(), true));
        }
        check_stmts(&f.body, &mut vars, &layouts, &fn_arities)?;
    }

    Ok(layouts)
}

// ============================================================================
// Pure-Rust Win64 x86-64 Systems PE64 Code Generator (`.text` + `.rdata` + `.bss`)
// ============================================================================

#[derive(Clone, Copy)]
enum RelocKind {
    Label,
    IatSlot,
    RdataOff,
    BssOff,
}

struct SysReloc {
    patch_off: usize,
    kind: RelocKind,
    target: usize,
}

struct SysCodegen {
    code: Vec<u8>,
    rdata: Vec<u8>,
    labels: Vec<usize>,
    relocs: Vec<SysReloc>,
    fn_labels: HashMap<String, usize>,
    layouts: HashMap<String, StructLayout>,
}

const OFF_IMPORT_DESC: u32 = 0x00;
const OFF_ILT: u32 = 0x40;
const OFF_IAT: u32 = 0xA0;
const OFF_DLL_NAME: u32 = 0x100;
const OFF_HINTS: u32 = 0x120;
const RDATA_USER_START: usize = 0x280;

const IAT_GET_STD_HANDLE: usize = 0;
const IAT_WRITE_FILE: usize = 1;
const IAT_EXIT_PROCESS: usize = 2;
const IAT_CREATE_FILE_A: usize = 3;
const IAT_READ_FILE: usize = 4;
const IAT_CLOSE_HANDLE: usize = 5;
const IAT_GET_CMD_LINE_A: usize = 6;
const IAT_CREATE_THREAD: usize = 7;
const IAT_WAIT_FOR_SINGLE_OBJECT: usize = 8;

const ARENA_BSS_SIZE: u32 = 64 * 1024 * 1024; // 64 MiB RW .bss arena (0 disk bytes)

impl SysCodegen {
    fn new(layouts: HashMap<String, StructLayout>) -> Self {
        let mut rdata = vec![0u8; RDATA_USER_START];
        rdata[OFF_DLL_NAME as usize..OFF_DLL_NAME as usize + 13].copy_from_slice(b"KERNEL32.dll\0");
        Self {
            code: Vec::with_capacity(16384),
            rdata,
            labels: Vec::new(),
            relocs: Vec::new(),
            fn_labels: HashMap::new(),
            layouts,
        }
    }

    fn new_label(&mut self) -> usize {
        let id = self.labels.len();
        self.labels.push(usize::MAX);
        id
    }

    fn bind(&mut self, id: usize) {
        self.labels[id] = self.code.len();
    }

    fn fn_label(&mut self, name: &str) -> usize {
        if let Some(&id) = self.fn_labels.get(name) {
            return id;
        }
        let id = self.new_label();
        self.fn_labels.insert(name.to_string(), id);
        id
    }

    fn intern_string(&mut self, bytes: &[u8]) -> usize {
        let off = self.rdata.len();
        self.rdata.extend_from_slice(bytes);
        self.rdata.push(0); // NUL terminator for Win32 APIs
        off
    }

    fn emit(&mut self, bs: &[u8]) {
        self.code.extend_from_slice(bs);
    }

    fn emit_u32(&mut self, v: u32) {
        self.code.extend_from_slice(&v.to_le_bytes());
    }

    fn emit_i32(&mut self, v: i32) {
        self.code.extend_from_slice(&v.to_le_bytes());
    }

    fn emit_i64(&mut self, v: i64) {
        self.code.extend_from_slice(&v.to_le_bytes());
    }

    fn emit_reloc(&mut self, kind: RelocKind, target: usize) {
        let patch_off = self.code.len();
        self.emit_u32(0);
        self.relocs.push(SysReloc {
            patch_off,
            kind,
            target,
        });
    }

    fn emit_jmp(&mut self, lbl: usize) {
        self.emit(&[0xE9]);
        self.emit_reloc(RelocKind::Label, lbl);
    }

    fn emit_je(&mut self, lbl: usize) {
        self.emit(&[0x0F, 0x84]);
        self.emit_reloc(RelocKind::Label, lbl);
    }

    fn emit_jne(&mut self, lbl: usize) {
        self.emit(&[0x0F, 0x85]);
        self.emit_reloc(RelocKind::Label, lbl);
    }

    fn emit_jge(&mut self, lbl: usize) {
        self.emit(&[0x0F, 0x8D]);
        self.emit_reloc(RelocKind::Label, lbl);
    }

    fn emit_call_lbl(&mut self, lbl: usize) {
        self.emit(&[0xE8]);
        self.emit_reloc(RelocKind::Label, lbl);
    }

    fn emit_call_iat(&mut self, slot: usize) {
        self.emit(&[0xFF, 0x15]);
        self.emit_reloc(RelocKind::IatSlot, slot);
    }

    fn emit_lea_rdata_rax(&mut self, rdata_off: usize) {
        self.emit(&[0x48, 0x8D, 0x05]);
        self.emit_reloc(RelocKind::RdataOff, rdata_off);
    }

    fn emit_lea_bss_rax(&mut self, bss_off: usize) {
        self.emit(&[0x48, 0x8D, 0x05]);
        self.emit_reloc(RelocKind::BssOff, bss_off);
    }

    fn emit_mov_rax_from_bss(&mut self, bss_off: usize) {
        self.emit(&[0x48, 0x8B, 0x05]);
        self.emit_reloc(RelocKind::BssOff, bss_off);
    }

    fn emit_mov_bss_from_rax(&mut self, bss_off: usize) {
        self.emit(&[0x48, 0x89, 0x05]);
        self.emit_reloc(RelocKind::BssOff, bss_off);
    }

    fn emit_mov_bss_from_rdx(&mut self, bss_off: usize) {
        self.emit(&[0x48, 0x89, 0x15]);
        self.emit_reloc(RelocKind::BssOff, bss_off);
    }

    // Both process exit and intermediate script prints use the same formatter.
    fn emit_integer_line(&mut self) {
        // Format signed i64 in RAX into [rsp + 0x40] and write to stdout
        let l_nonneg = self.new_label();
        let l_div = self.new_label();
        let l_rev = self.new_label();
        let l_done = self.new_label();

        // lea rdi, [rsp + 0x40]
        self.emit(&[0x48, 0x8D, 0x7C, 0x24, 0x40]);
        // test rax, rax; jge l_nonneg
        self.emit(&[0x48, 0x85, 0xC0]);
        self.emit_jge(l_nonneg);
        // mov byte [rdi], '-'; inc rdi; neg rax
        self.emit(&[0xC6, 0x07, b'-', 0x48, 0x83, 0xC7, 0x01, 0x48, 0xF7, 0xD8]);
        self.bind(l_nonneg);

        // lea r11, [rsp + 0x68] (scratch reversed digits)
        self.emit(&[0x4C, 0x8D, 0x5C, 0x24, 0x68]);
        // xor r8d, r8d; mov r10d, 10
        self.emit(&[0x45, 0x31, 0xC0, 0x41, 0xBA]);
        self.emit_u32(10);

        self.bind(l_div);
        // xor edx, edx; div r10; add rdx, '0'; mov [r11], dl; inc r11; inc r8; test rax, rax; jne l_div
        self.emit(&[
            0x31, 0xD2, 0x49, 0xF7, 0xF2, 0x48, 0x83, 0xC2, b'0', 0x41, 0x88, 0x13, 0x49, 0x83,
            0xC3, 0x01, 0x49, 0x83, 0xC0, 0x01, 0x48, 0x85, 0xC0,
        ]);
        self.emit_jne(l_div);

        // mov rcx, r8
        self.emit(&[0x4C, 0x89, 0xC1]);
        self.bind(l_rev);
        // test rcx, rcx; je l_done
        self.emit(&[0x48, 0x85, 0xC9]);
        self.emit_je(l_done);
        // dec r11; movzx r9, byte [r11]; mov [rdi], r9b; inc rdi; dec rcx; jmp l_rev
        self.emit(&[
            0x49, 0x83, 0xEB, 0x01, 0x4D, 0x0F, 0xB6, 0x0B, 0x44, 0x88, 0x0F, 0x48, 0x83, 0xC7,
            0x01, 0x48, 0x83, 0xE9, 0x01,
        ]);
        self.emit_jmp(l_rev);

        self.bind(l_done);
        // mov byte [rdi], '\n'; inc rdi; lea rcx, [rsp+0x40]; mov rdx, rdi; sub rdx, rcx
        self.emit(&[
            0xC6, 0x07, b'\n', 0x48, 0x83, 0xC7, 0x01, 0x48, 0x8D, 0x4C, 0x24, 0x40, 0x48, 0x89,
            0xFA, 0x48, 0x29, 0xCA,
        ]);
        let print_lbl = self.fn_label("__rt_win_print_str");
        self.emit_call_lbl(print_lbl);
    }

    // Inputs in RCX and RDX, result in RAX. Scaled integers carry nine
    // fractional places. All checks share a single cold failure branch.
    fn emit_decimal(&mut self, name: &str) {
        let fail = self.fn_label("$derror");
        self.emit(&[0x48, 0x89, 0xC8]); // mov rax,rcx
        if name == "$dadd" {
            self.emit(&[0x48, 0x01, 0xD0]); // add rax,rdx
        } else if name == "$dsub" {
            self.emit(&[0x48, 0x29, 0xD0]); // sub rax,rdx
        } else if name == "$dscale" {
            self.emit(&[0x48, 0x69, 0xC1, 0x00, 0xCA, 0x9A, 0x3B]); // imul rax,rcx,1000000000
        } else if name == "$dmix" {
            self.emit(&[0x48, 0x0F, 0xAF, 0xC2]); // imul rax,rdx (one whole factor)
        } else if name == "$drem" {
            self.emit(&[0x48, 0x89, 0xD1, 0x48, 0x85, 0xC9]); // check the divisor
            self.emit(&[0x0F, 0x84]);
            self.emit_reloc(RelocKind::Label, fail); // zero
            self.emit(&[0x48, 0x99, 0x48, 0xF7, 0xF9, 0x48, 0x89, 0xD0]); // cqo / idiv rcx / mov rax,rdx
            return;
        } else {
            self.emit(&[0x49, 0x89, 0xC1, 0x49, 0x31, 0xD1]); // save result sign in r9
            self.emit(&[0x48, 0x89, 0xC1, 0x48, 0xF7, 0xD8, 0x48, 0x0F, 0x48, 0xC1]); // rax = abs(x)
            self.emit(&[0x48, 0x89, 0xD1, 0x48, 0xF7, 0xD9, 0x48, 0x0F, 0x48, 0xCA]); // rcx = abs(y)
            self.emit(&[0x41, 0xB8, 0x00, 0xCA, 0x9A, 0x3B]); // r8 = scale
            if name == "$dmul" {
                self.emit(&[0x48, 0xF7, 0xE1, 0x4C, 0x89, 0xC1]); // 128-bit product divided by scale
            } else if name == "$ddiv" {
                self.emit(&[0x49, 0xF7, 0xE0]); // 128-bit scaled numerator
            } else {
                self.emit(&[0x31, 0xD2]); // decimal divided by a whole number
            }
            self.emit(&[0x49, 0x89, 0xC8, 0x49, 0xD1, 0xE8]); // half divisor
            self.emit(&[0x4C, 0x01, 0xC0, 0x48, 0x83, 0xD2, 0x00]); // add before dividing to round ties away from zero
            self.emit(&[0x48, 0x39, 0xCA]); // cmp rdx,rcx
            self.emit(&[0x0F, 0x83]);
            self.emit_reloc(RelocKind::Label, fail); // quotient overflow or division by zero
            self.emit(&[0x48, 0xF7, 0xF1, 0x48, 0x85, 0xC0]); // div rcx / test rax,rax
            self.emit(&[0x0F, 0x88]);
            self.emit_reloc(RelocKind::Label, fail); // magnitude exceeds i64::MAX
            self.emit(&[0x4D, 0x85, 0xC9, 0x79, 0x03, 0x48, 0xF7, 0xD8]); // restore sign
            return;
        }
        self.emit(&[0x0F, 0x80]);
        self.emit_reloc(RelocKind::Label, fail); // signed overflow
        self.emit(&[0x48, 0x89, 0xC1, 0x48, 0xF7, 0xD9]); // reject the one value without a positive magnitude
        self.emit(&[0x0F, 0x80]);
        self.emit_reloc(RelocKind::Label, fail); // out of range
    }
    fn emit_decimal_error(&mut self, fail: usize) {
        self.bind(fail);
        let msg = b"Decimal out of range or division by zero.\n";
        let off = self.intern_string(msg);
        self.emit(&[0x48, 0x8D, 0x0D]);
        self.emit_reloc(RelocKind::RdataOff, off);
        self.emit(&[0xBA]);
        self.emit_u32(msg.len() as u32);
        let print = self.fn_label("__rt_win_print_str");
        self.emit_call_lbl(print);
        self.emit(&[0xB9]);
        self.emit_u32(1);
        let exit = self.fn_label("__rt_win_exit");
        self.emit_call_lbl(exit);
    }

    fn emit_number_printer(&mut self) {
        // Preserve RDI. The formatter uses [rsp+0x40 .. rsp+0x80).
        let label = self.fn_label("$number");
        self.bind(label);
        self.emit(&[0x57, 0x48, 0x81, 0xEC]);
        self.emit_i32(0x90);
        self.emit(&[0x48, 0x89, 0xC8]); // mov rax, rcx
        self.emit_integer_line();
        self.emit(&[0x48, 0x81, 0xC4]);
        self.emit_i32(0x90);
        self.emit(&[0x5F, 0xC3]);
    }

    /// Emit `_start` + runtime helpers (`mem_alloc`, `win_print_str`, `win_read_file`, `win_write_file`, `win_get_arg`, `win_exit`).
    fn emit_startup_and_runtime(&mut self) {
        // _start at offset 0:
        // RSP % 16 == 8 -> sub rsp, 0x108 => RSP % 16 == 0
        self.emit(&[0x48, 0x81, 0xEC]);
        self.emit_i32(0x108);

        // Initialize linear .bss arena bump pointer at [bss + 0] = &bss[64]
        self.emit_lea_bss_rax(64);
        self.emit_mov_bss_from_rax(0);

        // Call z0fn_main()
        let main_lbl = self.fn_label("main");
        self.emit_call_lbl(main_lbl);

        self.emit_integer_line();

        // ExitProcess(0)
        self.emit(&[0x31, 0xC9]);
        self.emit_call_iat(IAT_EXIT_PROCESS);
        self.emit(&[0xC3]);

        // --- Runtime helper: __rt_mem_alloc(rcx = size) -> rax ---
        let l_alloc = self.fn_label("__rt_mem_alloc");
        self.bind(l_alloc);
        // add rcx, 7; and rcx, -8
        self.emit(&[0x48, 0x83, 0xC1, 0x07, 0x48, 0x83, 0xE1, 0xF8]);
        self.emit_mov_rax_from_bss(0);
        // mov rdx, rax; add rdx, rcx
        self.emit(&[0x48, 0x89, 0xC2, 0x48, 0x01, 0xCA]);
        self.emit_mov_bss_from_rdx(0);
        self.emit(&[0xC3]);

        // --- Runtime helper: __rt_win_exit(rcx = code) ---
        let l_exit = self.fn_label("__rt_win_exit");
        self.bind(l_exit);
        self.emit(&[
            0x55, 0x48, 0x89, 0xE5, 0x48, 0x83, 0xE4, 0xF0, 0x48, 0x83, 0xEC, 0x20,
        ]);
        self.emit_call_iat(IAT_EXIT_PROCESS);
        self.emit(&[0x48, 0x89, 0xEC, 0x5D, 0xC3]);

        // --- Runtime helper: __rt_win_print_str(rcx = ptr, rdx = len) -> rax ---
        let l_print = self.fn_label("__rt_win_print_str");
        self.bind(l_print);
        self.emit(&[
            0x55, 0x48, 0x89, 0xE5, 0x48, 0x83, 0xE4, 0xF0, 0x48, 0x83, 0xEC, 0x50,
            // mov [rsp+0x38], rcx; mov [rsp+0x40], rdx
            0x48, 0x89, 0x4C, 0x24, 0x38, 0x48, 0x89, 0x54, 0x24, 0x40,
            // mov ecx, -11 (STD_OUTPUT_HANDLE)
            0xB9, 0xF5, 0xFF, 0xFF, 0xFF,
        ]);
        self.emit_call_iat(IAT_GET_STD_HANDLE);
        self.emit(&[
            // mov qword [rsp+0x30], 0
            0x48, 0xC7, 0x44, 0x24, 0x30, 0x00, 0x00, 0x00, 0x00,
            // mov rcx, rax; mov rdx, [rsp+0x38]; mov r8, [rsp+0x40]; lea r9, [rsp+0x30]
            0x48, 0x89, 0xC1, 0x48, 0x8B, 0x54, 0x24, 0x38, 0x4C, 0x8B, 0x44, 0x24, 0x40, 0x4C,
            0x8D, 0x4C, 0x24, 0x30, // mov qword [rsp+0x20], 0
            0x48, 0xC7, 0x44, 0x24, 0x20, 0x00, 0x00, 0x00, 0x00,
        ]);
        self.emit_call_iat(IAT_WRITE_FILE);
        self.emit(&[
            // mov eax, dword [rsp+0x30]
            0x8B, 0x44, 0x24, 0x30, 0x48, 0x89, 0xEC, 0x5D, 0xC3,
        ]);

        // --- Runtime helper: __rt_win_read_file(rcx=path, rdx=buf, r8=cap) -> rax ---
        let l_read = self.fn_label("__rt_win_read_file");
        let l_read_fail = self.new_label();
        self.bind(l_read);
        self.emit(&[
            0x55, 0x48, 0x89, 0xE5, 0x48, 0x83, 0xE4, 0xF0, 0x48, 0x83, 0xEC, 0x60,
            // save buf at [rsp+0x48], cap at [rsp+0x50]
            0x48, 0x89, 0x54, 0x24, 0x48, 0x4C, 0x89, 0x44, 0x24, 0x50,
            // edx = GENERIC_READ (0x80000000), r8d = 1, r9d = 0
            0xBA, 0x00, 0x00, 0x00, 0x80, 0x41, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x45, 0x31, 0xC9,
            // [rsp+0x20] = 3 (OPEN_EXISTING), [rsp+0x28] = 0x80, [rsp+0x30] = 0
            0x48, 0xC7, 0x44, 0x24, 0x20, 0x03, 0x00, 0x00, 0x00, 0x48, 0xC7, 0x44, 0x24, 0x28,
            0x80, 0x00, 0x00, 0x00, 0x48, 0xC7, 0x44, 0x24, 0x30, 0x00, 0x00, 0x00, 0x00,
        ]);
        self.emit_call_iat(IAT_CREATE_FILE_A);
        // cmp rax, -1; je l_read_fail
        self.emit(&[0x48, 0x83, 0xF8, 0xFF]);
        self.emit_je(l_read_fail);
        self.emit(&[
            // [rsp+0x40] = h; [rsp+0x38] = 0
            0x48, 0x89, 0x44, 0x24, 0x40, 0x48, 0xC7, 0x44, 0x24, 0x38, 0x00, 0x00, 0x00, 0x00,
            // ReadFile(h, buf, cap, &bytes_read, 0)
            0x48, 0x89, 0xC1, 0x48, 0x8B, 0x54, 0x24, 0x48, 0x4C, 0x8B, 0x44, 0x24, 0x50, 0x4C,
            0x8D, 0x4C, 0x24, 0x38, 0x48, 0xC7, 0x44, 0x24, 0x20, 0x00, 0x00, 0x00, 0x00,
        ]);
        self.emit_call_iat(IAT_READ_FILE);
        self.emit(&[0x48, 0x8B, 0x4C, 0x24, 0x40]);
        self.emit_call_iat(IAT_CLOSE_HANDLE);
        self.emit(&[0x8B, 0x44, 0x24, 0x38, 0x48, 0x89, 0xEC, 0x5D, 0xC3]);
        self.bind(l_read_fail);
        self.emit(&[
            0x48, 0xC7, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF, 0x48, 0x89, 0xEC, 0x5D, 0xC3,
        ]);

        // --- Runtime helper: __rt_win_write_file(rcx=path, rdx=buf, r8=len) -> rax ---
        let l_write = self.fn_label("__rt_win_write_file");
        let l_write_fail = self.new_label();
        self.bind(l_write);
        self.emit(&[
            0x55, 0x48, 0x89, 0xE5, 0x48, 0x83, 0xE4, 0xF0, 0x48, 0x83, 0xEC, 0x60, 0x48, 0x89,
            0x54, 0x24, 0x48, 0x4C, 0x89, 0x44, 0x24, 0x50,
            // edx = GENERIC_WRITE (0x40000000), r8d = 0, r9d = 0
            0xBA, 0x00, 0x00, 0x00, 0x40, 0x45, 0x31, 0xC0, 0x45, 0x31, 0xC9,
            // [rsp+0x20] = 2 (CREATE_ALWAYS), [rsp+0x28] = 0x80, [rsp+0x30] = 0
            0x48, 0xC7, 0x44, 0x24, 0x20, 0x02, 0x00, 0x00, 0x00, 0x48, 0xC7, 0x44, 0x24, 0x28,
            0x80, 0x00, 0x00, 0x00, 0x48, 0xC7, 0x44, 0x24, 0x30, 0x00, 0x00, 0x00, 0x00,
        ]);
        self.emit_call_iat(IAT_CREATE_FILE_A);
        self.emit(&[0x48, 0x83, 0xF8, 0xFF]);
        self.emit_je(l_write_fail);
        self.emit(&[
            0x48, 0x89, 0x44, 0x24, 0x40, 0x48, 0xC7, 0x44, 0x24, 0x38, 0x00, 0x00, 0x00, 0x00,
            0x48, 0x89, 0xC1, 0x48, 0x8B, 0x54, 0x24, 0x48, 0x4C, 0x8B, 0x44, 0x24, 0x50, 0x4C,
            0x8D, 0x4C, 0x24, 0x38, 0x48, 0xC7, 0x44, 0x24, 0x20, 0x00, 0x00, 0x00, 0x00,
        ]);
        self.emit_call_iat(IAT_WRITE_FILE);
        self.emit(&[0x48, 0x8B, 0x4C, 0x24, 0x40]);
        self.emit_call_iat(IAT_CLOSE_HANDLE);
        self.emit(&[0x8B, 0x44, 0x24, 0x38, 0x48, 0x89, 0xEC, 0x5D, 0xC3]);
        self.bind(l_write_fail);
        self.emit(&[
            0x48, 0xC7, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF, 0x48, 0x89, 0xEC, 0x5D, 0xC3,
        ]);

        // --- Runtime helper: __rt_win_get_arg(rcx=idx, rdx=out_buf) -> rax (len or -1) ---
        let l_arg = self.fn_label("__rt_win_get_arg");
        let l_skip_ws = self.new_label();
        let l_ws_adv = self.new_label();
        let l_check_q = self.new_label();
        let l_no_q = self.new_label();
        let l_tok_loop = self.new_label();
        let l_not_q = self.new_label();
        let l_copy_chk = self.new_label();
        let l_next_ch = self.new_label();
        let l_tok_end = self.new_label();
        let l_not_found = self.new_label();

        self.bind(l_arg);
        self.emit(&[
            0x55, 0x48, 0x89, 0xE5, 0x48, 0x83, 0xE4, 0xF0, 0x48, 0x83, 0xEC, 0x40, 0x48, 0x89,
            0x4C, 0x24, 0x28, // target_idx
            0x48, 0x89, 0x54, 0x24, 0x30, // out_buf
        ]);
        self.emit_call_iat(IAT_GET_CMD_LINE_A);
        self.emit(&[
            // r9 = target_idx, r10 = out_buf, r8 = cur_idx (0)
            0x4C, 0x8B, 0x4C, 0x24, 0x28, 0x4C, 0x8B, 0x54, 0x24, 0x30, 0x45, 0x31, 0xC0,
        ]);

        self.bind(l_skip_ws);
        // movzx ecx, byte [rax]; test cl, cl; je l_not_found
        self.emit(&[0x0F, 0xB6, 0x08, 0x84, 0xC9]);
        self.emit_je(l_not_found);
        // cmp cl, ' '; je l_ws_adv; cmp cl, '\t'; je l_ws_adv; jmp l_check_q
        self.emit(&[0x80, 0xF9, b' ']);
        self.emit_je(l_ws_adv);
        self.emit(&[0x80, 0xF9, b'\t']);
        self.emit_je(l_ws_adv);
        self.emit_jmp(l_check_q);

        self.bind(l_ws_adv);
        self.emit(&[0x48, 0x83, 0xC0, 0x01]);
        self.emit_jmp(l_skip_ws);

        self.bind(l_check_q);
        // xor edx, edx (in_quote = 0); cmp cl, '"'; jne l_no_q; mov edx, 1; inc rax
        self.emit(&[0x31, 0xD2, 0x80, 0xF9, b'"']);
        self.emit_jne(l_no_q);
        self.emit(&[0xBA, 0x01, 0x00, 0x00, 0x00, 0x48, 0x83, 0xC0, 0x01]);
        self.bind(l_no_q);
        // xor r11d, r11d (tok_len = 0)
        self.emit(&[0x45, 0x31, 0xDB]);

        self.bind(l_tok_loop);
        // movzx ecx, byte [rax]; test cl, cl; je l_tok_end
        self.emit(&[0x0F, 0xB6, 0x08, 0x84, 0xC9]);
        self.emit_je(l_tok_end);
        // test edx, edx; je l_not_q
        self.emit(&[0x85, 0xD2]);
        self.emit_je(l_not_q);
        // in_quote: cmp cl, '"'; jne l_copy_chk; inc rax; jmp l_tok_end
        self.emit(&[0x80, 0xF9, b'"']);
        self.emit_jne(l_copy_chk);
        self.emit(&[0x48, 0x83, 0xC0, 0x01]);
        self.emit_jmp(l_tok_end);

        self.bind(l_not_q);
        // cmp cl, ' '; je l_tok_end; cmp cl, '\t'; je l_tok_end
        self.emit(&[0x80, 0xF9, b' ']);
        self.emit_je(l_tok_end);
        self.emit(&[0x80, 0xF9, b'\t']);
        self.emit_je(l_tok_end);

        self.bind(l_copy_chk);
        // cmp r8, r9; jne l_next_ch; mov [r10 + r11], cl; inc r11
        self.emit(&[0x4D, 0x39, 0xC8]);
        self.emit_jne(l_next_ch);
        self.emit(&[0x43, 0x88, 0x0C, 0x1A, 0x49, 0x83, 0xC3, 0x01]);

        self.bind(l_next_ch);
        self.emit(&[0x48, 0x83, 0xC0, 0x01]);
        self.emit_jmp(l_tok_loop);

        self.bind(l_tok_end);
        // cmp r8, r9; jne l_inc_idx
        let l_inc_idx = self.new_label();
        self.emit(&[0x4D, 0x39, 0xC8]);
        self.emit_jne(l_inc_idx);
        // mov byte [r10 + r11], 0; mov rax, r11; ret
        self.emit(&[
            0x43, 0xC6, 0x04, 0x1A, 0x00, 0x4C, 0x89, 0xD8, 0x48, 0x89, 0xEC, 0x5D, 0xC3,
        ]);

        self.bind(l_inc_idx);
        self.emit(&[0x49, 0x83, 0xC0, 0x01]);
        self.emit_jmp(l_skip_ws);

        self.bind(l_not_found);
        // mov byte [r10], 0; mov rax, -1; ret
        self.emit(&[
            0x41, 0xC6, 0x02, 0x00, 0x48, 0xC7, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF, 0x48, 0x89, 0xEC,
            0x5D, 0xC3,
        ]);

        // --- Runtime helper: __rt_create_thread(rcx=fn_ptr, rdx=arg) -> rax (HANDLE) ---
        let l_cthr = self.fn_label("__rt_create_thread");
        self.bind(l_cthr);
        self.emit(&[
            0x55, 0x48, 0x89, 0xE5, 0x48, 0x83, 0xE4, 0xF0, 0x48, 0x83, 0xEC, 0x40, 0x49, 0x89,
            0xC8, // mov r8, rcx (lpStartAddress)
            0x49, 0x89, 0xD1, // mov r9, rdx (lpParameter)
            0x31, 0xC9, // xor ecx, ecx
            0x31, 0xD2, // xor edx, edx
            0x48, 0xC7, 0x44, 0x24, 0x20, 0x00, 0x00, 0x00, 0x00, // [rsp+0x20] = 0
            0x48, 0xC7, 0x44, 0x24, 0x28, 0x00, 0x00, 0x00, 0x00, // [rsp+0x28] = 0
        ]);
        self.emit_call_iat(IAT_CREATE_THREAD);
        self.emit(&[0x48, 0x89, 0xEC, 0x5D, 0xC3]);

        // --- Runtime helper: __rt_wait_object(rcx=handle, rdx=timeout_ms) -> rax ---
        let l_wait = self.fn_label("__rt_wait_object");
        self.bind(l_wait);
        self.emit(&[
            0x55, 0x48, 0x89, 0xE5, 0x48, 0x83, 0xE4, 0xF0, 0x48, 0x83, 0xEC, 0x20,
        ]);
        self.emit_call_iat(IAT_WAIT_FOR_SINGLE_OBJECT);
        self.emit(&[0x48, 0x89, 0xEC, 0x5D, 0xC3]);

        // --- Runtime helper: __rt_close_handle(rcx=handle) -> rax ---
        let l_close = self.fn_label("__rt_close_handle");
        self.bind(l_close);
        self.emit(&[
            0x55, 0x48, 0x89, 0xE5, 0x48, 0x83, 0xE4, 0xF0, 0x48, 0x83, 0xEC, 0x20,
        ]);
        self.emit_call_iat(IAT_CLOSE_HANDLE);
        self.emit(&[0x48, 0x89, 0xEC, 0x5D, 0xC3]);

        // --- Runtime helper: __rt_dll_main(rcx=hinst, rdx=reason, r8=reserved) -> eax=1 ---
        let l_dllmain = self.fn_label("__rt_dll_main");
        self.bind(l_dllmain);
        self.emit(&[0x83, 0xFA, 0x01, 0x75, 0x0E]); // cmp edx, 1; jne +14
        self.emit_lea_bss_rax(64);
        self.emit_mov_bss_from_rax(0);
        self.emit(&[0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3]); // mov eax, 1; ret
    }

    fn emit_function(&mut self, f: &SysFnDef) -> Result<(), String> {
        if f.params.len() > 6 {
            return Err(format!("fn `{}` exceeds 6 parameters", f.name));
        }
        let flbl = self.fn_label(&f.name);
        self.bind(flbl);
        // push rbp; mov rbp, rsp; sub rsp, <frame_size_placeholder>
        self.emit(&[0x55, 0x48, 0x89, 0xE5, 0x48, 0x81, 0xEC]);
        let frame_patch = self.code.len();
        self.emit_i32(0);

        let mut locals: Vec<(String, i32, SysType)> = Vec::new();
        let mut max_slots: i32 = 0;

        // Store incoming params into [rbp - 8], [rbp - 16], ...
        let param_store_opcodes: [[u8; 3]; 6] = [
            [0x48, 0x89, 0x8D], // rcx
            [0x48, 0x89, 0x95], // rdx
            [0x4C, 0x89, 0x85], // r8
            [0x4C, 0x89, 0x8D], // r9
            [0x4C, 0x89, 0x95], // r10
            [0x4C, 0x89, 0x9D], // r11
        ];
        for (idx, (pname, pty)) in f.params.iter().enumerate() {
            max_slots += 1;
            let disp = -(max_slots * 8);
            self.emit(&param_store_opcodes[idx]);
            self.emit_i32(disp);
            locals.push((pname.clone(), disp, pty.clone()));
        }

        self.emit_stmts(&f.body, &mut locals, &mut max_slots)?;

        // Default return 0
        self.emit(&[0x31, 0xC0, 0x48, 0x89, 0xEC, 0x5D, 0xC3]);

        // Patch frame size rounded up to multiple of 16
        let frame_bytes = (((max_slots as usize) * 8 + 15) & !15) as i32;
        self.code[frame_patch..frame_patch + 4].copy_from_slice(&frame_bytes.to_le_bytes());
        Ok(())
    }

    fn lookup_local<'a>(
        locals: &'a [(String, i32, SysType)],
        name: &str,
    ) -> Result<(i32, &'a SysType), String> {
        for (n, disp, ty) in locals.iter().rev() {
            if n == name {
                return Ok((*disp, ty));
            }
        }
        Err(format!("codegen undefined local `{name}`"))
    }

    fn emit_stmts(
        &mut self,
        stmts: &[SysStmt],
        locals: &mut Vec<(String, i32, SysType)>,
        max_slots: &mut i32,
    ) -> Result<(), String> {
        for st in stmts {
            match st {
                SysStmt::Let { name, ty, init, .. } => {
                    let inferred = self.emit_expr(init, locals)?;
                    let final_ty = ty.clone().unwrap_or(inferred);
                    *max_slots += 1;
                    let disp = -(*max_slots * 8);
                    // mov [rbp + disp32], rax
                    self.emit(&[0x48, 0x89, 0x85]);
                    self.emit_i32(disp);
                    locals.push((name.clone(), disp, final_ty));
                }
                SysStmt::Assign { name, value, .. } => {
                    let _ = self.emit_expr(value, locals)?;
                    let (disp, _) = Self::lookup_local(locals, name)?;
                    self.emit(&[0x48, 0x89, 0x85]);
                    self.emit_i32(disp);
                }
                SysStmt::FieldAssign {
                    base, field, value, ..
                } => {
                    let (disp, bty) = Self::lookup_local(locals, base)?;
                    let sname = match bty {
                        SysType::Struct(s) => s.clone(),
                        _ => return Err(format!("field assign on non-struct `{base}`")),
                    };
                    let off = self
                        .layouts
                        .get(&sname)
                        .and_then(|l| l.field_offsets.get(field))
                        .map(|(o, _)| *o)
                        .ok_or_else(|| format!("unknown field `{sname}.{field}`"))?;
                    // eval value -> rax, push rax; load base ptr -> rcx; pop rdx; mov [rcx + off], rdx
                    let _ = self.emit_expr(value, locals)?;
                    self.emit(&[0x50]); // push rax
                    self.emit(&[0x48, 0x8B, 0x8D]); // mov rcx, [rbp + disp]
                    self.emit_i32(disp);
                    self.emit(&[0x5A]); // pop rdx
                    if off == 0 {
                        self.emit(&[0x48, 0x89, 0x11]); // mov [rcx], rdx
                    } else {
                        self.emit(&[0x48, 0x89, 0x91]); // mov [rcx + disp32], rdx
                        self.emit_i32(off as i32);
                    }
                }
                SysStmt::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    let l_else = self.new_label();
                    let l_end = self.new_label();
                    let _ = self.emit_expr(cond, locals)?;
                    self.emit(&[0x48, 0x85, 0xC0]); // test rax, rax
                    self.emit_je(l_else);
                    let saved = locals.len();
                    self.emit_stmts(then_body, locals, max_slots)?;
                    locals.truncate(saved);
                    self.emit_jmp(l_end);
                    self.bind(l_else);
                    let saved2 = locals.len();
                    self.emit_stmts(else_body, locals, max_slots)?;
                    locals.truncate(saved2);
                    self.bind(l_end);
                }
                SysStmt::While { cond, body, .. } => {
                    let l_hdr = self.new_label();
                    let l_end = self.new_label();
                    self.bind(l_hdr);
                    let _ = self.emit_expr(cond, locals)?;
                    self.emit(&[0x48, 0x85, 0xC0]);
                    self.emit_je(l_end);
                    let saved = locals.len();
                    self.emit_stmts(body, locals, max_slots)?;
                    locals.truncate(saved);
                    self.emit_jmp(l_hdr);
                    self.bind(l_end);
                }
                SysStmt::Return { value, .. } => {
                    let _ = self.emit_expr(value, locals)?;
                    self.emit(&[0x48, 0x89, 0xEC, 0x5D, 0xC3]);
                }
                SysStmt::ExprStmt { expr, .. } => {
                    let _ = self.emit_expr(expr, locals)?;
                }
            }
        }
        Ok(())
    }

    fn emit_expr(
        &mut self,
        e: &SysExpr,
        locals: &[(String, i32, SysType)],
    ) -> Result<SysType, String> {
        match e {
            SysExpr::Int(v, _) => {
                self.emit(&[0x48, 0xB8]);
                self.emit_i64(*v);
                Ok(SysType::I64)
            }
            SysExpr::Bool(b, _) => {
                if *b {
                    self.emit(&[0xB8, 0x01, 0x00, 0x00, 0x00]);
                } else {
                    self.emit(&[0x31, 0xC0]);
                }
                Ok(SysType::Bool)
            }
            SysExpr::Str(bytes, _) => {
                let off = self.intern_string(bytes);
                self.emit_lea_rdata_rax(off);
                Ok(SysType::I64)
            }
            SysExpr::Sizeof(sname, _) => {
                let sz = self
                    .layouts
                    .get(sname)
                    .map(|l| l.size_bytes)
                    .ok_or_else(|| format!("unknown struct `{sname}`"))?;
                self.emit(&[0x48, 0xB8]);
                self.emit_i64(sz);
                Ok(SysType::I64)
            }
            SysExpr::Var(name, _) => {
                let (disp, ty) = Self::lookup_local(locals, name)?;
                let ret_ty = ty.clone();
                self.emit(&[0x48, 0x8B, 0x85]);
                self.emit_i32(disp);
                Ok(ret_ty)
            }
            SysExpr::Unary(op, inner, _) => {
                let ty = self.emit_expr(inner, locals)?;
                match op {
                    SysUnOp::Neg => {
                        self.emit(&[0x48, 0xF7, 0xD8]); // neg rax
                        Ok(SysType::I64)
                    }
                    SysUnOp::Not => {
                        self.emit(&[0x48, 0x85, 0xC0, 0x0F, 0x94, 0xC0, 0x48, 0x0F, 0xB6, 0xC0]);
                        let _ = ty;
                        Ok(SysType::Bool)
                    }
                }
            }
            SysExpr::Binary(SysBinOp::And, a, b, _) => {
                let l_false = self.new_label();
                let l_done = self.new_label();
                let _ = self.emit_expr(a, locals)?;
                self.emit(&[0x48, 0x85, 0xC0]);
                self.emit_je(l_false);
                let _ = self.emit_expr(b, locals)?;
                self.emit(&[0x48, 0x85, 0xC0, 0x0F, 0x95, 0xC0, 0x48, 0x0F, 0xB6, 0xC0]);
                self.emit_jmp(l_done);
                self.bind(l_false);
                self.emit(&[0x31, 0xC0]);
                self.bind(l_done);
                Ok(SysType::Bool)
            }
            SysExpr::Binary(SysBinOp::Or, a, b, _) => {
                let l_true = self.new_label();
                let l_done = self.new_label();
                let _ = self.emit_expr(a, locals)?;
                self.emit(&[0x48, 0x85, 0xC0]);
                self.emit_jne(l_true);
                let _ = self.emit_expr(b, locals)?;
                self.emit(&[0x48, 0x85, 0xC0, 0x0F, 0x95, 0xC0, 0x48, 0x0F, 0xB6, 0xC0]);
                self.emit_jmp(l_done);
                self.bind(l_true);
                self.emit(&[0xB8, 0x01, 0x00, 0x00, 0x00]);
                self.bind(l_done);
                Ok(SysType::Bool)
            }
            SysExpr::Binary(op, a, b, _) => {
                let _ = self.emit_expr(a, locals)?;
                self.emit(&[0x50]); // push rax (lhs)
                let _ = self.emit_expr(b, locals)?;
                self.emit(&[0x48, 0x89, 0xC1, 0x58]); // mov rcx, rax (rhs); pop rax (lhs)
                let ret_ty = match op {
                    SysBinOp::Add => {
                        self.emit(&[0x48, 0x01, 0xC8]);
                        SysType::I64
                    }
                    SysBinOp::Sub => {
                        self.emit(&[0x48, 0x29, 0xC8]);
                        SysType::I64
                    }
                    SysBinOp::Mul => {
                        self.emit(&[0x48, 0x0F, 0xAF, 0xC1]);
                        SysType::I64
                    }
                    SysBinOp::Div => {
                        self.emit(&[0x48, 0x99, 0x48, 0xF7, 0xF9]);
                        SysType::I64
                    }
                    SysBinOp::Rem => {
                        self.emit(&[0x48, 0x99, 0x48, 0xF7, 0xF9, 0x48, 0x89, 0xD0]);
                        SysType::I64
                    }
                    SysBinOp::Shl => {
                        self.emit(&[0x48, 0xD3, 0xE0]);
                        SysType::I64
                    }
                    SysBinOp::Shr => {
                        self.emit(&[0x48, 0xD3, 0xF8]);
                        SysType::I64
                    }
                    SysBinOp::BitAnd => {
                        self.emit(&[0x48, 0x21, 0xC8]);
                        SysType::I64
                    }
                    SysBinOp::BitOr => {
                        self.emit(&[0x48, 0x09, 0xC8]);
                        SysType::I64
                    }
                    SysBinOp::BitXor => {
                        self.emit(&[0x48, 0x31, 0xC8]);
                        SysType::I64
                    }
                    SysBinOp::Eq => {
                        self.emit(&[0x48, 0x39, 0xC8, 0x0F, 0x94, 0xC0, 0x48, 0x0F, 0xB6, 0xC0]);
                        SysType::Bool
                    }
                    SysBinOp::Ne => {
                        self.emit(&[0x48, 0x39, 0xC8, 0x0F, 0x95, 0xC0, 0x48, 0x0F, 0xB6, 0xC0]);
                        SysType::Bool
                    }
                    SysBinOp::Lt => {
                        self.emit(&[0x48, 0x39, 0xC8, 0x0F, 0x9C, 0xC0, 0x48, 0x0F, 0xB6, 0xC0]);
                        SysType::Bool
                    }
                    SysBinOp::Le => {
                        self.emit(&[0x48, 0x39, 0xC8, 0x0F, 0x9E, 0xC0, 0x48, 0x0F, 0xB6, 0xC0]);
                        SysType::Bool
                    }
                    SysBinOp::Gt => {
                        self.emit(&[0x48, 0x39, 0xC8, 0x0F, 0x9F, 0xC0, 0x48, 0x0F, 0xB6, 0xC0]);
                        SysType::Bool
                    }
                    SysBinOp::Ge => {
                        self.emit(&[0x48, 0x39, 0xC8, 0x0F, 0x9D, 0xC0, 0x48, 0x0F, 0xB6, 0xC0]);
                        SysType::Bool
                    }
                    SysBinOp::And | SysBinOp::Or => unreachable!(),
                };
                Ok(ret_ty)
            }
            SysExpr::Index(base, idx, _) => {
                // Byte-slice indexing `base[idx]` -> movzx rax, byte [base + idx]
                let _ = self.emit_expr(base, locals)?;
                self.emit(&[0x50]);
                let _ = self.emit_expr(idx, locals)?;
                self.emit(&[0x59, 0x48, 0x01, 0xC1, 0x48, 0x0F, 0xB6, 0x01]);
                Ok(SysType::I64)
            }
            SysExpr::Field(base, field, _) => {
                let bty = self.emit_expr(base, locals)?;
                let sname = match bty {
                    SysType::Struct(s) => s,
                    _ => return Err(format!("field read `.{field}` on non-struct")),
                };
                let (off, fty) = self
                    .layouts
                    .get(&sname)
                    .and_then(|l| l.field_offsets.get(field))
                    .cloned()
                    .ok_or_else(|| format!("unknown field `{sname}.{field}`"))?;
                if off == 0 {
                    self.emit(&[0x48, 0x8B, 0x00]); // mov rax, [rax]
                } else {
                    self.emit(&[0x48, 0x8B, 0x80]); // mov rax, [rax + disp32]
                    self.emit_i32(off as i32);
                }
                Ok(fty)
            }
            SysExpr::Call(name, args, _) => {
                if name == "fn_addr" {
                    if let Some(SysExpr::Var(fname, _)) = args.first() {
                        let l = self.fn_label(fname);
                        self.emit(&[0x48, 0x8D, 0x05]); // lea rax, [rip + fn_lbl]
                        self.emit_reloc(RelocKind::Label, l);
                        return Ok(SysType::I64);
                    }
                    return Err("fn_addr requires function identifier".to_string());
                }
                if args.len() > 6 {
                    return Err(format!("call `{name}` exceeds 6 args"));
                }
                for a in args {
                    let _ = self.emit_expr(a, locals)?;
                    self.emit(&[0x50]); // push rax
                }
                // Pop args in reverse into [rcx, rdx, r8, r9, r10, r11]
                for idx in (0..args.len()).rev() {
                    match idx {
                        0 => self.emit(&[0x59]),       // pop rcx
                        1 => self.emit(&[0x5A]),       // pop rdx
                        2 => self.emit(&[0x41, 0x58]), // pop r8
                        3 => self.emit(&[0x41, 0x59]), // pop r9
                        4 => self.emit(&[0x41, 0x5A]), // pop r10
                        5 => self.emit(&[0x41, 0x5B]), // pop r11
                        _ => unreachable!(),
                    }
                }
                match name.as_str() {
                    "load8" => self.emit(&[0x48, 0x0F, 0xB6, 0x01]),
                    "store8" => self.emit(&[0x88, 0x11, 0x31, 0xC0]),
                    "load32" => self.emit(&[0x8B, 0x01]),
                    "store32" => self.emit(&[0x89, 0x11, 0x31, 0xC0]),
                    "load64" => self.emit(&[0x48, 0x8B, 0x01]),
                    "store64" => self.emit(&[0x48, 0x89, 0x11, 0x31, 0xC0]),
                    "f64_add" => self.emit(&[
                        0x66, 0x48, 0x0F, 0x6E, 0xC1, // movq xmm0, rcx
                        0x66, 0x48, 0x0F, 0x6E, 0xCA, // movq xmm1, rdx
                        0xF2, 0x0F, 0x58, 0xC1, // addsd xmm0, xmm1
                        0x66, 0x48, 0x0F, 0x7E, 0xC0, // movq rax, xmm0
                    ]),
                    "f64_sub" => self.emit(&[
                        0x66, 0x48, 0x0F, 0x6E, 0xC1, 0x66, 0x48, 0x0F, 0x6E, 0xCA, 0xF2, 0x0F,
                        0x5C, 0xC1, // subsd xmm0, xmm1
                        0x66, 0x48, 0x0F, 0x7E, 0xC0,
                    ]),
                    "f64_mul" => self.emit(&[
                        0x66, 0x48, 0x0F, 0x6E, 0xC1, 0x66, 0x48, 0x0F, 0x6E, 0xCA, 0xF2, 0x0F,
                        0x59, 0xC1, // mulsd xmm0, xmm1
                        0x66, 0x48, 0x0F, 0x7E, 0xC0,
                    ]),
                    "f64_div" => self.emit(&[
                        0x66, 0x48, 0x0F, 0x6E, 0xC1, 0x66, 0x48, 0x0F, 0x6E, 0xCA, 0xF2, 0x0F,
                        0x5E, 0xC1, // divsd xmm0, xmm1
                        0x66, 0x48, 0x0F, 0x7E, 0xC0,
                    ]),
                    "f64_sqrt" => self.emit(&[
                        0x66, 0x48, 0x0F, 0x6E, 0xC1, 0xF2, 0x0F, 0x51,
                        0xC0, // sqrtsd xmm0, xmm0
                        0x66, 0x48, 0x0F, 0x7E, 0xC0,
                    ]),
                    "rdtsc_now" => self.emit(&[
                        0x0F, 0x31, // rdtsc -> edx:eax
                        0x48, 0xC1, 0xE2, 0x20, // shl rdx, 32
                        0x48, 0x09, 0xD0, // or rax, rdx
                    ]),
                    "f64_to_f32_bits" => self.emit(&[
                        0x66, 0x48, 0x0F, 0x6E, 0xC1, // movq xmm0, rcx
                        0xF2, 0x0F, 0x5A, 0xC0, // cvtsd2ss xmm0, xmm0
                        0x66, 0x0F, 0x7E, 0xC0, // movd eax, xmm0
                    ]),
                    "f32_bits_to_f64" => self.emit(&[
                        0x66, 0x0F, 0x6E, 0xC1, // movd xmm0, ecx
                        0xF3, 0x0F, 0x5A, 0xC0, // cvtss2sd xmm0, xmm0
                        0x66, 0x48, 0x0F, 0x7E, 0xC0, // movq rax, xmm0
                    ]),
                    "f64_load" => self.emit(&[
                        0xF2, 0x0F, 0x10, 0x01, // movsd xmm0, [rcx]
                        0x66, 0x48, 0x0F, 0x7E, 0xC0, // movq rax, xmm0
                    ]),
                    "f64_store" => self.emit(&[
                        0x66, 0x48, 0x0F, 0x6E, 0xC2, // movq xmm0, rdx
                        0xF2, 0x0F, 0x11, 0x01, // movsd [rcx], xmm0
                        0x31, 0xC0, // xor eax, eax
                    ]),
                    "i64_to_f64" => self.emit(&[
                        0xF2, 0x48, 0x0F, 0x2A, 0xC1, // cvtsi2sd xmm0, rcx
                        0x66, 0x48, 0x0F, 0x7E, 0xC0, // movq rax, xmm0
                    ]),
                    "f64_to_i64" => self.emit(&[
                        0x66, 0x48, 0x0F, 0x6E, 0xC1, // movq xmm0, rcx
                        0xF2, 0x48, 0x0F, 0x2C, 0xC0, // cvttsd2si rax, xmm0
                    ]),
                    "avx2_fma8" => self.emit(&[
                        0xC4, 0xC2, 0x7D, 0x18, 0x01, // vbroadcastss ymm0, dword ptr [r9]
                        0xC5, 0xFC, 0x10, 0x09, // vmovups ymm1, ymmword ptr [rcx]
                        0xC5, 0xFC, 0x10, 0x12, // vmovups ymm2, ymmword ptr [rdx]
                        0xC4, 0xE2, 0x75, 0xB8, 0xD0, // vfmadd231ps ymm2, ymm1, ymm0
                        0xC4, 0xC1, 0x7C, 0x11, 0x10, // vmovups ymmword ptr [r8], ymm2
                        0xC5, 0xF8, 0x77, // vzeroupper
                        0x31, 0xC0, // xor eax, eax
                    ]),
                    "avx2_fma_tile1x32" => self.emit(&[
                        0xC4, 0xC1, 0x7C, 0x10, 0x00, // vmovups ymm0, [r8]
                        0xC4, 0xC1, 0x7C, 0x10, 0x48, 0x20, // vmovups ymm1, [r8+32]
                        0xC4, 0xC1, 0x7C, 0x10, 0x50, 0x40, // vmovups ymm2, [r8+64]
                        0xC4, 0xC1, 0x7C, 0x10, 0x58, 0x60, // vmovups ymm3, [r8+96]
                        0x4D, 0x85, 0xC9, // test r9, r9
                        0x7E, 0x38, // jle +56
                        0xC4, 0xE2, 0x7D, 0x18, 0x21, // vbroadcastss ymm4, [rcx]
                        0xC5, 0xFC, 0x10, 0x2A, // vmovups ymm5, [rdx]
                        0xC4, 0xE2, 0x5D, 0xB8, 0xC5, // vfmadd231ps ymm0, ymm4, ymm5
                        0xC5, 0xFC, 0x10, 0x6A, 0x20, // vmovups ymm5, [rdx+32]
                        0xC4, 0xE2, 0x5D, 0xB8, 0xCD, // vfmadd231ps ymm1, ymm4, ymm5
                        0xC5, 0xFC, 0x10, 0x6A, 0x40, // vmovups ymm5, [rdx+64]
                        0xC4, 0xE2, 0x5D, 0xB8, 0xD5, // vfmadd231ps ymm2, ymm4, ymm5
                        0xC5, 0xFC, 0x10, 0x6A, 0x60, // vmovups ymm5, [rdx+96]
                        0xC4, 0xE2, 0x5D, 0xB8, 0xDD, // vfmadd231ps ymm3, ymm4, ymm5
                        0x48, 0x83, 0xC1, 0x04, // add rcx, 4
                        0x4C, 0x01, 0xD2, // add rdx, r10
                        0x49, 0xFF, 0xC9, // dec r9
                        0x75, 0xC8, // jnz -56
                        0xC4, 0xC1, 0x7C, 0x11, 0x00, // vmovups [r8], ymm0
                        0xC4, 0xC1, 0x7C, 0x11, 0x48, 0x20, // vmovups [r8+32], ymm1
                        0xC4, 0xC1, 0x7C, 0x11, 0x50, 0x40, // vmovups [r8+64], ymm2
                        0xC4, 0xC1, 0x7C, 0x11, 0x58, 0x60, // vmovups [r8+96], ymm3
                        0xC5, 0xF8, 0x77, // vzeroupper
                        0x31, 0xC0, // xor eax, eax
                    ]),
                    "$buf" => self.emit_lea_bss_rax(8),
                    "$dscale" | "$dadd" | "$dsub" | "$dmix" | "$dmul" | "$ddiv" | "$dwhole"
                    | "$drem" => self.emit_decimal(name),
                    "mem_alloc" => {
                        let l = self.fn_label("__rt_mem_alloc");
                        self.emit_call_lbl(l);
                    }
                    "win_print_str" => {
                        let l = self.fn_label("__rt_win_print_str");
                        self.emit_call_lbl(l);
                    }
                    "win_read_file" => {
                        let l = self.fn_label("__rt_win_read_file");
                        self.emit_call_lbl(l);
                    }
                    "win_write_file" => {
                        let l = self.fn_label("__rt_win_write_file");
                        self.emit_call_lbl(l);
                    }
                    "win_get_arg" => {
                        let l = self.fn_label("__rt_win_get_arg");
                        self.emit_call_lbl(l);
                    }
                    "win_exit" => {
                        let l = self.fn_label("__rt_win_exit");
                        self.emit_call_lbl(l);
                    }
                    "win_create_thread" => {
                        let l = self.fn_label("__rt_create_thread");
                        self.emit_call_lbl(l);
                    }
                    "win_wait_object" => {
                        let l = self.fn_label("__rt_wait_object");
                        self.emit_call_lbl(l);
                    }
                    "win_close_handle" => {
                        let l = self.fn_label("__rt_close_handle");
                        self.emit_call_lbl(l);
                    }
                    other => {
                        let l = self.fn_label(other);
                        self.emit_call_lbl(l);
                    }
                }
                Ok(SysType::I64)
            }
        }
    }

    fn build_pe64(mut self) -> Result<Vec<u8>, String> {
        const IMAGE_BASE: u64 = 0x0000_0001_4000_0000;
        const SECT_ALIGN: u32 = 0x1000;
        const FILE_ALIGN: u32 = 0x0200;
        const TEXT_RVA: u32 = 0x1000;
        const TEXT_RAW: u32 = 0x0200;

        let align_up = |v: usize, a: usize| (v + a - 1) & !(a - 1);
        let text_vsize = align_up(self.code.len().max(1), SECT_ALIGN as usize) as u32;
        let text_raw_size = align_up(self.code.len().max(1), FILE_ALIGN as usize) as u32;
        let rdata_rva = TEXT_RVA + text_vsize;
        let rdata_raw = TEXT_RAW + text_raw_size;
        let rdata_vsize = align_up(self.rdata.len().max(1), SECT_ALIGN as usize) as u32;
        let rdata_raw_size = align_up(self.rdata.len().max(1), FILE_ALIGN as usize) as u32;
        let bss_rva = rdata_rva + rdata_vsize;

        // Populate PE64 Import Table for 9 KERNEL32.dll functions
        let imports: [&[u8]; 9] = [
            b"GetStdHandle\0",
            b"WriteFile\0",
            b"ExitProcess\0",
            b"CreateFileA\0",
            b"ReadFile\0",
            b"CloseHandle\0",
            b"GetCommandLineA\0",
            b"CreateThread\0",
            b"WaitForSingleObject\0",
        ];
        put_u32(
            &mut self.rdata,
            OFF_IMPORT_DESC as usize,
            rdata_rva + OFF_ILT,
        );
        put_u32(
            &mut self.rdata,
            OFF_IMPORT_DESC as usize + 12,
            rdata_rva + OFF_DLL_NAME,
        );
        put_u32(
            &mut self.rdata,
            OFF_IMPORT_DESC as usize + 16,
            rdata_rva + OFF_IAT,
        );

        let mut hn_off = OFF_HINTS as usize;
        for (idx, imp_name) in imports.iter().enumerate() {
            let entry_rva = (rdata_rva + hn_off as u32) as u64;
            put_u64(&mut self.rdata, OFF_ILT as usize + idx * 8, entry_rva);
            put_u64(&mut self.rdata, OFF_IAT as usize + idx * 8, entry_rva);
            self.rdata[hn_off + 2..hn_off + 2 + imp_name.len()].copy_from_slice(imp_name);
            hn_off += 2 + imp_name.len();
            if hn_off % 2 != 0 {
                hn_off += 1;
            }
        }

        // Resolve all relocations
        for r in &self.relocs {
            let disp: i32 = match r.kind {
                RelocKind::Label => {
                    let target_off = self.labels[r.target];
                    if target_off == usize::MAX {
                        return Err(format!("unresolved label id {}", r.target));
                    }
                    (target_off as isize - (r.patch_off + 4) as isize) as i32
                }
                RelocKind::IatSlot => {
                    let target_rva = rdata_rva + OFF_IAT + (r.target as u32) * 8;
                    let next_rip = TEXT_RVA + (r.patch_off as u32) + 4;
                    (target_rva as i64 - next_rip as i64) as i32
                }
                RelocKind::RdataOff => {
                    let target_rva = rdata_rva + (r.target as u32);
                    let next_rip = TEXT_RVA + (r.patch_off as u32) + 4;
                    (target_rva as i64 - next_rip as i64) as i32
                }
                RelocKind::BssOff => {
                    let target_rva = bss_rva + (r.target as u32);
                    let next_rip = TEXT_RVA + (r.patch_off as u32) + 4;
                    (target_rva as i64 - next_rip as i64) as i32
                }
            };
            self.code[r.patch_off..r.patch_off + 4].copy_from_slice(&disp.to_le_bytes());
        }

        let total_size = (rdata_raw + rdata_raw_size) as usize;
        let mut img = vec![0u8; total_size];
        img[0] = b'M';
        img[1] = b'Z';
        put_u32(&mut img, 0x3C, 0x80);
        img[0x80..0x84].copy_from_slice(b"PE\0\0");

        let coff = 0x84usize;
        put_u16(&mut img, coff, 0x8664); // AMD64
        put_u16(&mut img, coff + 2, 3); // .text, .rdata, .bss
        put_u32(&mut img, coff + 4, 0x6765_0144); // Deterministic timestamp
        put_u16(&mut img, coff + 16, 0x00F0); // SizeOfOptionalHeader
        put_u16(&mut img, coff + 18, 0x0022); // EXECUTABLE_IMAGE | LARGE_ADDRESS_AWARE

        let opt = 0x98usize;
        put_u16(&mut img, opt, 0x020B); // PE32+
        img[opt + 2] = 14;
        put_u32(&mut img, opt + 4, text_raw_size);
        put_u32(&mut img, opt + 8, rdata_raw_size);
        put_u32(&mut img, opt + 12, ARENA_BSS_SIZE);
        put_u32(&mut img, opt + 16, TEXT_RVA);
        put_u32(&mut img, opt + 20, TEXT_RVA);
        put_u64(&mut img, opt + 24, IMAGE_BASE);
        put_u32(&mut img, opt + 32, SECT_ALIGN);
        put_u32(&mut img, opt + 36, FILE_ALIGN);
        put_u16(&mut img, opt + 40, 6);
        put_u16(&mut img, opt + 48, 6);
        put_u32(&mut img, opt + 56, bss_rva + ARENA_BSS_SIZE);
        put_u32(&mut img, opt + 60, FILE_ALIGN);
        put_u16(&mut img, opt + 68, 3); // CONSOLE
        put_u16(&mut img, opt + 70, 0x0100); // NX_COMPAT
        put_u64(&mut img, opt + 72, 0x0080_0000); // 8 MiB stack reserve
        put_u64(&mut img, opt + 80, 0x0002_0000); // 128 KiB stack commit
        put_u64(&mut img, opt + 88, 0x0010_0000);
        put_u64(&mut img, opt + 96, 0x0000_1000);
        put_u32(&mut img, opt + 108, 16);
        put_u32(&mut img, opt + 120, rdata_rva + OFF_IMPORT_DESC);
        put_u32(&mut img, opt + 124, 40);
        put_u32(&mut img, opt + 208, rdata_rva + OFF_IAT);
        put_u32(&mut img, opt + 212, 80);

        // Section 1: .text
        let sh1 = opt + 0xF0;
        img[sh1..sh1 + 8].copy_from_slice(b".text\0\0\0");
        put_u32(&mut img, sh1 + 8, self.code.len() as u32);
        put_u32(&mut img, sh1 + 12, TEXT_RVA);
        put_u32(&mut img, sh1 + 16, text_raw_size);
        put_u32(&mut img, sh1 + 20, TEXT_RAW);
        put_u32(&mut img, sh1 + 36, 0x6000_0020);

        // Section 2: .rdata
        let sh2 = sh1 + 40;
        img[sh2..sh2 + 8].copy_from_slice(b".rdata\0\0");
        put_u32(&mut img, sh2 + 8, self.rdata.len() as u32);
        put_u32(&mut img, sh2 + 12, rdata_rva);
        put_u32(&mut img, sh2 + 16, rdata_raw_size);
        put_u32(&mut img, sh2 + 20, rdata_raw);
        put_u32(&mut img, sh2 + 36, 0x4000_0040);

        // Section 3: .bss (16 MiB RW linear arena heap — 0 bytes on disk!)
        let sh3 = sh2 + 40;
        img[sh3..sh3 + 8].copy_from_slice(b".bss\0\0\0\0");
        put_u32(&mut img, sh3 + 8, ARENA_BSS_SIZE);
        put_u32(&mut img, sh3 + 12, bss_rva);
        put_u32(&mut img, sh3 + 16, 0);
        put_u32(&mut img, sh3 + 20, 0);
        put_u32(&mut img, sh3 + 36, 0xC000_0080);

        img[TEXT_RAW as usize..TEXT_RAW as usize + self.code.len()].copy_from_slice(&self.code);
        img[rdata_raw as usize..rdata_raw as usize + self.rdata.len()].copy_from_slice(&self.rdata);
        Ok(img)
    }
}

#[inline]
fn put_u16(buf: &mut [u8], off: usize, v: u16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}
#[inline]
fn put_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
#[inline]
fn put_u64(buf: &mut [u8], off: usize, v: u64) {
    buf[off..off + 8].copy_from_slice(&v.to_le_bytes());
}

/// Compile extended Systems `.z0` source (arrays, heap, strings, structs, Win32 syscalls) to a standalone Win64 `PE64` `.exe`!
pub fn compile_z0_sys_to_pe64(src: &str) -> Result<Vec<u8>, String> {
    let prog = parse_z0_sys(src).map_err(|(s, m)| format!("{}:{}: {m}", s.line, s.col))?;
    let entry = prog
        .functions
        .iter()
        .find(|f| f.name == "main")
        .ok_or("missing entry point: fn main() -> i64")?;
    if !entry.params.is_empty() || entry.ret_ty != SysType::I64 {
        return Err("expected fn main() -> i64".into());
    }
    let layouts = typecheck_z0_sys(&prog)?;
    let mut cg = SysCodegen::new(layouts);
    cg.emit_startup_and_runtime();
    for f in &prog.functions {
        cg.emit_function(f)?;
    }
    if cg.fn_labels.contains_key("$number") {
        cg.emit_number_printer();
    }
    if let Some(&fail) = cg.fn_labels.get("$derror") {
        cg.emit_decimal_error(fail);
    }
    cg.build_pe64()
}
