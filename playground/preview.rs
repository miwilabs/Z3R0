//! A small, bounded evaluator for the browser only. Shares the bootstrap's
//! script grammar, type checks and lowered AST. No OS calls or raw addresses.
use std::fmt::Write;
use z3r0::{SysBinOp as Op, SysExpr as Expr, SysProgram, SysStmt as Stmt, SysTokKind, SysUnOp};

const INPUT_LIMIT: usize = 4096;
const OUTPUT_LIMIT: usize = 8192;
const LIMIT: &str = "This took too many steps. Try a smaller loop or check its stopping rule.";
const INVALID: &str = "This operation is unavailable in the script playground.";
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, Copy)]
enum Value<'a> {
    Number(i64),
    Bytes(&'a [u8]),
}
use Value::*;
impl Value<'_> {
    fn number(self) -> Result<i64> {
        match self {
            Number(n) => Ok(n),
            _ => Err(INVALID),
        }
    }
}
type Frame<'a> = Vec<(&'a str, Value<'a>)>;

struct Preview<'a> {
    program: &'a SysProgram,
    steps: u32,
    output: String,
    exited: bool,
}

const SCALE: i128 = 1_000_000_000;
fn decimal(op: &str, x: i64, y: i64) -> Result<i64> {
    let (a, b) = (x as i128, y as i128);
    let rounded = |n: i128, d: i128| -> Result<i128> {
        if d == 0 {
            return Err("You cannot divide by zero.");
        }
        Ok(((n.abs() + d.abs() / 2) / d.abs()) * n.signum() * d.signum())
    };
    let value = match op {
        "$dscale" => a * SCALE,
        "$dadd" => a + b,
        "$dsub" => a - b,
        "$dmix" => a * b,
        "$ddiv" => rounded(a * SCALE, b)?,
        "$dwhole" => rounded(a, b)?,
        "$dmul" => rounded(a * b, SCALE)?,
        "$drem" => a.checked_rem(b).ok_or("You cannot divide by zero.")?,
        _ => return Err(INVALID),
    };
    if value.abs() > i64::MAX as i128 {
        return Err("This decimal is too large.");
    }
    Ok(value as i64)
}

impl<'a> Preview<'a> {
    fn tick(&mut self, depth: usize) -> Result<()> {
        if depth > 160 {
            return Err("Too many nested calls. Check when your function stops.");
        }
        self.steps = self.steps.checked_sub(1).ok_or(LIMIT)?;
        Ok(())
    }

    fn check_output(&self) -> Result<()> {
        if self.output.len() > OUTPUT_LIMIT {
            Err("The output is full. Try printing fewer lines.")
        } else {
            Ok(())
        }
    }

