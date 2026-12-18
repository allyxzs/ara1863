//! Minimal JSON parser (stdlib only): objects, arrays, strings, numbers, bool, null.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self { Value::Num(n) => Some(*n), _ => None }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { Value::Str(s) => Some(s), _ => None }
    }
    pub fn as_arr(&self) -> Option<&Vec<Value>> {
        match self { Value::Arr(a) => Some(a), _ => None }
    }
}

pub fn parse(input: &str) -> Result<Value, String> {
    let bytes: Vec<char> = input.chars().collect();
    let mut pos = 0usize;
    let v = value(&bytes, &mut pos)?;
    skip_ws(&bytes, &mut pos);
    if pos != bytes.len() { return Err("trailing characters after JSON".into()); }
    Ok(v)
}

fn skip_ws(b: &[char], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_whitespace() { *pos += 1; }
}

fn value(b: &[char], pos: &mut usize) -> Result<Value, String> {
    skip_ws(b, pos);
    match b.get(*pos) {
        Some('{') => {
            *pos += 1;
            let mut pairs = Vec::new();
            skip_ws(b, pos);
            if b.get(*pos) == Some(&'}') { *pos += 1; return Ok(Value::Obj(pairs)); }
            loop {
                let key = match value(b, pos)? {
                    Value::Str(s) => s,
                    _ => return Err("object key must be a string".into()),
                };
                skip_ws(b, pos);
                if b.get(*pos) != Some(&':') { return Err("expected ':'".into()); }
                *pos += 1;
                let v = value(b, pos)?;
                pairs.push((key, v));
                skip_ws(b, pos);
                match b.get(*pos) {
                    Some(',') => { *pos += 1; }
                    Some('}') => { *pos += 1; break; }
                    _ => return Err("expected ',' or '}'".into()),
                }
            }
            Ok(Value::Obj(pairs))
        }
        Some('[') => {
            *pos += 1;
            let mut items = Vec::new();
            skip_ws(b, pos);
            if b.get(*pos) == Some(&']') { *pos += 1; return Ok(Value::Arr(items)); }
            loop {
                items.push(value(b, pos)?);
                skip_ws(b, pos);
                match b.get(*pos) {
                    Some(',') => { *pos += 1; }
                    Some(']') => { *pos += 1; break; }
                    _ => return Err("expected ',' or ']'".into()),
                }
            }
            Ok(Value::Arr(items))
        }
        Some('"') => Ok(Value::Str(string(b, pos)?)),
        Some('t') => literal(b, pos, "true", Value::Bool(true)),
        Some('f') => literal(b, pos, "false", Value::Bool(false)),
        Some('n') => literal(b, pos, "null", Value::Null),
        Some(_) => number(b, pos),
        None => Err("unexpected end of JSON".into()),
    }
}

fn literal(b: &[char], pos: &mut usize, word: &str, v: Value) -> Result<Value, String> {
    for c in word.chars() {
        if b.get(*pos) != Some(&c) { return Err(format!("bad literal, expected {word}")); }
        *pos += 1;
    }
    Ok(v)
}

fn string(b: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // opening quote
    let mut out = String::new();
    loop {
        match b.get(*pos) {
            None => return Err("unterminated string".into()),
            Some('"') => { *pos += 1; return Ok(out); }
            Some('\\') => {
                *pos += 1;
                match b.get(*pos) {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('b') => out.push('\u{0008}'),
                    Some('f') => out.push('\u{000c}'),
                    Some('u') => {
                        let hex: String = (1..=4).filter_map(|i| b.get(*pos + i)).collect();
                        let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u escape")?;
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        *pos += 4;
                    }
                    _ => return Err("bad escape".into()),
                }
                *pos += 1;
            }
            Some(c) => { out.push(*c); *pos += 1; }
        }
    }
}

fn number(b: &[char], pos: &mut usize) -> Result<Value, String> {
    let start = *pos;
    while *pos < b.len() && (b[*pos].is_ascii_digit() || "-+.eE".contains(b[*pos])) { *pos += 1; }
    let text: String = b[start..*pos].iter().collect();
    text.parse::<f64>().map(Value::Num).map_err(|_| format!("bad number {text}"))
}

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
