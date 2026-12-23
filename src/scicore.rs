// v17: scientific-mode input handling. Scientific mode turns the keypad into
// a real expression calculator: keys build a buffer that the `expr` engine
// evaluates, with memory keys (M+/M−/MR/MC), an ANS variable, and a DEG/RAD
// trig toggle. Kept separate from app.rs to stay under the line budget.

use crate::app::{fmt, BananaCalc, Key};
use crate::expr;

/// Longest expression the buffer will accept (keeps the display readable and
/// guards against unbounded growth).
pub const MAX_EXPR: usize = 64;

/// Multi-character tokens a single backspace should remove whole.
const MULTI_TOKENS: [&str; 9] = [
    "sqrt(", "sin(", "cos(", "tan(", "ln(", "log(", "ans", "^2", "^",
];

/// Route one keypad press in scientific mode.
pub fn sci_press(c: &mut BananaCalc, key: Key) {
    match key {
        Key::Digit(d) => sci_digit(c, d),
        Key::Dot => sci_dot(c),
        Key::Add => sci_op(c, "+"),
        Key::Sub => sci_op(c, "\u{2212}"),
        Key::Mul => sci_op(c, "\u{00d7}"),
        Key::Div => sci_op(c, "\u{00f7}"),
        Key::Pow => sci_op_raw(c, "^"),
        Key::LParen => sci_op_raw(c, "("),
        Key::RParen => sci_op_raw(c, ")"),
        Key::Pi => sci_fn(c, "\u{03c0}"),
        Key::Euler => sci_fn(c, "e"),
        Key::Sin => sci_fn(c, "sin("),
        Key::Cos => sci_fn(c, "cos("),
        Key::Tan => sci_fn(c, "tan("),
        Key::Ln => sci_fn(c, "ln("),
        Key::Log => sci_fn(c, "log("),
        Key::Sqrt => sci_fn(c, "sqrt("),
        Key::Sq => sci_op_raw(c, "^2"),
        Key::Fact => sci_op_raw(c, "!"),
        Key::Pct => sci_op_raw(c, "%"),
        Key::Ans => sci_fn(c, "ans"),
        Key::Neg => sci_negate(c),
        Key::Back => sci_back(c),
        Key::Clear => sci_clear(c),
        Key::Eq => sci_equals(c),
        Key::MemAdd => mem_op(c, true),
        Key::MemSub => mem_op(c, false),
        Key::MemRecall => mem_recall(c),
        Key::MemClear => {
            c.memory = 0.0;
        }
        Key::Deg => c.deg_mode = !c.deg_mode,
        _ => {}
    }
}

/// Start a fresh number if we're sitting on a result; otherwise append.
fn start_if_fresh(c: &mut BananaCalc) {
    if c.fresh {
        c.expr_buf.clear();
        c.fresh = false;
    }
}

fn push(c: &mut BananaCalc, s: &str) {
    if c.expr_buf.chars().count() >= MAX_EXPR {
        return;
    }
    c.expr_buf.push_str(s);
    c.display = c.expr_buf.clone();
}

fn sci_digit(c: &mut BananaCalc, d: char) {
    start_if_fresh(c);
    push(c, &d.to_string());
}

fn sci_dot(c: &mut BananaCalc) {
    start_if_fresh(c);
    // Only allow one dot in the trailing number.
    let trailing: String = c
        .expr_buf
        .chars()
        .rev()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if trailing.contains('.') {
        return;
    }
    if trailing.is_empty() {
        // ".5" is fine, but keep it tidy: prefix a zero after an operator.
        let ends_op = c
            .expr_buf
            .chars()
            .last()
            .map(|ch| "+\u{2212}\u{00d7}\u{00f7}^( ".contains(ch))
            .unwrap_or(true);
        if ends_op {
            push(c, "0.");
            return;
        }
    }
    push(c, ".");
}

/// Append a binary operator; if fresh, continue from the last answer.
fn sci_op(c: &mut BananaCalc, sym: &str) {
    if c.fresh {
        c.expr_buf = fmt(c.ans);
        c.fresh = false;
    }
    push(c, sym);
}

/// Append a raw fragment (power, paren, factorial, percent) without the
/// continue-from-answer behavior.
fn sci_op_raw(c: &mut BananaCalc, s: &str) {
    start_if_fresh(c);
    push(c, s);
}

/// Append a function/constant fragment; a fresh buffer starts clean.
fn sci_fn(c: &mut BananaCalc, s: &str) {
    start_if_fresh(c);
    push(c, s);
}