    fn call(&mut self, name: &str, args: &[Value<'a>], depth: usize) -> Result<i64> {
        self.tick(depth)?;
        match (name, args) {
            ("win_exit", [Number(0)]) => self.exited = true,
            ("win_print_str", [Bytes(bytes), Number(n)]) if *n == bytes.len() as i64 => {
                self.output
                    .push_str(std::str::from_utf8(bytes).map_err(|_| INVALID)?);
            }
            ("$number", [Number(n)]) => writeln!(self.output, "{n}").unwrap(),
            ("$buf", []) => return Ok(0),
            ("$dscale", [Number(x)]) => return decimal(name, *x, 0),
            (op, [Number(x), Number(y)]) if op.starts_with("$d") => return decimal(op, *x, *y),
            ("script_decimal", [Number(x), Number(0)]) => {
                let m = (*x as i128).abs();
                if *x < 0 {
                    self.output.push('-');
                }
                write!(self.output, "{}", m / SCALE).unwrap();
                if m % SCALE != 0 {
                    let digits = format!(".{:09}", m % SCALE);
                    self.output.push_str(digits.trim_end_matches('0'));
                }
                self.output.push('\n');
            }
            ("script_equal", [Bytes(a), Bytes(b)]) => return Ok((a == b) as i64),
            ("load64", [Bytes(b)]) if b.len() >= 8 => {
                return Ok(i64::from_le_bytes(b[..8].try_into().unwrap()));
            }
            _ if name == "main" || name.starts_with("$f") => {
                let f = self
                    .program
                    .functions
                    .iter()
                    .find(|f| f.name == name)
                    .ok_or(INVALID)?;
                let mut locals = f
                    .params
                    .iter()
                    .zip(args)
                    .map(|((k, _), v)| (k.as_str(), *v))
                    .collect();
                return Ok(self.block(&f.body, &mut locals, depth + 1)?.unwrap_or(0));
            }
            _ => return Err(INVALID),
        }
        self.check_output()?;
        Ok(0)
    }

    fn expr(&mut self, expr: &'a Expr, locals: &Frame<'a>, depth: usize) -> Result<Value<'a>> {
        self.tick(depth)?;
        let n = match expr {
            Expr::Int(n, _) => *n,
            Expr::Bool(b, _) => *b as i64,
            Expr::Str(b, _) => return Ok(Bytes(b)),
            Expr::Var(k, _) => {
                return locals
                    .iter()
                    .rev()
                    .find(|(name, _)| *name == k)
                    .map(|(_, v)| *v)
                    .ok_or(INVALID)
            }
            Expr::Unary(op, e, _) => {
                let a = self.expr(e, locals, depth + 1)?.number()?;
                match op {
                    SysUnOp::Neg => a.wrapping_neg(),
                    SysUnOp::Not => (a == 0) as i64,
                }
            }
            Expr::Binary(op, l, r, _) => {
                let a = self.expr(l, locals, depth + 1)?;
                if let (Bytes(bytes), Op::Add, Expr::Int(8, _)) = (a, op, r.as_ref()) {
                    return Ok(Bytes(bytes.get(8..).ok_or(INVALID)?));
                }
                let a = a.number()?;
                if *op == Op::And && a == 0 {
                    return Ok(Number(0));
                }
                if *op == Op::Or && a != 0 {
                    return Ok(Number(1));
                }
                let b = self.expr(r, locals, depth + 1)?.number()?;
                match op {
                    Op::Add => a.wrapping_add(b),
                    Op::Sub => a.wrapping_sub(b),
                    Op::Mul => a.wrapping_mul(b),
                    Op::Div | Op::Rem if b == 0 => return Err("You cannot divide by zero."),
                    Op::Div => a.checked_div(b).ok_or("This result is too large.")?,
                    Op::Rem => a.checked_rem(b).ok_or("This result is too large.")?,
                    Op::Shl => a.wrapping_shl(b as u32),
                    Op::Shr => a.wrapping_shr(b as u32),
                    Op::BitAnd => a & b,
                    Op::BitOr => a | b,
                    Op::BitXor => a ^ b,
                    Op::Eq => (a == b) as i64,
                    Op::Ne => (a != b) as i64,
                    Op::Lt => (a < b) as i64,
                    Op::Le => (a <= b) as i64,
                    Op::Gt => (a > b) as i64,
                    Op::Ge => (a >= b) as i64,
                    Op::And | Op::Or => (b != 0) as i64,
                }
            }
            Expr::Call(name, args, _) => {
                let values = args
                    .iter()
                    .map(|e| self.expr(e, locals, depth + 1))
                    .collect::<Result<Vec<_>>>()?;
                self.call(name, &values, depth + 1)?
            }
            _ => return Err(INVALID),
        };
        Ok(Number(n))
    }

    fn block(
        &mut self,
        body: &'a [Stmt],
        locals: &mut Frame<'a>,
        depth: usize,
    ) -> Result<Option<i64>> {
        let before = locals.len();
        for s in body {
            self.tick(depth)?;
            match s {
                Stmt::Let { name, init, .. } => {
                    let value = self.expr(init, locals, depth + 1)?;
                    locals.push((name, value));
                }
                Stmt::Assign { name, value, .. } => {
                    let v = self.expr(value, locals, depth + 1)?;
                    locals
                        .iter_mut()
                        .rev()
                        .find(|(k, _)| *k == name)
                        .ok_or(INVALID)?
                        .1 = v;
                }
                Stmt::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    let yes = self.expr(cond, locals, depth + 1)?.number()? != 0;
                    if let Some(n) =
                        self.block(if yes { then_body } else { else_body }, locals, depth + 1)?
                    {
                        return Ok(Some(n));
                    }
                }
                Stmt::While { cond, body, .. } => {
                    while self.expr(cond, locals, depth + 1)?.number()? != 0 {
                        if let Some(n) = self.block(body, locals, depth + 1)? {
                            return Ok(Some(n));
                        }
                    }
                }
                Stmt::Return { value, .. } => {
                    return Ok(Some(self.expr(value, locals, depth + 1)?.number()?))
                }
                Stmt::ExprStmt { expr, .. } => {
                    self.expr(expr, locals, depth + 1)?;
                }
                _ => return Err(INVALID),
            }
        }
        locals.truncate(before);
        Ok(None)
    }
}

