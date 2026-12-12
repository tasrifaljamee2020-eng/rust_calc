use crate::theme::{Palette, TOTAL_KEYS};
use eframe::egui::{self, Color32};

pub const MAX_DIGITS: usize = 15;
pub const MAX_HISTORY: usize = 5;
pub const MAX_UNDO: usize = 10;
pub const GRID_ROWS: usize = 5;
pub const STD_COLS: usize = 4;
pub const SCI_COLS: usize = 3;
pub const STD_COUNT: usize = 19;
pub const SCI_COUNT: usize = 15;

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryEntry {
    pub expr: String,
    pub result: String,
    pub value: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

impl Op {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "−",
            Self::Mul => "×",
            Self::Div => "÷",
            Self::Pow => "^",
        }
    }

    fn precedence(self) -> u8 {
        match self {
            Self::Add | Self::Sub => 1,
            Self::Mul | Self::Div => 2,
            Self::Pow => 3,
        }
    }

    pub fn apply(self, a: f64, b: f64) -> Result<f64, &'static str> {
        let r = match self {
            Self::Add => a + b,
            Self::Sub => a - b,
            Self::Mul => a * b,
            Self::Div if b == 0.0 => return Err("Cannot divide by zero"),
            Self::Div => a / b,
            Self::Pow if a == 0.0 && b < 0.0 => return Err("Cannot divide by zero"),
            Self::Pow => a.powf(b),
        };
        if r.is_finite() {
            Ok(r)
        } else if r.is_nan() {
            Err("Invalid input")
        } else {
            Err("Result is too large")
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AngleMode {
    Deg,
    Rad,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Func {
    Sin,
    Cos,
    Tan,
    Ln,
    Log,
    Sqrt,
    Square,
    Reciprocal,
    Factorial,
}

fn snap(v: f64) -> f64 {
    let r = v.round();
    if (v - r).abs() < 1e-12 {
        r
    } else {
        v
    }
}

impl Func {
    pub fn name(self) -> &'static str {
        match self {
            Self::Sin => "sin",
            Self::Cos => "cos",
            Self::Tan => "tan",
            Self::Ln => "ln",
            Self::Log => "log",
            Self::Sqrt => "√",
            Self::Square => "sqr",
            Self::Reciprocal => "1/",
            Self::Factorial => "fact",
        }
    }

    pub fn apply(self, x: f64, angle: AngleMode) -> Result<f64, &'static str> {
        const DOMAIN: &str = "Invalid input";
        let rad = |v: f64| {
            if angle == AngleMode::Deg {
                v.to_radians()
            } else {
                v
            }
        };
        let r = match self {
            Self::Sin => snap(rad(x).sin()),
            Self::Cos => snap(rad(x).cos()),
            Self::Tan => {
                let t = rad(x).tan();
                if t.abs() > 1e15 {
                    return Err(DOMAIN);
                }
                snap(t)
            }
            Self::Ln if x <= 0.0 => return Err(DOMAIN),
            Self::Ln => x.ln(),
            Self::Log if x <= 0.0 => return Err(DOMAIN),
            Self::Log => x.log10(),
            Self::Sqrt if x < 0.0 => return Err(DOMAIN),
            Self::Sqrt => x.sqrt(),
            Self::Square => x * x,
            Self::Reciprocal if x == 0.0 => return Err("Cannot divide by zero"),
            Self::Reciprocal => 1.0 / x,
            Self::Factorial if x < 0.0 || x.fract() != 0.0 => return Err(DOMAIN),
            Self::Factorial if x > 170.0 => return Err("Result is too large"),
            Self::Factorial => (1..=x as u64).fold(1.0_f64, |acc, n| acc * n as f64),
        };
        if r.is_finite() {
            Ok(r)
        } else {
            Err(DOMAIN)
        }
    }
}

