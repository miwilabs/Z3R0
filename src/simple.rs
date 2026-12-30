// Script keywords are contextual. A normal source file never allocates a second token list.
use super::{SysSpan, SysTok, SysTokKind::*};

pub(super) fn lower(tokens: Vec<SysTok>) -> Result<Vec<SysTok>, (SysSpan, String)> {
    if !matches!(&tokens[0].kind, Ident(id) if id=="print" || id=="repeat") {
        return Ok(tokens);
    }
    let mut out = Vec::new();
    let mut input = tokens.into_iter();
    let mut depth = 0usize;
    let mut declared = 0usize;
    let mut span = SysSpan { line: 1, col: 1 };
    macro_rules! emit {
        ($($kind:expr),+ $(,)?) => {$(out.push(SysTok{kind:$kind,span});)+};
    }
    emit!(
        Fn,
        Ident("main".into()),
        LParen,
        RParen,
        Arrow,
        TyI64,
        LBrace
    );

    loop {
        let t = input.next().unwrap();
        span = t.span;
        match t.kind {
            Ident(id) if id == "print" => {
                let Some(SysTok {
                    kind: Str(mut text),
                    ..
                }) = input.next()
                else {
                    return Err((
                        span,
                        "Put the words in quotes, like print \"Hello\".".into(),
                    ));
                };
                text.push(b'\n');
                let len = text.len() as i64;
                emit!(
                    Ident("win_print_str".into()),
                    LParen,
                    Str(text),
                    Comma,
                    Int(len),
                    RParen,
                    Semi
                );
            }
            Ident(id) if id == "repeat" => {
                let Some(SysTok {
                    kind: Int(count @ 0..=10000),
                    ..
                }) = input.next()
                else {
                    return Err((span, "Use a repeat count from 0 to 10000.".into()));
                };
                if !matches!(input.next().map(|t|t.kind), Some(Ident(id)) if id=="times") {
                    return Err((span, "Write repeat 3 times, then finish with end.".into()));
                }
                if depth >= 8 {
                    return Err((span, "Use at most eight nested repeats.".into()));
                }
                let counter = || Ident(((b'a' + depth as u8) as char).to_string());
                if depth == declared {
                    emit!(Let, Mut, counter(), Colon, TyI64);
                    declared += 1;
                } else {
                    emit!(counter());
                }
                emit!(
                    Eq,
                    Int(count),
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
                depth += 1;
            }
            Ident(id) if id == "end" && depth > 0 => {
                declared = depth; // Counters inside this block leave scope here.
                depth -= 1;
                emit!(RBrace);
            }
            Eof if depth == 0 => break,
            Eof => return Err((span, "Add end to finish the repeat.".into())),
            _ => return Err((span, "Expected print, repeat or a matching end.".into())),
        }
    }
    emit!(
        Ident("win_exit".into()),
        LParen,
        Int(0),
        RParen,
        Semi,
        Return,
        Int(0),
        Semi,
        RBrace,
        Eof
    );
    Ok(out)
}
