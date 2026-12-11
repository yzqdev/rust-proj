//! 递归下降表达式求值器：支持 + - * / % ^、比较、引号字符串、函数。
use std::collections::HashMap;

#[derive(Debug, Clone)]
enum Tok {
    Num(f64),
    Str(String),
    Ident(String),
    Op(String),
    Lp,
    Rp,
    Comma,
}

fn tokenize(s: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || c == ',' && false {
            i += 1;
            continue;
        }
        if c == ',' {
            out.push(Tok::Comma);
            i += 1;
            continue;
        }
        if c == '(' { out.push(Tok::Lp); i += 1; continue; }
        if c == ')' { out.push(Tok::Rp); i += 1; continue; }
        if c == '"' || c == '\'' {
            let quote = c;
            i += 1;
            let mut buf = String::new();
            while i < chars.len() && chars[i] != quote {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 1;
                    buf.push(match chars[i] {
                        'n' => '\n', 't' => '\t', 'r' => '\r', other => other,
                    });
                } else {
                    buf.push(chars[i]);
                }
                i += 1;
            }
            if i >= chars.len() { return Err("字符串未闭合".into()); }
            i += 1;
            out.push(Tok::Str(buf));
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let mut buf = String::new();
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                if chars[i] == '.' && buf.contains('.') { break; }
                buf.push(chars[i]);
                i += 1;
            }
            let cleaned = buf.replace(',', "");
            let v: f64 = cleaned.parse().map_err(|_| format!("无效数字: {buf}"))?;
            out.push(Tok::Num(v));
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let mut buf = String::new();
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                buf.push(chars[i]);
                i += 1;
            }
            out.push(Tok::Ident(buf));
            continue;
        }
        let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
        if ["<=", ">=", "<>", "!="].contains(&two.as_str()) {
            out.push(Tok::Op(two));
            i += 2;
            continue;
        }
        if "+-*/%^=<>".contains(c) {
            out.push(Tok::Op(c.to_string()));
            i += 1;
            continue;
        }
        return Err(format!("未知字符: {c}"));
    }
    Ok(out)
}

#[derive(Clone, Debug)]
enum Val { Num(f64), Str(String), Bool(bool) }

impl Val {
    fn as_num(&self) -> Result<f64, String> {
        match self {
            Val::Num(n) => Ok(*n),
            Val::Str(s) => s.parse::<f64>().map_err(|_| format!("无法转为数字: {s}")),
            Val::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        }
    }
    fn display(&self) -> String {
        match self {
            Val::Num(n) => {
                if n.fract().abs() < 1e-12 { format!("{}", *n as i64) }
                else { format!("{:.10}", n).trim_end_matches('0').trim_end_matches('.').to_string() }
            }
            Val::Str(s) => s.clone(),
            Val::Bool(b) => if *b { "True".into() } else { "False".into() },
        }
    }
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    vars: HashMap<String, String>,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> { self.toks.get(self.pos) }
    fn eat(&mut self) -> Option<Tok> { let t = self.toks.get(self.pos).cloned(); self.pos += 1; t }

    fn parse(&mut self) -> Result<Val, String> {
        let v = self.parse_compare()?;
        Ok(v)
    }