pub fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return "Error".into();
    }
    if value == 0.0 {
        return "0".into();
    }
    if value.abs() >= 1e15 || value.abs() < 1e-9 {
        let raw = format!("{value:.9e}");
        if let Some((m, e)) = raw.split_once('e') {
            let trimmed = if m.contains('.') {
                m.trim_end_matches('0').trim_end_matches('.')
            } else {
                m
            };
            return format!("{trimmed}e{e}");
        }
        return raw;
    }
    let mut s = format!("{value:.10}");
    if s.contains('.') {
        s = s.trim_end_matches('0').trim_end_matches('.').to_owned();
    }
    if s == "-0" {
        "0".into()
    } else {
        s
    }
}

pub fn char_to_action(ch: char) -> Option<Action> {
    Some(match ch {
        '0'..='9' => Action::Digit(ch),
        '.' | ',' => Action::Decimal,
        '+' => Action::Operator(Op::Add),
        '-' | '−' => Action::Operator(Op::Sub),
        '*' | 'x' | 'X' | '×' => Action::Operator(Op::Mul),
        '/' | '÷' => Action::Operator(Op::Div),
        '^' => Action::Operator(Op::Pow),
        '(' => Action::LParen,
        ')' => Action::RParen,
        '%' => Action::Percent,
        '!' => Action::Func(Func::Factorial),
        '=' => Action::Equals,
        'c' | 'C' => Action::Clear,
        'a' | 'A' => Action::Ans,
        's' | 'S' => Action::Func(Func::Sin),
        'o' | 'O' => Action::Func(Func::Cos),
        't' | 'T' => Action::Func(Func::Tan),
        'l' | 'L' => Action::Func(Func::Ln),
        'g' | 'G' => Action::Func(Func::Log),
        'r' | 'R' => Action::Func(Func::Sqrt),
        'q' | 'Q' => Action::Func(Func::Square),
        'p' | 'P' => Action::Pi,
        'e' | 'E' => Action::E,
        'n' | 'N' => Action::Negate,
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64, String),
    Op(Op),
    LParen,
    RParen,
}

fn eval_tokens(tokens: &[Tok]) -> Result<f64, &'static str> {
    let mut vals: Vec<f64> = Vec::with_capacity(8);
    let mut ops: Vec<Option<Op>> = Vec::with_capacity(8);
    let apply_top = |vals: &mut Vec<f64>, op: Op| -> Result<(), &'static str> {
        let b = vals.pop().ok_or("Invalid input")?;
        let a = vals.pop().ok_or("Invalid input")?;
        vals.push(op.apply(a, b)?);
        Ok(())
    };
    for tok in tokens {
        match tok {
            Tok::Num(v, _) => vals.push(*v),
            Tok::LParen => ops.push(None),
            Tok::RParen => {
                while let Some(Some(op)) = ops.pop() {
                    apply_top(&mut vals, op)?;
                }
            }
            Tok::Op(next) => {
                while let Some(&Some(top)) = ops.last() {
                    let pop = if *next == Op::Pow {
                        top.precedence() > next.precedence()
                    } else {
                        top.precedence() >= next.precedence()
                    };
                    if pop {
                        ops.pop();
                        apply_top(&mut vals, top)?;
                    } else {
                        break;
                    }
                }
                ops.push(Some(*next));
            }
        }
    }
    while let Some(top) = ops.pop() {
        if let Some(op) = top {
            apply_top(&mut vals, op)?;
        }
    }
    vals.pop().ok_or("Invalid input")
}

fn format_tokens(tokens: &[Tok]) -> String {
    let mut out = String::new();
    for tok in tokens {
        match tok {
            Tok::Num(_, s) => out.push_str(s),
            Tok::Op(op) => {
                if !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                out.push_str(op.symbol());
                out.push(' ');
            }
            Tok::LParen => out.push('('),
            Tok::RParen => out.push(')'),
        }
    }
    out
}

#[derive(Clone, PartialEq)]
struct UndoState {
    display: String,
    exact: Option<f64>,
    history: String,
    acc: Option<f64>,
    op: Option<Op>,
    tokens: Vec<Tok>,
    last_repeat: Option<(Op, f64)>,
    fresh: bool,
    awaiting: bool,
    value_ready: bool,
    error: Option<&'static str>,
}