/// Toggle the sign of the trailing number (classic ± behavior).
fn sci_negate(c: &mut BananaCalc) {
    let chars: Vec<char> = c.expr_buf.chars().collect();
    // Find the start of the trailing number.
    let mut i = chars.len();
    while i > 0 && (chars[i - 1].is_ascii_digit() || chars[i -1] == '.') {
        i -= 1;
    }
    if i == 0 {
        // No trailing number: a leading unary minus.
        start_if_fresh(c);
        push(c, "\u{2212}");
        return;
    }
    // If a minus sits directly before the number, remove it; else insert one.
    if i >= 2 && chars[i - 2] == '\u{2212}' && (chars[i - 2] != chars[i - 1]) {
        // Check the minus is unary (preceded by start or an operator/paren).
        let prev = chars[i - 2];
        if i == 2 || "+\u{2212}\u{00d7}\u{00f7}^( ".contains(prev) {
            let mut out: Vec<char> = chars.clone();
            out.remove(i - 2);
            c.expr_buf = out.into_iter().collect();
            c.display = c.expr_buf.clone();
            return;
        }
    }
    let mut out: Vec<char> = chars.clone();
    out.insert(i, '\u{2212}');
    c.expr_buf = out.into_iter().collect();
    c.display = c.expr_buf.clone();
}

/// Remove the last token (whole function names, else one char).
fn sci_back(c: &mut BananaCalc) {
    if c.fresh {
        return;
    }
    for tok in MULTI_TOKENS {
        if c.expr_buf.ends_with(tok) {
            c.expr_buf.truncate(c.expr_buf.len() - tok.len());
            c.display = if c.expr_buf.is_empty() {
                "0".into()
            } else {
                c.expr_buf.clone()
            };
            return;
        }
    }
    c.expr_buf.pop();
    c.display = if c.expr_buf.is_empty() {
        "0".into()
    } else {
        c.expr_buf.clone()
    };
}

/// C: clear the expression (not the banana streak — this is a calculator).
fn sci_clear(c: &mut BananaCalc) {
    c.expr_buf.clear();
    c.display = "0".into();
    c.fresh = true;
    c.error = false;
    c.stored = None;
    c.op = None;
}

/// The value the memory keys should act on: the evaluated expression if there
/// is one, otherwise the current answer.
fn sci_value(c: &BananaCalc) -> Option<f64> {
    let src = if c.expr_buf.trim().is_empty() {
        // No expression typed: use the answer on display.
        return c.display.parse::<f64>().ok().or(Some(c.ans));
    } else {
        c.expr_buf.as_str()
    };
    expr::eval(src, c.ans, c.memory, c.deg_mode).ok()
}

fn mem_op(c: &mut BananaCalc, add: bool) {
    if let Some(v) = sci_value(c) {
        if add {
            c.memory += v;
        } else {
            c.memory -= v;
        }
    }
}

fn mem_recall(c: &mut BananaCalc) {
    start_if_fresh(c);
    push(c, &fmt(c.memory));
}