    fn parse_compare(&mut self) -> Result<Val, String> {
        let mut left = self.parse_add()?;
        while let Some(Tok::Op(op)) = self.peek() {
            let op = op.clone();
            if !["=", "<", ">", "<=", ">=", "<>", "!="].contains(&op.as_str()) { break; }
            self.eat();
            let right = self.parse_add()?;
            let result = compare(&left, &right, &op);
            left = Val::Bool(result);
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<Val, String> {
        let mut left = self.parse_mul()?;
        while let Some(Tok::Op(op)) = self.peek() {
            let op = op.clone();
            if op != "+" && op != "-" { break; }
            self.eat();
            let right = self.parse_mul()?;
            left = match (&left, &right) {
                (Val::Str(a), Val::Str(b)) if op == "+" => Val::Str(format!("{a}{b}")),
                (Val::Str(a), _) if op == "+" => Val::Str(format!("{a}{}", right.display())),
                (_, Val::Str(b)) if op == "+" => Val::Str(format!("{}{b}", left.display())),
                _ => {
                    let (a, b) = (left.as_num()?, right.as_num()?);
                    Val::Num(if op == "+" { a + b } else { a - b })
                }
            };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Val, String> {
        let mut left = self.parse_unary()?;
        while let Some(Tok::Op(op)) = self.peek() {
            let op = op.clone();
            if !["*", "/", "%"].contains(&op.as_str()) { break; }
            self.eat();
            let right = self.parse_unary()?;
            let (a, b) = (left.as_num()?, right.as_num()?);
            left = Val::Num(match op.as_str() {
                "*" => a * b,
                "/" => if b == 0.0 { return Err("除以零".into()); } else { a / b },
                _ => if b == 0.0 { return Err("除以零".into()); } else { a % b },
            });
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Val, String> {
        match self.peek().cloned() {
            Some(Tok::Op(op)) if op == "-" || op == "+" => {
                self.eat();
                let v = self.parse_unary()?.as_num()?;
                Ok(Val::Num(if op == "-" { -v } else { v }))
            }
            Some(Tok::Ident(id)) if id.eq_ignore_ascii_case("not") => {
                self.eat();
                let v = self.parse_unary()?;
                Ok(Val::Bool(!truthy(&v)))
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Val, String> {
        let base = self.parse_primary()?.as_num()?;
        if matches!(self.peek(), Some(Tok::Op(op)) if op == "^") {
            self.eat();
            let exp = self.parse_unary()?.as_num()?;
            Ok(Val::Num(base.powf(exp)))
        } else {
            Ok(Val::Num(base))
        }
    }

    fn parse_primary(&mut self) -> Result<Val, String> {
        match self.eat() {
            Some(Tok::Num(n)) => Ok(Val::Num(n)),
            Some(Tok::Str(s)) => Ok(Val::Str(s)),
            Some(Tok::Lp) => {
                let v = self.parse_compare()?;
                match self.eat() {
                    Some(Tok::Rp) => Ok(v),
                    _ => Err("缺少右括号".into()),
                }
            }
            Some(Tok::Ident(name)) => {
                if matches!(self.peek(), Some(Tok::Lp)) {
                    self.eat();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Tok::Rp)) {
                        loop {
                            args.push(self.parse_compare()?);
                            if matches!(self.peek(), Some(Tok::Comma)) { self.eat(); continue; }
                            break;
                        }
                    }
                    match self.eat() {
                        Some(Tok::Rp) => {}
                        _ => return Err("函数调用缺少右括号".into()),
                    }
                    call_func(&name, &args)
                } else {
                    let upper = name.to_ascii_uppercase();
                    if upper == "TRUE" { Ok(Val::Bool(true)) }
                    else if upper == "FALSE" { Ok(Val::Bool(false)) }
                    else if upper == "PI" { Ok(Val::Num(std::f64::consts::PI)) }
                    else if let Some(v) = self.vars.get(&name) {
                        if let Ok(n) = v.parse::<f64>() { Ok(Val::Num(n)) } else { Ok(Val::Str(v.clone())) }
                    } else { Err(format!("未知标识符: {name}")) }
                }
            }
            Some(Tok::Op(op)) if op == "-" => Ok(Val::Num(-self.parse_primary()?.as_num()?)),
            other => Err(format!("表达式语法错误: {other:?}")),
        }
    }
}

fn truthy(v: &Val) -> bool {
    match v { Val::Bool(b) => *b, Val::Num(n) => *n != 0.0, Val::Str(s) => !s.is_empty() }
}

fn compare(a: &Val, b: &Val, op: &str) -> bool {
    if let (Val::Str(x), Val::Str(y)) = (a, b) {
        return match op { "=" => x == y, "<>" | "!=" => x != y, "<" => x < y, ">" => x > y, "<=" => x <= y, ">=" => x >= y, _ => false };
    }
    let (x, y) = (a.as_num().unwrap_or(f64::NAN), b.as_num().unwrap_or(f64::NAN));
    match op { "=" => x == y, "<>" | "!=" => x != y, "<" => x < y, ">" => x > y, "<=" => x <= y, ">=" => x >= y, _ => false }
}

fn call_func(name: &str, args: &[Val]) -> Result<Val, String> {
    let n = name.to_ascii_uppercase();
    let nums: Vec<f64> = args.iter().map(|a| a.as_num()).collect::<Result<_, _>>()?;
    Ok(match n.as_str() {
        "POWER" if nums.len() == 2 => Val::Num(nums[0].powf(nums[1])),
        "SQRT" if nums.len() == 1 => Val::Num(nums[0].sqrt()),
        "ABS" if nums.len() == 1 => Val::Num(nums[0].abs()),
        "ROUND" if nums.len() == 2 => { let p = 10f64.powi(nums[1] as i32); Val::Num((nums[0] * p).round() / p) }
        "TRUNC" if nums.len() == 1 => Val::Num(nums[0].trunc()),
        "MIN" if !nums.is_empty() => Val::Num(nums.iter().cloned().fold(f64::INFINITY, f64::min)),
        "MAX" if !nums.is_empty() => Val::Num(nums.iter().cloned().fold(f64::NEG_INFINITY, f64::max)),
        "RANDOM" => Val::Num(rand_f64()),
        "PI" => Val::Num(std::f64::consts::PI),
        "ASCII" if args.len() == 1 => Val::Num(args[0].display().chars().next().map(|c| c as u32 as f64).unwrap_or(0.0)),
        "CHAR" if nums.len() == 1 => Val::Str(char::from_u32(nums[0] as u32).unwrap_or('?').to_string()),
        "CHARS" if args.len() == 1 => Val::Num(args[0].display().chars().count() as f64),
        "SUBSTR" if args.len() >= 2 => {
            let s: String = args[0].display().chars().collect();
            let start = (nums[1] as isize - 1).max(0) as usize;
            let len = if args.len() >= 3 { nums[2] as usize } else { s.len() };
            Val::Str(s.chars().skip(start).take(len).collect())
        }
        "UPPER" if args.len() == 1 => Val::Str(args[0].display().to_uppercase()),
        "LOWER" if args.len() == 1 => Val::Str(args[0].display().to_lowercase()),
        "DATE" => Val::Str(chrono::Local::now().format("%Y-%m-%d").to_string()),
        "TIME" => Val::Str(chrono::Local::now().format("%H:%M:%S").to_string()),
        "NOW" => Val::Str(chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()),
        _ => return Err(format!("未知函数或参数错误: {name}")),
    })
}

fn rand_f64() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos();
    (n as f64) / 1_000_000_000.0
}

/// 计算表达式链：按 `=` 拆分（忽略引号内的 =），逐段计算，最后拼接为 a=b=结果。
pub fn evaluate_chain(input: &str) -> String {
    let text = input.trim();
    if text.is_empty() { return String::new(); }
    let mut segments = split_chain(text);
    if segments.len() < 2 {
        return match evaluate_single(text) {
            Ok(v) => v.display(),
            Err(e) => format!("错误: {e}"),
        };
    }
    let mut results: Vec<String> = Vec::new();
    for seg in &segments {
        if let Ok(v) = evaluate_single(seg) { results.push(v.display()); }
        else { return format!("错误: 无法计算 {seg}"); }
    }
    let last = results.pop().unwrap();
    segments.extend(results);
    format!("{}={}", segments.join("="), last)
}

fn split_chain(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut quote = '\0';
    let mut escaped = false;
    for c in s.chars() {
        if escaped { buf.push(c); escaped = false; continue; }
        if c == '\\' { buf.push(c); escaped = true; continue; }
        if quote != '\0' {
            buf.push(c);
            if c == quote { quote = '\0'; }
            continue;
        }
        if c == '"' || c == '\'' { quote = c; buf.push(c); continue; }
        if c == '=' { out.push(buf.trim().to_string()); buf.clear(); continue; }
        buf.push(c);
    }
    out.push(buf.trim().to_string());
    out
}

fn evaluate_single(s: &str) -> Result<Val, String> {
    let cleaned = s.replace(',', "");
    let toks = tokenize(&cleaned)?;
    let mut parser = Parser { toks, pos: 0, vars: HashMap::new() };
    parser.parse()
}