pub struct Calculator {
    pub display: String,
    pub exact: Option<f64>,
    pub history: String,
    pub entries: Vec<HistoryEntry>,
    pub last_answer: Option<f64>,
    pub acc: Option<f64>,
    pub op: Option<Op>,
    tokens: Vec<Tok>,
    pub last_repeat: Option<(Op, f64)>,
    pub fresh: bool,
    pub awaiting: bool,
    value_ready: bool,
    pub error: Option<&'static str>,
    pub angle: AngleMode,
    pub expr_mode: bool,
    undo_stack: Vec<UndoState>,
}

impl Default for Calculator {
    fn default() -> Self {
        Self {
            display: "0".into(),
            exact: None,
            history: String::new(),
            entries: Vec::with_capacity(MAX_HISTORY),
            last_answer: None,
            acc: None,
            op: None,
            tokens: Vec::new(),
            last_repeat: None,
            fresh: true,
            awaiting: false,
            value_ready: false,
            error: None,
            angle: AngleMode::Deg,
            expr_mode: true,
            undo_stack: Vec::with_capacity(MAX_UNDO),
        }
    }
}

impl Calculator {
    fn value(&self) -> f64 {
        self.exact
            .unwrap_or_else(|| self.display.parse::<f64>().unwrap_or(0.0))
    }

    fn set_number(&mut self, v: f64) {
        self.display = format_number(v);
        self.exact = Some(v);
    }

    fn snapshot(&self) -> UndoState {
        UndoState {
            display: self.display.clone(),
            exact: self.exact,
            history: self.history.clone(),
            acc: self.acc,
            op: self.op,
            tokens: self.tokens.clone(),
            last_repeat: self.last_repeat,
            fresh: self.fresh,
            awaiting: self.awaiting,
            value_ready: self.value_ready,
            error: self.error,
        }
    }