pub fn preview(source: &str) -> std::result::Result<String, String> {
    if source.len() > INPUT_LIMIT {
        return Err("Try a shorter script (up to 4096 bytes).".into());
    }
    let location =
        |(sp, msg): (z3r0::SysSpan, String)| format!("Line {}, column {}. {msg}", sp.line, sp.col);
    let tokens = z3r0::lex_z0_sys(source).map_err(location)?;
    match tokens[0].kind {
        SysTokKind::Ident(_) | SysTokKind::Let | SysTokKind::If | SysTokKind::While => (),
        SysTokKind::Eof => return Err("Start with print \"Hello\".".into()),
        _ => return Err("Use a short script here. Try print 2 + 3.".into()),
    }
    let program = z3r0::parse_z0_sys(source).map_err(location)?;
    z3r0::typecheck_z0_sys(&program)?;
    let mut vm = Preview {
        program: &program,
        steps: 100_000,
        output: String::new(),
        exited: false,
    };
    let result = vm.call("main", &[], 0)?;
    if !vm.exited {
        vm.call("$number", &[Number(result)], 0)?;
    }
    Ok(vm.output)
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::RefCell;
    // Keep the host API byte-oriented. The caller never supplies a memory address.
    thread_local! { static BUFFER:RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }
    #[no_mangle]
    pub extern "C" fn reset() {
        BUFFER.with(|b| b.borrow_mut().clear());
    }
    #[no_mangle]
    pub extern "C" fn push(byte: u8) {
        BUFFER.with(|b| {
            let mut b = b.borrow_mut();
            if b.len() <= super::INPUT_LIMIT {
                b.push(byte);
            }
        })
    }
    #[no_mangle]
    pub extern "C" fn run() -> i32 {
        BUFFER.with(|b| {
            let mut b = b.borrow_mut();
            let (sign, output) = match std::str::from_utf8(&b)
                .map_err(|_| "Use valid UTF-8 text.".to_string())
                .and_then(super::preview)
            {
                Ok(s) => (1, s),
                Err(e) => (-1, e),
            };
            *b = output.into_bytes();
            sign * b.len() as i32
        })
    }
    #[no_mangle]
    pub extern "C" fn read(i: usize) -> u8 {
        BUFFER.with(|b| b.borrow().get(i).copied().unwrap_or(0))
    }
}

#[cfg(test)]
#[test]
fn browser_bounds() {
    for src in [
        "fn main() -> i64 { return 0; }",
        "print load64(0)",
        "while true end",
        "function spin() return spin() end print spin()",
        "repeat 10000 times print 1 end",
        "n=0 print 10/n",
        &"x".repeat(INPUT_LIMIT + 1),
    ] {
        assert!(preview(src).is_err(), "{src}");
    }
    assert_eq!(preview("print 2 + 3").unwrap(), "5\n");
}

#[cfg(test)]
#[test]
fn decimal_preview() {
    for (code,want) in [
        (include_str!("../examples/scoops.z0"),"3.75\n"),
        ("print 0.1+0.2 print 7/2 print 7.0/2 print 2.0/3", "0.3\n3\n3.5\n0.666666667\n"),
        ("function half(amount) return amount / 2 end total=0 repeat 3 times total=total+1.25 end if total<4.0 then print half(total) end", "1.875\n"),
        ("x=1 if false x=2.5 end print x/2", "0.5\n"),
        ("print (-2.5 + 1) * .5 print 3%0.8 print .000000001 / -2", "-0.75\n0.6\n-0.000000001\n"),
    ] {
        assert_eq!(preview(code).unwrap(),want,"{code}");
    }
    for code in [
        "repeat 1.5 times end",
        "print 1.2345678901",
        "print 3.4.5",
        "x=0 print 1.25/x",
        "print 9223372036.854775807 * 2",
        "print -9223372036.854775807 - 0.000000001",
    ] {
        assert!(preview(code).is_err(), "{code}");
    }
}