/// Evaluate the buffer and show the result, updating ANS and the stats.
fn sci_equals(c: &mut BananaCalc) {
    if c.expr_buf.trim().is_empty() {
        return;
    }
    let src = c.expr_buf.clone();
    match expr::eval(&src, c.ans, c.memory, c.deg_mode) {
        Ok(r) => {
            c.display = fmt(r);
            c.ans = r;
            c.expr_buf.clear();
            c.fresh = true;
            c.error = false;
            let now = std::time::Instant::now();
            // Keep the calculator alive: stats, coins, streak, history.
            c.streak += 1;
            c.voice_level = (c.voice_level + 1).min(12);
            c.stats.calcs += 1;
            // v20: daily challenge progress.
            c.challenge.today.calcs += 1;
            c.stats.max_streak = c.stats.max_streak.max(c.streak);
            c.stats.max_result = c.stats.max_result.max(r.abs());
            c.wallet.earn(crate::economy::calc_reward(r, c.streak));
            c.pile.spawn(r);
            c.stats.pile_max = c.stats.pile_max.max(c.pile.len());
            c.pet.on_calc(now);
            c.shake_start = Some(now);
            c.shake_strong = false;
            c.last_expr = src.clone();
            let kind = if c.streak % 10 == 0 { 2 } else { 0 };
            c.history
                .record(&src, &c.display, crate::pet::now_ms() / 1000, kind);
            if c.voice_mode && !c.sound.muted {
                crate::audio::speak_result(r, c.voice_level);
            }
            c.check_achievements();
            c.maybe_save();
        }
        Err(msg) => {
            c.display = msg;
            c.error = true;
            c.fresh = true;
            c.sound.play_div_zero();
            c.shake_start = Some(std::time::Instant::now());
            c.shake_strong = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc() -> BananaCalc {
        let mut c = BananaCalc::default();
        c.sound.muted = true;
        c.sci = true;
        c
    }

    fn type_str(c: &mut BananaCalc, s: &str) {
        for ch in s.chars() {
            let key = match ch {
                '0'..='9' => Key::Digit(ch),
                '.' => Key::Dot,
                '+' => Key::Add,
                '\u{2212}' => Key::Sub,
                '\u{00d7}' => Key::Mul,
                '\u{00f7}' => Key::Div,
                '(' => Key::LParen,
                ')' => Key::RParen,
                '^' => Key::Pow,
                '!' => Key::Fact,
                '%' => Key::Pct,
                '\u{03c0}' => Key::Pi,
                _ => Key::Digit(ch),
            };
            sci_press(c, key);
        }
    }

    #[test]
    fn digits_build_expression_and_evaluate() {
        let mut c = calc();
        type_str(&mut c, "2+3\u{00d7}4");
        assert_eq!(c.expr_buf, "2+3\u{00d7}4");
        sci_press(&mut c, Key::Eq);
        assert_eq!(c.display, "14");
        assert_eq!(c.ans, 14.0);
        assert!(c.fresh);
    }

    #[test]
    fn parens_and_precedence_in_buffer() {
        let mut c = calc();
        type_str(&mut c, "(2+3)");
        sci_press(&mut c, Key::Mul);
        type_str(&mut c, "4");
        sci_press(&mut c, Key::Eq);
        assert_eq!(c.display, "20");
    }

    #[test]
    fn operator_after_equals_continues_from_ans() {
        let mut c = calc();
        type_str(&mut c, "6\u{00d7}7");
        sci_press(&mut c, Key::Eq);
        assert_eq!(c.display, "42");
        // Press + then 8: should compute 42 + 8 = 50.
        sci_press(&mut c, Key::Add);
        assert_eq!(c.expr_buf, "42+");
        sci_press(&mut c, Key::Digit('8'));
        sci_press(&mut c, Key::Eq);
        assert_eq!(c.display, "50");
        assert_eq!(c.ans, 50.0);
    }

    #[test]
    fn memory_add_recall_clear() {
        let mut c = calc();
        type_str(&mut c, "10");
        sci_press(&mut c, Key::MemAdd);
        assert_eq!(c.memory, 10.0);
        sci_press(&mut c, Key::Clear);
        type_str(&mut c, "5");
        sci_press(&mut c, Key::MemAdd);
        assert_eq!(c.memory, 15.0);
        sci_press(&mut c, Key::MemSub); // subtract 5
        assert_eq!(c.memory, 10.0);
        // Recall inserts the memory value.
        sci_press(&mut c, Key::Clear);
        sci_press(&mut c, Key::MemRecall);
        assert_eq!(c.expr_buf, "10");
        sci_press(&mut c, Key::MemClear);
        assert_eq!(c.memory, 0.0);
    }

    #[test]
    fn ans_variable_usable_in_expression() {
        let mut c = calc();
        type_str(&mut c, "9");
        sci_press(&mut c, Key::Eq); // ans = 9
        sci_press(&mut c, Key::Ans);
        assert_eq!(c.expr_buf, "ans");
        sci_press(&mut c, Key::Add);
        sci_press(&mut c, Key::Digit('1'));
        sci_press(&mut c, Key::Eq);
        assert_eq!(c.display, "10");
    }

    #[test]
    fn sci_functions_append_tokens() {
        let mut c = calc();
        sci_press(&mut c, Key::Sin);
        assert_eq!(c.expr_buf, "sin(");
        sci_press(&mut c, Key::Sqrt);
        assert_eq!(c.expr_buf, "sin(sqrt(");
        sci_press(&mut c, Key::Pi);
        assert_eq!(c.expr_buf, "sin(sqrt(\u{03c0}");
    }

    #[test]
    fn factorial_and_power_keys() {
        let mut c = calc();
        sci_press(&mut c, Key::Digit('5'));
        sci_press(&mut c, Key::Fact);
        sci_press(&mut c, Key::Eq);
        assert_eq!(c.display, "120");
        sci_press(&mut c, Key::Clear);
        sci_press(&mut c, Key::Digit('2'));
        sci_press(&mut c, Key::Sq);
        sci_press(&mut c, Key::Eq);
        assert_eq!(c.display, "4");
    }

    #[test]
    fn backspace_removes_whole_tokens() {
        let mut c = calc();
        sci_press(&mut c, Key::Sin);
        sci_press(&mut c, Key::Digit('3'));
        sci_press(&mut c, Key::Back); // remove "3"
        assert_eq!(c.expr_buf, "sin(");
        sci_press(&mut c, Key::Back); // remove "sin("
        assert_eq!(c.expr_buf, "");
    }

    #[test]
    fn clear_does_not_reset_streak() {
        let mut c = calc();
        c.streak = 5;
        type_str(&mut c, "1+1");
        sci_press(&mut c, Key::Clear);
        assert_eq!(c.expr_buf, "");
        assert_eq!(c.display, "0");
        assert_eq!(c.streak, 5); // sci C is a calculator clear, not a reset
    }

    #[test]
    fn deg_toggle_flips() {
        let mut c = calc();
        assert!(!c.deg_mode);
        sci_press(&mut c, Key::Deg);
        assert!(c.deg_mode);
        sci_press(&mut c, Key::Deg);
        assert!(!c.deg_mode);
    }

    #[test]
    fn error_shown_on_bad_expression() {
        let mut c = calc();
        type_str(&mut c, "1\u{00f7}0");
        sci_press(&mut c, Key::Eq);
        assert!(c.error);
        assert_eq!(c.display, "Div by zero!");
    }

    #[test]
    fn equals_updates_stats_and_history() {
        let mut c = calc();
        let before = c.stats.calcs;
        type_str(&mut c, "2+2");
        sci_press(&mut c, Key::Eq);
        assert_eq!(c.stats.calcs, before + 1);
        assert_eq!(c.last_expr, "2+2");
        assert!(!c.history.entries.is_empty());
    }
}