    fn push_undo(&mut self, snap: UndoState) {
        if snap != self.snapshot() {
            if self.undo_stack.len() >= MAX_UNDO {
                self.undo_stack.remove(0);
            }
            self.undo_stack.push(snap);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        let Some(s) = self.undo_stack.pop() else {
            return false;
        };
        self.display = s.display;
        self.exact = s.exact;
        self.history = s.history;
        self.acc = s.acc;
        self.op = s.op;
        self.tokens = s.tokens;
        self.last_repeat = s.last_repeat;
        self.fresh = s.fresh;
        self.awaiting = s.awaiting;
        self.value_ready = s.value_ready;
        self.error = s.error;
        true
    }

    fn record_history(&mut self, expr: String, value: f64) {
        self.last_answer = Some(value);
        self.entries.insert(
            0,
            HistoryEntry {
                expr,
                result: format_number(value),
                value,
            },
        );
        if self.entries.len() > MAX_HISTORY {
            self.entries.pop();
        }
    }

    pub fn recall_history(&mut self, idx: usize) {
        if let Some(entry) = self.entries.get(idx).cloned() {
            let snap = self.snapshot();
            self.error = None;
            if !self.has_pending() {
                self.history = entry.expr;
            }
            self.set_number(entry.value);
            self.fresh = true;
            self.awaiting = false;
            self.value_ready = true;
            self.push_undo(snap);
        }
    }

    pub fn clear_history(&mut self) {
        self.entries.clear();
    }

    fn has_pending(&self) -> bool {
        if self.expr_mode {
            !self.tokens.is_empty()
        } else {
            self.op.is_some()
        }
    }

    fn open_parens(&self) -> usize {
        self.tokens.iter().fold(0usize, |n, t| match t {
            Tok::LParen => n + 1,
            Tok::RParen => n.saturating_sub(1),
            _ => n,
        })
    }

    fn pop_last_paren_group(&mut self) {
        if self.expr_mode && matches!(self.tokens.last(), Some(Tok::RParen)) {
            let mut depth = 0usize;
            while let Some(tok) = self.tokens.pop() {
                match tok {
                    Tok::RParen => depth += 1,
                    Tok::LParen => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn fail(&mut self, msg: &'static str) {
        self.display = "Error".into();
        self.exact = None;
        self.history = msg.into();
        self.acc = None;
        self.op = None;
        self.tokens.clear();
        self.last_repeat = None;
        self.fresh = true;
        self.awaiting = false;
        self.value_ready = false;
        self.error = Some(msg);
    }

    pub fn clear(&mut self) {
        self.display = "0".into();
        self.exact = None;
        self.history.clear();
        self.acc = None;
        self.op = None;
        self.tokens.clear();
        self.last_repeat = None;
        self.fresh = true;
        self.awaiting = false;
        self.value_ready = false;
        self.error = None;
    }

    pub fn set_expr_mode(&mut self, enabled: bool) {
        if self.expr_mode != enabled {
            self.expr_mode = enabled;
            self.tokens.clear();
            self.acc = None;
            self.op = None;
            self.awaiting = false;
            self.fresh = true;
            self.value_ready = false;
        }
    }

    fn input_digit(&mut self, d: char) {
        if self.error.is_some() {
            self.clear();
        }
        self.exact = None;
        if self.fresh {
            if !self.has_pending() {
                self.history.clear();
            }
            if self.expr_mode && matches!(self.tokens.last(), Some(Tok::RParen)) {
                self.tokens.push(Tok::Op(Op::Mul));
                self.history = format_tokens(&self.tokens);
            }
            self.last_repeat = None;
            self.display = d.to_string();
            self.fresh = false;
            self.awaiting = false;
            self.value_ready = false;
        } else if self.display == "0" || self.display == "-0" {
            self.display = d.to_string();
        } else if self.display.chars().filter(char::is_ascii_digit).count() < MAX_DIGITS {
            self.display.push(d);
        }
    }

    fn input_decimal(&mut self) {
        if self.error.is_some() {
            self.clear();
        }
        self.exact = None;
        if self.fresh {
            if !self.has_pending() {
                self.history.clear();
            }
            if self.expr_mode && matches!(self.tokens.last(), Some(Tok::RParen)) {
                self.tokens.push(Tok::Op(Op::Mul));
                self.history = format_tokens(&self.tokens);
            }
            self.last_repeat = None;
            self.display = "0.".into();
            self.fresh = false;
            self.awaiting = false;
            self.value_ready = false;
        } else if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    fn input_lparen(&mut self) {
        if !self.expr_mode {
            return;
        }
        if self.error.is_some() {
            self.clear();
        }
        self.last_repeat = None;
        if !self.fresh || self.value_ready {
            let v = self.value();
            self.tokens.push(Tok::Num(v, format_number(v)));
            self.tokens.push(Tok::Op(Op::Mul));
        } else if matches!(self.tokens.last(), Some(Tok::RParen)) {
            self.tokens.push(Tok::Op(Op::Mul));
        }
        self.tokens.push(Tok::LParen);
        self.history = format_tokens(&self.tokens);
        self.display = "0".into();
        self.exact = None;
        self.fresh = true;
        self.awaiting = true;
        self.value_ready = false;
    }

    fn input_rparen(&mut self) {
        if !self.expr_mode || self.error.is_some() || self.open_parens() == 0 {
            return;
        }
        if !self.fresh || self.value_ready || !matches!(self.tokens.last(), Some(Tok::RParen)) {
            let v = self.value();
            self.tokens.push(Tok::Num(v, format_number(v)));
        }
        self.tokens.push(Tok::RParen);
        self.history = format_tokens(&self.tokens);
        if let Some(lp) = self.tokens.iter().rposition(|t| matches!(t, Tok::LParen)) {
            match eval_tokens(&self.tokens[lp..]) {
                Ok(sub) => self.set_number(sub),
                Err(msg) => {
                    self.fail(msg);
                    return;
                }
            }
        }
        self.fresh = true;
        self.awaiting = false;
        self.value_ready = false;
    }

    fn input_operator(&mut self, next: Op) {
        if self.error.is_some() {
            return;
        }
        self.last_repeat = None;
        self.value_ready = false;
        if self.expr_mode {
            if self.awaiting && matches!(self.tokens.last(), Some(Tok::Op(_))) {
                if let Some(Tok::Op(prev)) = self.tokens.last_mut() {
                    *prev = next;
                }
            } else if matches!(self.tokens.last(), Some(Tok::RParen)) && self.fresh {
                self.tokens.push(Tok::Op(next));
            } else {
                let v = self.value();
                self.tokens.push(Tok::Num(v, format_number(v)));
                self.tokens.push(Tok::Op(next));
            }
            self.history = format_tokens(&self.tokens);
            self.fresh = true;
            self.awaiting = true;
            return;
        }
        let cur = self.value();
        match (self.acc, self.op) {
            (Some(acc), Some(prev)) if !self.awaiting => match prev.apply(acc, cur) {
                Ok(r) => {
                    self.record_history(
                        format!(
                            "{} {} {} =",
                            format_number(acc),
                            prev.symbol(),
                            format_number(cur)
                        ),
                        r,
                    );
                    self.acc = Some(r);
                    self.set_number(r);
                }
                Err(m) => {
                    self.fail(m);
                    return;
                }
            },
            (Some(_), Some(_)) => {}
            _ => self.acc = Some(cur),
        }
        self.op = Some(next);
        self.fresh = true;
        self.awaiting = true;
        self.history = format!("{} {}", format_number(self.acc.unwrap_or(cur)), next.symbol());
    }

    fn equals(&mut self) {
        if self.error.is_some() {
            return;
        }
        self.value_ready = false;
        if self.expr_mode && !self.tokens.is_empty() {
            if !self.fresh || !matches!(self.tokens.last(), Some(Tok::RParen)) {
                let v = self.value();
                self.tokens.push(Tok::Num(v, format_number(v)));
            }
            for _ in 0..self.open_parens() {
                self.tokens.push(Tok::RParen);
            }
            let repeat = match self.tokens.as_slice() {
                [.., Tok::Op(op), Tok::Num(rhs, _)] => Some((*op, *rhs)),
                _ => None,
            };
            let expr = format!("{} =", format_tokens(&self.tokens));
            match eval_tokens(&self.tokens) {
                Ok(r) => {
                    self.tokens.clear();
                    self.history = expr.clone();
                    self.record_history(expr, r);
                    self.set_number(r);
                    self.last_repeat = repeat;
                    self.fresh = true;
                    self.awaiting = false;
                }
                Err(m) => self.fail(m),
            }
            return;
        }
        if let (Some(acc), Some(op)) = (self.acc, self.op) {
            let rhs = self.value();
            match op.apply(acc, rhs) {
                Ok(r) => {
                    let expr =
                        format!("{} {} {} =", format_number(acc), op.symbol(), format_number(rhs));
                    self.history = expr.clone();
                    self.record_history(expr, r);
                    self.set_number(r);
                    self.acc = None;
                    self.op = None;
                    self.last_repeat = Some((op, rhs));
                    self.fresh = true;
                    self.awaiting = false;
                }
                Err(m) => self.fail(m),
            }
        } else if let Some((op, rhs)) = self.last_repeat {
            let lhs = self.value();
            match op.apply(lhs, rhs) {
                Ok(r) => {
                    let expr =
                        format!("{} {} {} =", format_number(lhs), op.symbol(), format_number(rhs));
                    self.history = expr.clone();
                    self.record_history(expr, r);
                    self.set_number(r);
                    self.fresh = true;
                }
                Err(m) => self.fail(m),
            }
        }
    }

    pub fn backspace(&mut self) {
        if self.error.is_some() {
            self.clear();
            return;
        }
        if self.fresh {
            return;
        }
        self.exact = None;
        self.display.pop();
        if self.display.is_empty() || self.display == "-" || self.display == "-0" {
            self.display = "0".into();
        }
    }

    fn apply_function(&mut self, f: Func) {
        if self.error.is_some() {
            return;
        }
        let x = self.value();
        let call = format!("{}({})", f.name(), format_number(x));
        match f.apply(x, self.angle) {
            Ok(r) => {
                self.pop_last_paren_group();
                if !self.has_pending() {
                    let expr = format!("{call} =");
                    self.history = expr.clone();
                    self.record_history(expr, r);
                } else if self.expr_mode {
                    self.history = format!("{}{call}", format_tokens(&self.tokens));
                } else if let (Some(acc), Some(op)) = (self.acc, self.op) {
                    self.history = format!("{} {} {}", format_number(acc), op.symbol(), call);
                }
                self.set_number(r);
                self.fresh = true;
                self.awaiting = false;
                self.value_ready = true;
            }
            Err(m) => self.fail(m),
        }
    }

    fn percent(&mut self) {
        if self.error.is_some() {
            return;
        }
        let x = self.value();
        self.pop_last_paren_group();
        if self.expr_mode {
            let base = match self.tokens.as_slice() {
                [.., Tok::Num(lhs, _), Tok::Op(Op::Add | Op::Sub)] => Some(*lhs),
                _ => None,
            };
            let r = base.map_or(x / 100.0, |lhs| lhs * x / 100.0);
            if !self.has_pending() {
                let expr = format!("{}% =", format_number(x));
                self.history = expr.clone();
                self.record_history(expr, r);
            } else {
                self.history = format!("{}{}", format_tokens(&self.tokens), format_number(r));
            }
            self.set_number(r);
            self.fresh = true;
            self.awaiting = false;
            self.value_ready = true;
            return;
        }
        match (self.acc, self.op) {
            (Some(acc), Some(op @ (Op::Add | Op::Sub))) => {
                let r = acc * x / 100.0;
                self.history =
                    format!("{} {} {}", format_number(acc), op.symbol(), format_number(r));
                self.set_number(r);
            }
            (Some(acc), Some(op)) => {
                let r = x / 100.0;
                self.history =
                    format!("{} {} {}", format_number(acc), op.symbol(), format_number(r));
                self.set_number(r);
            }
            _ => {
                let r = x / 100.0;
                let expr = format!("{}% =", format_number(x));
                self.history = expr.clone();
                self.record_history(expr, r);
                self.set_number(r);
            }
        }
        self.fresh = true;
        self.awaiting = false;
        self.value_ready = true;
    }

    fn negate(&mut self) {
        if self.error.is_some() || self.value() == 0.0 {
            return;
        }
        self.pop_last_paren_group();
        if let Some(e) = self.exact {
            self.set_number(-e);
        } else if let Some(rest) = self.display.strip_prefix('-') {
            self.display = rest.into();
        } else {
            self.display.insert(0, '-');
        }
        if self.awaiting {
            self.awaiting = false;
            self.fresh = true;
        }
        if self.fresh {
            self.value_ready = true;
        }
    }

    fn input_constant(&mut self, v: f64) {
        if self.error.is_some() {
            self.clear();
        }
        if !self.has_pending() {
            self.history.clear();
        }
        if self.expr_mode && matches!(self.tokens.last(), Some(Tok::RParen)) {
            self.tokens.push(Tok::Op(Op::Mul));
            self.history = format_tokens(&self.tokens);
        }
        self.last_repeat = None;
        self.set_number(v);
        self.fresh = true;
        self.awaiting = false;
        self.value_ready = true;
    }

    pub fn paste_text(&mut self, raw: &str) {
        let cleaned: String = raw
            .trim()
            .chars()
            .filter(|&c| c != ',' && c != '_')
            .collect();
        if let Ok(v) = cleaned.parse::<f64>() {
            if v.is_finite() {
                let snap = self.snapshot();
                self.input_constant(v);
                self.push_undo(snap);
            }
        }
    }

    pub fn perform(&mut self, action: Action) {
        if action == Action::Undo {
            self.undo();
            return;
        }
        if action == Action::Ans {
            if let Some(ans) = self.last_answer {
                let snap = self.snapshot();
                self.input_constant(ans);
                self.push_undo(snap);
            }
            return;
        }
        let snap = self.snapshot();
        match action {
            Action::Digit(d) => self.input_digit(d),
            Action::Decimal => self.input_decimal(),
            Action::Operator(op) => self.input_operator(op),
            Action::LParen => self.input_lparen(),
            Action::RParen => self.input_rparen(),
            Action::Func(f) => self.apply_function(f),
            Action::Percent => self.percent(),
            Action::Negate => self.negate(),
            Action::Pi => self.input_constant(std::f64::consts::PI),
            Action::E => self.input_constant(std::f64::consts::E),
            Action::Equals => self.equals(),
            Action::Clear => self.clear(),
            Action::Backspace => self.backspace(),
            Action::Ans | Action::Undo => {}
        }
        self.push_undo(snap);
    }

    pub fn handle_keyboard(&mut self, ui: &egui::Ui) -> (Vec<Action>, bool) {
        let mut performed = Vec::new();
        let mut copy_req = false;
        ui.input(|input| {
            let mod_held =
                input.modifiers.ctrl || input.modifiers.command || input.modifiers.alt;
            for ev in &input.events {
                match ev {
                    egui::Event::Copy => copy_req = true,
                    egui::Event::Paste(t) => self.paste_text(t),
                    egui::Event::Text(t) | egui::Event::Ime(egui::Ime::Commit(t)) if !mod_held => {
                        for ch in t.chars() {
                            if let Some(a) = char_to_action(ch) {
                                self.perform(a);
                                performed.push(a);
                            }
                        }
                    }
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => {
                        if (modifiers.ctrl || modifiers.command) && *key == egui::Key::C {
                            copy_req = true;
                            continue;
                        }
                        if (modifiers.ctrl || modifiers.command) && *key == egui::Key::Z {
                            self.perform(Action::Undo);
                            continue;
                        }
                        let act = match key {
                            egui::Key::Enter => Some(Action::Equals),
                            egui::Key::Backspace => Some(Action::Backspace),
                            egui::Key::Delete | egui::Key::Escape => Some(Action::Clear),
                            _ => None,
                        };
                        if let Some(a) = act {
                            self.perform(a);
                            performed.push(a);
                        }
                    }
                    _ => {}
                }
            }
        });
        (performed, copy_req)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Digit(char),
    Decimal,
    Operator(Op),
    LParen,
    RParen,
    Func(Func),
    Percent,
    Negate,
    Pi,
    E,
    Equals,
    Clear,
    Backspace,
    Ans,
    Undo,
}

#[derive(Clone, Copy)]
pub enum KeyKind {
    Number,
    Function,
    Operator,
    Equals,
}

impl KeyKind {
    pub fn colors(self, p: &Palette) -> (Color32, Color32) {
        match self {
            Self::Number => (p.number, p.text),
            Self::Function => (p.function, p.on_function),
            Self::Operator => (p.operator, p.on_operator),
            Self::Equals => (p.accent, p.on_accent),
        }
    }
}

#[derive(Clone, Copy)]
pub struct KeySpec {
    pub label: &'static str,
    pub action: Action,
    pub kind: KeyKind,
}

#[derive(Clone, Copy)]
pub struct SlotGeom {
    pub col: usize,
    pub row: usize,
    pub col_span: usize,
    pub row_span: usize,
}

const fn k(label: &'static str, action: Action, kind: KeyKind) -> KeySpec {
    KeySpec { label, action, kind }
}
const fn g(col: usize, row: usize, col_span: usize, row_span: usize) -> SlotGeom {
    SlotGeom { col, row, col_span, row_span }
}

#[rustfmt::skip]
pub static ALL_KEYS: [KeySpec; TOTAL_KEYS] = [
    k("C", Action::Clear, KeyKind::Function), k("DEL", Action::Backspace, KeyKind::Function), k("÷", Action::Operator(Op::Div), KeyKind::Operator), k("×", Action::Operator(Op::Mul), KeyKind::Operator),
    k("7", Action::Digit('7'), KeyKind::Number), k("8", Action::Digit('8'), KeyKind::Number), k("9", Action::Digit('9'), KeyKind::Number), k("−", Action::Operator(Op::Sub), KeyKind::Operator),
    k("4", Action::Digit('4'), KeyKind::Number), k("5", Action::Digit('5'), KeyKind::Number), k("6", Action::Digit('6'), KeyKind::Number), k("+", Action::Operator(Op::Add), KeyKind::Operator),
    k("1", Action::Digit('1'), KeyKind::Number), k("2", Action::Digit('2'), KeyKind::Number), k("3", Action::Digit('3'), KeyKind::Number), k("=", Action::Equals, KeyKind::Equals),
    k("+/-", Action::Negate, KeyKind::Number), k("0", Action::Digit('0'), KeyKind::Number), k(".", Action::Decimal, KeyKind::Number),
    k("sin", Action::Func(Func::Sin), KeyKind::Function), k("cos", Action::Func(Func::Cos), KeyKind::Function), k("tan", Action::Func(Func::Tan), KeyKind::Function),
    k("ln", Action::Func(Func::Ln), KeyKind::Function), k("log", Action::Func(Func::Log), KeyKind::Function), k("π", Action::Pi, KeyKind::Function),
    k("√", Action::Func(Func::Sqrt), KeyKind::Function), k("x²", Action::Func(Func::Square), KeyKind::Function), k("x^y", Action::Operator(Op::Pow), KeyKind::Operator),
    k("1/x", Action::Func(Func::Reciprocal), KeyKind::Function), k("n!", Action::Func(Func::Factorial), KeyKind::Function), k("e", Action::E, KeyKind::Function),
    k("%", Action::Percent, KeyKind::Function), k("(", Action::LParen, KeyKind::Function), k(")", Action::RParen, KeyKind::Function),
];

#[rustfmt::skip]
pub static STD_SLOTS: [SlotGeom; STD_COUNT] = [
    g(0,0,1,1), g(1,0,1,1), g(2,0,1,1), g(3,0,1,1),
    g(0,1,1,1), g(1,1,1,1), g(2,1,1,1), g(3,1,1,1),
    g(0,2,1,1), g(1,2,1,1), g(2,2,1,1), g(3,2,1,1),
    g(0,3,1,1), g(1,3,1,1), g(2,3,1,1), g(3,3,1,2),
    g(0,4,1,1), g(1,4,1,1), g(2,4,1,1),
];

#[rustfmt::skip]
pub static SCI_SLOTS: [SlotGeom; SCI_COUNT] = [
    g(0,0,1,1), g(1,0,1,1), g(2,0,1,1),
    g(0,1,1,1), g(1,1,1,1), g(2,1,1,1),
    g(0,2,1,1), g(1,2,1,1), g(2,2,1,1),
    g(0,3,1,1), g(1,3,1,1), g(2,3,1,1),
    g(0,4,1,1), g(1,4,1,1), g(2,4,1,1),
];

#[cfg(test)]
mod tests {
    use super::*;
    fn press(c: &mut Calculator, keys: &str) {
        for ch in keys.chars() {
            if let Some(a) = char_to_action(ch) {
                c.perform(a);
            }
        }
    }

    #[test]
    fn bedmas_parens_and_negate() {
        let mut c = Calculator::default();
        press(&mut c, "2+3*4=");
        assert_eq!(c.display, "14");
        press(&mut c, "(2+3)*4=");
        assert_eq!(c.display, "20");
        press(&mut c, "(2+3)");
        c.perform(Action::Negate);
        press(&mut c, "=");
        assert_eq!(c.display, "-5");
        press(&mut c, "(5/0)");
        assert_eq!(c.display, "Error");
    }

    #[test]
    fn constants_do_not_concatenate_with_next_digit() {
        let mut c = Calculator::default();
        c.perform(Action::Pi);
        press(&mut c, "2");
        assert_eq!(c.display, "2");
        press(&mut c, "30");
        c.perform(Action::Func(Func::Sin));
        press(&mut c, "7");
        assert_eq!(c.display, "7");
    }
}
