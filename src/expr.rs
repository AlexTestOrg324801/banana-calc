// v17: The Real Calculator engine — tokenizer, recursive-descent parser, and
// evaluator for full expressions: parentheses, operator precedence, unary
// minus, right-associative powers, postfix factorial/percent, scientific
// functions, constants, and the `ans`/`M` variables.
//
// Pure module: no I/O, no RNG, no UI. Used by scientific mode and Serious
// Mode. Errors come back as friendly strings for the display.

use std::f64::consts::{E, PI};

/// Functions the expression language understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fun {
    Sin,
    Cos,
    Tan,
    Ln,
    Log,
    Sqrt,
    Abs,
}

impl Fun {
    pub fn name(self) -> &'static str {
        match self {
            Fun::Sin => "sin",
            Fun::Cos => "cos",
            Fun::Tan => "tan",
            Fun::Ln => "ln",
            Fun::Log => "log",
            Fun::Sqrt => "sqrt",
            Fun::Abs => "abs",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tok {
    Num(f64),
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    LParen,
    RParen,
    Fact,
    Pct,
    Fun(Fun),
    Pi,
    Euler,
    Ans,
    Mem,
}

/// Split source text into tokens. Accepts ASCII and the pretty unicode the
/// keypad inserts: × ÷ − π √.
fn tokenize(src: &str) -> Result<Vec<Tok>, String> {
    let mut toks: Vec<Tok> = Vec::new();
    let mut chars = src.chars().peekable();
    while let Some(&c) = chars.peek() {
        match c {
            c if c.is_whitespace() => {
                chars.next();
            }
            '0'..='9' | '.' => {
                let mut s = String::new();
                let mut dots = 0;
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() {
                        s.push(c);
                        chars.next();
                    } else if c == '.' {
                        dots += 1;
                        if dots > 1 {
                            return Err("two decimal points!".into());
                        }
                        s.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                if s == "." {
                    return Err("a lone decimal point".into());
                }
                match s.parse::<f64>() {
                    Ok(v) => toks.push(Tok::Num(v)),
                    Err(_) => return Err(format!("weird number: {s}")),
                }
            }
            '+' => {
                chars.next();
                toks.push(Tok::Add);
            }
            '-' | '\u{2212}' => {
                chars.next();
                toks.push(Tok::Sub);
            }
            '*' | '\u{00d7}' => {
                chars.next();
                toks.push(Tok::Mul);
            }
            '/' | '\u{00f7}' => {
                chars.next();
                toks.push(Tok::Div);
            }
            '^' => {
                chars.next();
                toks.push(Tok::Pow);
            }
            '(' => {
                chars.next();
                toks.push(Tok::LParen);
            }
            ')' => {
                chars.next();
                toks.push(Tok::RParen);
            }
            '!' => {
                chars.next();
                toks.push(Tok::Fact);
            }
            '%' => {
                chars.next();
                toks.push(Tok::Pct);
            }
            '\u{03c0}' => {
                // π
                chars.next();
                toks.push(Tok::Pi);
            }
            '\u{221a}' => {
                // √ — shorthand for sqrt(
                chars.next();
                toks.push(Tok::Fun(Fun::Sqrt));
            }
            c if c.is_ascii_alphabetic() => {
                let mut w = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_alphanumeric() || c == '_' {
                        w.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                match w.to_ascii_lowercase().as_str() {
                    "sin" => toks.push(Tok::Fun(Fun::Sin)),
                    "cos" => toks.push(Tok::Fun(Fun::Cos)),
                    "tan" => toks.push(Tok::Fun(Fun::Tan)),
                    "ln" => toks.push(Tok::Fun(Fun::Ln)),
                    "log" => toks.push(Tok::Fun(Fun::Log)),
                    "sqrt" => toks.push(Tok::Fun(Fun::Sqrt)),
                    "abs" => toks.push(Tok::Fun(Fun::Abs)),
                    "pi" => toks.push(Tok::Pi),
                    "e" => toks.push(Tok::Euler),
                    "ans" => toks.push(Tok::Ans),
                    "m" => toks.push(Tok::Mem),
                    _ => return Err(format!("weird word: {w}")),
                }
            }
            _ => return Err(format!("weird symbol: {c}")),
        }
    }
    Ok(toks)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    ans: f64,
    mem: f64,
    deg: bool,
}

impl Parser {
    fn peek(&self) -> Option<Tok> {
        self.toks.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.peek();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn eat(&mut self, t: Tok) -> bool {
        if self.peek() == Some(t) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    /// expr := term (('+'|'-') term)*
    fn expr(&mut self) -> Result<f64, String> {
        let mut v = self.term()?;
        loop {
            match self.peek() {
                Some(Tok::Add) => {
                    self.next();
                    v += self.term()?;
                }
                Some(Tok::Sub) => {
                    self.next();
                    v -= self.term()?;
                }
                _ => return Ok(v),
            }
        }
    }

    /// term := unary (('*'|'/') unary | implicit-multiplication)*
    ///
    /// Implicit multiplication: a number/constant/function/paren directly
    /// after a value means times — 2π, 2(3+4), (1+2)(3+4), 2sin(0).
    fn term(&mut self) -> Result<f64, String> {
        let mut v = self.unary()?;
        loop {
            match self.peek() {
                Some(Tok::Mul) => {
                    self.next();
                    v *= self.unary()?;
                }
                Some(Tok::Div) => {
                    self.next();
                    let d = self.unary()?;
                    if d == 0.0 {
                        return Err("Div by zero!".into());
                    }
                    v /= d;
                }
                Some(Tok::Num(_))
                | Some(Tok::LParen)
                | Some(Tok::Fun(_))
                | Some(Tok::Pi)
                | Some(Tok::Euler)
                | Some(Tok::Ans)
                | Some(Tok::Mem) => {
                    v *= self.unary()?;
                }
                _ => return Ok(v),
            }
        }
    }

    /// unary := ('-'|'+') unary | postfix_pow
    fn unary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Some(Tok::Sub) => {
                self.next();
                Ok(-self.unary()?)
            }
            Some(Tok::Add) => {
                self.next();
                self.unary()
            }
            _ => self.postfix_pow(),
        }
    }

    /// postfix_pow := postfix ('^' unary)?   (right-associative)
    fn postfix_pow(&mut self) -> Result<f64, String> {
        let base = self.postfix()?;
        if self.peek() == Some(Tok::Pow) {
            self.next();
            let exp = self.unary()?;
            let r = base.powf(exp);
            if !r.is_finite() {
                return Err("that overflowed the banana!".into());
            }
            Ok(r)
        } else {
            Ok(base)
        }
    }

    /// postfix := atom ('!'|'%')*
    fn postfix(&mut self) -> Result<f64, String> {
        let mut v = self.atom()?;
        loop {
            match self.peek() {
                Some(Tok::Fact) => {
                    self.next();
                    v = factorial(v)?;
                }
                Some(Tok::Pct) => {
                    self.next();
                    v /= 100.0;
                }
                _ => return Ok(v),
            }
        }
    }

    /// atom := number | π | e | ans | M | func '(' expr ')' | '(' expr ')'
    fn atom(&mut self) -> Result<f64, String> {
        match self.next() {
            Some(Tok::Num(v)) => Ok(v),
            Some(Tok::Pi) => Ok(PI),
            Some(Tok::Euler) => Ok(E),
            Some(Tok::Ans) => Ok(self.ans),
            Some(Tok::Mem) => Ok(self.mem),
            Some(Tok::Fun(f)) => {
                if !self.eat(Tok::LParen) {
                    return Err(format!("{} needs parentheses: {}(x)", f.name(), f.name()));
                }
                let x = self.expr()?;
                if !self.eat(Tok::RParen) {
                    return Err("unbalanced parentheses!".into());
                }
                apply_fun(f, x, self.deg)
            }
            Some(Tok::LParen) => {
                let v = self.expr()?;
                if !self.eat(Tok::RParen) {
                    return Err("unbalanced parentheses!".into());
                }
                Ok(v)
            }
            Some(_) => Err("unexpected token".into()),
            None => Err("expression ends too early".into()),
        }
    }
}

/// Evaluate a full expression. `ans` and `mem` feed the `ans`/`M` variables;
/// `deg` switches sin/cos/tan between radians and degrees.
pub fn eval(src: &str, ans: f64, mem: f64, deg: bool) -> Result<f64, String> {
    if src.trim().is_empty() {
        return Err("nothing to calculate".into());
    }
    let toks = tokenize(src)?;
    let mut p = Parser {
        toks,
        pos: 0,
        ans,
        mem,
        deg,
    };
    let v = p.expr()?;
    if p.pos != p.toks.len() {
        return Err("something left over after the end".into());
    }
    if !v.is_finite() {
        return Err("that number overflowed the banana!".into());
    }
    Ok(v)
}

/// n! for whole numbers 0..=170 (170! is the largest finite f64 factorial).
pub fn factorial(n: f64) -> Result<f64, String> {
    let ri = n.round();
    if (n - ri).abs() > 1e-9 {
        return Err("n! needs a whole number".into());
    }
    if !(0.0..=170.0).contains(&ri) {
        return Err("n! needs a whole number from 0 to 170".into());
    }
    let mut acc = 1.0;
    let mut i = 2.0;
    while i <= ri {
        acc *= i;
        i += 1.0;
    }
    Ok(acc)
}

fn apply_fun(f: Fun, x: f64, deg: bool) -> Result<f64, String> {
    let r = match f {
        Fun::Sin => {
            let a = if deg { x.to_radians() } else { x };
            snap_trig(a.sin())
        }
        Fun::Cos => {
            let a = if deg { x.to_radians() } else { x };
            snap_trig(a.cos())
        }
        Fun::Tan => {
            let a = if deg { x.to_radians() } else { x };
            a.tan()
        }
        Fun::Ln => {
            if x <= 0.0 {
                return Err("ln needs a positive number!".into());
            }
            x.ln()
        }
        Fun::Log => {
            if x <= 0.0 {
                return Err("log needs a positive number!".into());
            }
            x.log10()
        }
        Fun::Sqrt => {
            if x < 0.0 {
                return Err("square root of a negative!".into());
            }
            x.sqrt()
        }
        Fun::Abs => x.abs(),
    };
    if !r.is_finite() {
        return Err("that number overflowed the banana!".into());
    }
    Ok(r)
}

/// Trig results within epsilon of zero are snapped to exact zero, so
/// sin(π) reads 0 instead of 1.2e-16.
fn snap_trig(r: f64) -> f64 {
    if r.abs() < 1e-12 {
        0.0
    } else {
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(src: &str) -> f64 {
        eval(src, 0.0, 0.0, false).unwrap_or_else(|e| panic!("{src} failed: {e}"))
    }

    fn err(src: &str) -> String {
        eval(src, 0.0, 0.0, false).expect_err(&format!("{src} should fail"))
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn precedence_and_parens() {
        assert_eq!(ok("2+3*4"), 14.0);
        assert_eq!(ok("(2+3)*4"), 20.0);
        assert_eq!(ok("2+3*4-6/3"), 12.0);
        assert_eq!(ok("100-20-3"), 77.0); // left-assoc
        assert_eq!(ok("100/10/2"), 5.0); // left-assoc
    }

    #[test]
    fn unary_minus() {
        assert_eq!(ok("-3+5"), 2.0);
        assert_eq!(ok("2*-3"), -6.0);
        assert_eq!(ok("2*- -3"), 6.0);
        assert_eq!(ok("-(2+3)"), -5.0);
        assert_eq!(ok("+2"), 2.0);
        assert_eq!(ok("-3!"), -6.0); // -(3!), standard convention
    }

    #[test]
    fn power_is_right_assoc_and_takes_unary() {
        assert_eq!(ok("2^3^2"), 512.0);
        assert_eq!(ok("2^2^3"), 256.0);
        assert_eq!(ok("2^-1"), 0.5);
        assert_eq!(ok("2^3!"), 64.0); // 2^(3!)
        assert_eq!(ok("(2+3)!"), 120.0);
    }

    #[test]
    fn factorial_basics_and_limits() {
        assert_eq!(ok("0!"), 1.0);
        assert_eq!(ok("1!"), 1.0);
        assert_eq!(ok("5!"), 120.0);
        assert_eq!(ok("3!+2"), 8.0);
        assert!(ok("170!").is_finite());
        assert!(err("171!").contains("0 to 170"));
        assert!(err("(-3)!").contains("whole"));
        assert!(err("(2.5)!").contains("whole"));
    }

    #[test]
    fn percent_is_divide_by_100() {
        assert_eq!(ok("50%"), 0.5);
        assert_eq!(ok("200*10%"), 20.0);
        assert_eq!(ok("10+5%"), 10.05);
    }

    #[test]
    fn implicit_multiplication() {
        assert!(near(ok("2pi"), 2.0 * PI));
        assert_eq!(ok("2(3+4)"), 14.0);
        assert_eq!(ok("(1+2)(3+4)"), 21.0);
        assert!(near(ok("2sin(0)+1"), 1.0));
        assert_eq!(ok("e"), E);
    }

    #[test]
    fn trig_radians_with_snap() {
        assert_eq!(ok("sin(0)"), 0.0);
        assert_eq!(ok("sin(pi/2)"), 1.0);
        assert!(near(ok("cos(pi)"), -1.0));
        assert_eq!(ok("sin(pi)"), 0.0); // snapped, not 1.2e-16
        assert_eq!(ok("tan(0)"), 0.0);
    }

    #[test]
    fn trig_degrees() {
        assert_eq!(eval("sin(90)", 0.0, 0.0, true).unwrap(), 1.0);
        assert!(near(eval("sin(30)", 0.0, 0.0, true).unwrap(), 0.5));
        assert!(near(eval("cos(60)", 0.0, 0.0, true).unwrap(), 0.5));
        // Same source in radians is different (30 rad, not 30°).
        assert!(near(ok("sin(30)"), 30f64.sin()));
        assert!((eval("sin(30)", 0.0, 0.0, true).unwrap() - ok("sin(30)")).abs() > 0.5);
    }

    #[test]
    fn logs_sqrt_abs() {
        assert!(near(ok("ln(e)"), 1.0));
        assert!(near(ok("log(100)"), 2.0));
        assert!(near(ok("log(1000)"), 3.0));
        assert!(near(ok("sqrt(2)^2"), 2.0));
        assert_eq!(ok("sqrt(16)"), 4.0);
        assert_eq!(ok("abs(-7)"), 7.0);
    }

    #[test]
    fn domain_errors() {
        assert!(err("1/0").contains("Div by zero"));
        assert!(err("5\u{00f7}0").contains("Div by zero"));
        assert!(err("0/0").contains("Div by zero"));
        assert!(err("sqrt(-4)").contains("negative"));
        assert!(err("\u{221a}(-1)").contains("negative"));
        assert!(err("ln(0)").contains("positive"));
        assert!(err("log(-1)").contains("positive"));
    }

    #[test]
    fn syntax_errors() {
        assert!(err("").contains("nothing"));
        assert!(err("   ").contains("nothing"));
        assert!(err("2+").contains("early"));
        assert!(err("(2+3").contains("unbalanced"));
        assert!(err("2+)3").contains("unexpected"));
        assert!(err("2 3)").contains("left over"));
        assert!(err("sin").contains("parentheses"));
        assert!(err("sqrt").contains("parentheses"));
        assert!(err("2..3").contains("decimal"));
        assert!(err("hello").contains("weird word"));
        assert!(err("2 @ 3").contains("weird symbol"));
    }

    #[test]
    fn ans_and_memory_variables() {
        assert_eq!(eval("ans+1", 41.0, 0.0, false).unwrap(), 42.0);
        assert_eq!(eval("ANS*2", 21.0, 0.0, false).unwrap(), 42.0);
        assert_eq!(eval("M+1", 0.0, 41.0, false).unwrap(), 42.0);
        assert_eq!(eval("M*2", 0.0, 21.0, false).unwrap(), 42.0);
        assert_eq!(eval("ans+M", 5.0, 6.0, false).unwrap(), 11.0);
    }

    #[test]
    fn unicode_operators_from_keypad() {
        assert_eq!(ok("2\u{00d7}3"), 6.0); // ×
        assert_eq!(ok("8\u{00f7}2"), 4.0); // ÷
        assert_eq!(ok("10\u{2212}4"), 6.0); // −
        assert!(near(ok("2\u{03c0}"), 2.0 * PI)); // π
        assert_eq!(ok("\u{221a}(16)"), 4.0); // √
    }

    #[test]
    fn factorial_helper_direct() {
        assert_eq!(factorial(0.0).unwrap(), 1.0);
        assert_eq!(factorial(6.0).unwrap(), 720.0);
        assert!(factorial(170.5).is_err());
        assert!(factorial(-1.0).is_err());
    }

    #[test]
    fn realistic_mixed_expression() {
        // (2 + 3) * 4^2 - sqrt(16) / 2! + 10%  =  5*16 - 4/2 + 0.1
        let v = ok("(2+3)*4^2-sqrt(16)/2!+10%");
        assert!(near(v, 80.0 - 2.0 + 0.1));
    }
}
