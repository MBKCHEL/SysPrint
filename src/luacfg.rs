//! Tiny dependency-free config parser.
//!
//! Reads `config.lua` (Lua-flavoured) and, for backward compatibility,
//! the legacy `config.toml`. Both reduce to the same [`Table`] tree, so a
//! single small parser covers them:
//!
//! * `key = value` assignments, `[section]` headers, dotted `a.b = ...`
//! * tables `{ key = value }`, lists `{ "a", "b" }` / `[ "a", "b" ]`
//! * strings `"..."` / `'...'`, booleans, numbers
//! * comments `-- line`, `--[[ block ]]` and `# line`
//! * keys are normalised to snake_case (`logo-color` == `logo_color`)
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Str(String),
    Num(f64),
    Bool(bool),
    List(Vec<Val>),
    Tab(Table),
}

/// Ordered key/value tree; duplicate keys overwrite.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Table(Vec<(String, Val)>);

fn key_matches(stored: &str, key: &str) -> bool {
    stored.len() == key.len()
        && stored.bytes().zip(key.bytes()).all(|(s, k)| {
            s == if k == b'-' { b'_' } else { k }
        })
}

fn normalize_key(key: &str) -> String {
    if key.as_bytes().contains(&b'-') {
        key.replace('-', "_")
    } else {
        key.to_owned()
    }
}

fn normalize_owned(mut key: String) -> String {
    if key.as_bytes().contains(&b'-') {
        key = key.replace('-', "_");
    }
    key
}

impl Table {
    fn insert_owned(&mut self, key: String, value: Val) {
        let key = normalize_owned(key);
        match self.0.iter_mut().find(|(k, _)| *k == key) {
            Some(slot) => slot.1 = value,
            None => self.0.push((key, value)),
        }
    }

    fn table_or_insert(&mut self, key: &str) -> &mut Table {
        if let Some(pos) = self.0.iter().position(|(k, _)| key_matches(k, key)) {
            if !matches!(self.0[pos].1, Val::Tab(_)) {
                self.0[pos].1 = Val::Tab(Table::default());
            }
            return match &mut self.0[pos].1 {
                Val::Tab(t) => t,
                _ => unreachable!(),
            };
        }
        let key = normalize_key(key);
        self.0.push((key, Val::Tab(Table::default())));
        match &mut self.0.last_mut().expect("just pushed").1 {
            Val::Tab(t) => t,
            _ => unreachable!(),
        }
    }

    fn table_or_insert_owned(&mut self, key: String) -> &mut Table {
        if let Some(pos) = self.0.iter().position(|(k, _)| key_matches(k, &key)) {
            if !matches!(self.0[pos].1, Val::Tab(_)) {
                self.0[pos].1 = Val::Tab(Table::default());
            }
            return match &mut self.0[pos].1 {
                Val::Tab(t) => t,
                _ => unreachable!(),
            };
        }
        let key = normalize_owned(key);
        self.0.push((key, Val::Tab(Table::default())));
        match &mut self.0.last_mut().expect("just pushed").1 {
            Val::Tab(t) => t,
            _ => unreachable!(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&Val> {
        self.0.iter().find(|(k, _)| key_matches(k, key)).map(|(_, v)| v)
    }

    fn get_mut(&mut self, key: &str) -> Option<&mut Val> {
        self.0.iter_mut().find(|(k, _)| key_matches(k, key)).map(|(_, v)| v)
    }

    pub fn get_map_tracked(
        &mut self,
        key: &str,
        mut default: HashMap<String, String>,
        needs_rewrite: &mut bool,
    ) -> HashMap<String, String> {
        let mut found = 0usize;
        let expected = default.len();
        if let Some(Val::Tab(t)) = self.get_mut(key) {
            for (k, v) in t.0.drain(..) {
                if let Val::Str(s) = v {
                    if default.contains_key(&k) {
                        found += 1;
                    }
                    default.insert(k, s);
                } else {
                    *needs_rewrite = true;
                }
            }
            if found < expected {
                *needs_rewrite = true;
            }
        } else {
            *needs_rewrite = true;
        }
        default
    }

    #[allow(dead_code)]
    pub fn get_table(&self, key: &str) -> Option<&Table> {
        match self.get(key) {
            Some(Val::Tab(t)) => Some(t),
            _ => None,
        }
    }

    pub fn get_table_mut(&mut self, key: &str) -> Option<&mut Table> {
        match self.get_mut(key) {
            Some(Val::Tab(t)) => Some(t),
            _ => None,
        }
    }

    #[allow(dead_code)]
    pub fn get_str(&self, key: &str, default: &str) -> String {
        match self.get(key) {
            Some(Val::Str(s)) => s.clone(),
            _ => default.to_string(),
        }
    }

    pub fn get_bool_tracked(&self, key: &str, default: bool, needs_rewrite: &mut bool) -> bool {
        match self.get(key) {
            Some(Val::Bool(b)) => *b,
            _ => {
                *needs_rewrite = true;
                default
            }
        }
    }

    #[allow(dead_code)]
    pub fn get_strs(&self, key: &str, default: Vec<String>) -> Vec<String> {
        match self.get(key) {
            Some(Val::List(items)) => items
                .iter()
                .filter_map(|v| match v {
                    Val::Str(s) => Some(s.clone()),
                    _ => None,
                })
                .collect(),
            _ => default,
        }
    }

    pub fn take_str(&mut self, key: &str) -> Option<String> {
        match self.get_mut(key) {
            Some(Val::Str(s)) => Some(std::mem::take(s)),
            _ => None,
        }
    }

    pub fn take_usize(&mut self, key: &str) -> Option<usize> {
        match self.get_mut(key) {
            Some(Val::Num(n)) if n.is_finite() && *n >= 0.0 => Some(*n as usize),
            Some(Val::Str(s)) => s.trim().parse().ok(),
            _ => None,
        }
    }

    pub fn take_strs(&mut self, key: &str) -> Option<Vec<String>> {
        match self.get_mut(key) {
            Some(Val::List(items)) => {
                let mut out = Vec::with_capacity(items.len());
                for v in items.drain(..) {
                    if let Val::Str(s) = v {
                        out.push(s);
                    }
                }
                Some(out)
            }
            _ => None,
        }
    }
}

pub fn parse(src: &str) -> Result<Table, String> {
    let mut p = Parser { s: src, i: 0, line: 1 };
    p.file()
}

struct Parser<'a> {
    s: &'a str,
    i: usize,
    line: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<char> {
        self.s[self.i..].chars().next()
    }

    fn peek2(&self) -> Option<char> {
        self.s[self.i..].chars().nth(1)
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.i += c.len_utf8();
        if c == '\n' {
            self.line += 1;
        }
        Some(c)
    }

    fn err<T>(&self, msg: &str) -> Result<T, String> {
        Err(format!("line {}: {msg}", self.line))
    }

    fn skip_ws(&mut self) -> Result<(), String> {
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => {
                    self.bump();
                }
                Some('#') => self.line_comment(),
                Some('-') if self.peek2() == Some('-') => {
                    let start_line = self.line;
                    self.bump();
                    self.bump();
                    if self.peek() == Some('[') && self.peek2() == Some('[') {
                        self.bump();
                        self.bump();
                        let mut closed = false;
                        while self.peek().is_some() {
                            if self.peek() == Some(']') && self.peek2() == Some(']') {
                                self.bump();
                                self.bump();
                                closed = true;
                                break;
                            }
                            self.bump();
                        }
                        if !closed {
                            return Err(format!("line {start_line}: unterminated block comment"));
                        }
                    } else {
                        self.line_comment();
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn line_comment(&mut self) {
        while let Some(c) = self.peek() {
            self.bump();
            if c == '\n' {
                break;
            }
        }
    }

    fn word(&mut self) -> String {
        let start = self.i;
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == '_' || (c == '-' && self.peek2() != Some('-')) {
                self.bump();
            } else {
                break;
            }
        }
        self.s[start..self.i].to_string()
    }

    fn key(&mut self) -> Result<String, String> {
        match self.peek() {
            Some('"') | Some('\'') => self.string(),
            Some(c) if c.is_ascii_alphanumeric() || c == '_' || c == '-' => Ok(self.word()),
            _ => self.err("expected a key"),
        }
    }

    fn string(&mut self) -> Result<String, String> {
        let quote = match self.bump() {
            Some(q) => q,
            None => return self.err("unterminated string"),
        };

        let rest = &self.s[self.i..];
        if let Some(pos) = rest.find(|c| c == quote || c == '\\') {
            if rest.as_bytes()[pos] == quote as u8 {
                let content = &rest[..pos];
                self.line += content.bytes().filter(|&b| b == b'\n').count();
                let out = content.to_owned();
                self.i += pos + quote.len_utf8();
                return Ok(out);
            }
        }

        let mut out = String::with_capacity(32);
        loop {
            match self.bump() {
                None => return self.err("unterminated string"),
                Some(c) if c == quote => break,
                Some('\\') => match self.bump() {
                    None => return self.err("unterminated string"),
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('"') => out.push('"'),
                    Some('\'') => out.push('\''),
                    Some('\\') => out.push('\\'),
                    // Keep unknown escapes (e.g. Windows paths like `C:\Users`) intact.
                    Some(c) => {
                        out.push('\\');
                        out.push(c);
                    }
                },
                Some(c) => out.push(c),
            }
        }
        Ok(out)
    }

    fn number(&mut self) -> Result<Val, String> {
        let start = self.i;
        if self.peek() == Some('-') {
            self.bump();
        }
        let mut dot = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || (c == '.' && !dot) {
                dot = dot || c == '.';
                self.bump();
            } else {
                break;
            }
        }
        let text = &self.s[start..self.i];
        match text.parse::<f64>() {
            Ok(n) => Ok(Val::Num(n)),
            Err(_) => self.err(&format!("invalid number `{text}`")),
        }
    }

    /// Top level: `key = value` assignments and `[section]` headers.
    fn file(&mut self) -> Result<Table, String> {
        let mut root = Table::default();
        let mut section: Vec<String> = Vec::new();
        loop {
            self.skip_ws()?;
            match self.peek() {
                None => return Ok(root),
                Some('[') => {
                    self.bump();
                    if self.peek() == Some('[') {
                        return self.err("`[[array]]` tables are not supported");
                    }
                    let mut path = Vec::new();
                    loop {
                        self.skip_ws()?;
                        path.push(self.key()?);
                        self.skip_ws()?;
                        if self.peek() == Some('.') {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    if self.peek() != Some(']') {
                        return self.err("expected `]`");
                    }
                    self.bump();
                    section = path;
                }
                Some(';') => {
                    self.bump();
                }
                Some(c)
                    if c.is_ascii_alphanumeric()
                        || c == '_'
                        || c == '-'
                        || c == '"'
                        || c == '\'' =>
                {
                    let mut path = self.key_path()?;
                    if self.peek() != Some('=') {
                        return self.err("expected `=`");
                    }
                    self.bump();
                    let value = self.value()?;
                    insert_section_path(&mut root, &section, &mut path, value);
                }
                _ => return self.err("expected a key or `[section]`"),
            }
        }
    }

    /// `a`, `a.b`, `"a".b` — a dotted key chain.
    fn key_path(&mut self) -> Result<Vec<String>, String> {
        let mut path = Vec::with_capacity(4);
        path.push(self.key()?);
        loop {
            self.skip_ws()?;
            if self.peek() == Some('.') {
                self.bump();
                self.skip_ws()?;
                path.push(self.key()?);
            } else {
                return Ok(path);
            }
        }
    }

    fn value(&mut self) -> Result<Val, String> {
        self.skip_ws()?;
        match self.peek() {
            Some('"') | Some('\'') => Ok(Val::Str(self.string()?)),
            Some('{') => self.table(),
            Some('[') => self.list(),
            Some(c) if c.is_ascii_digit() || c == '-' => self.number(),
            Some(c) if c.is_ascii_alphabetic() || c == '_' => {
                let start = self.i;
                while let Some(c) = self.peek() {
                    if c.is_ascii_alphanumeric()
                        || c == '_'
                        || (c == '-' && self.peek2() != Some('-'))
                    {
                        self.bump();
                    } else {
                        break;
                    }
                }
                let w = &self.s[start..self.i];
                match w {
                    "true" => Ok(Val::Bool(true)),
                    "false" => Ok(Val::Bool(false)),
                    _ => self.err(&format!("unexpected word `{w}`")),
                }
            }
            _ => self.err("expected a value"),
        }
    }

    fn key_lookahead(&mut self) -> bool {
        match self.peek() {
            Some(quote @ ('"' | '\'')) => {
                self.bump();
                let mut closed = false;
                while let Some(c) = self.bump() {
                    if c == '\\' {
                        if self.bump().is_none() {
                            break;
                        }
                    } else if c == quote {
                        closed = true;
                        break;
                    }
                }
                if !closed {
                    return false;
                }
            }
            Some(c) if c.is_ascii_alphanumeric() || c == '_' || c == '-' => {
                while let Some(c) = self.peek() {
                    if c.is_ascii_alphanumeric()
                        || c == '_'
                        || (c == '-' && self.peek2() != Some('-'))
                    {
                        self.bump();
                    } else {
                        break;
                    }
                }
            }
            _ => return false,
        }
        if self.skip_ws().is_err() {
            return false;
        }
        matches!(self.peek(), Some('=') | Some('.'))
    }

    /// `{ key = value, ... }` or `{ "a", "b" }`.
    fn table(&mut self) -> Result<Val, String> {
        self.bump(); // '{'
        let mut tab = Table::default();
        let mut list: Vec<Val> = Vec::new();
        let mut is_table: Option<bool> = None;
        loop {
            self.skip_ws()?;
            match self.peek() {
                None => return self.err("unterminated table"),
                Some('}') => {
                    self.bump();
                    break;
                }
                _ => {}
            }
            // Lookahead: `key =` / `key .` means a table entry, else a list item.
            let save = (self.i, self.line);
            let keyish = self.key_lookahead();
            self.i = save.0;
            self.line = save.1;
            let table_entry = match is_table {
                Some(v) => v,
                None => {
                    is_table = Some(keyish);
                    keyish
                }
            };
            if table_entry != keyish {
                return self.err("cannot mix table entries and list items");
            }
            if table_entry {
                let mut path = self.key_path()?;
                if self.peek() != Some('=') {
                    return self.err("expected `=`");
                }
                self.bump();
                let value = self.value()?;
                insert_path(&mut tab, &mut path, value);
            } else {
                list.push(self.value()?);
            }
            self.skip_ws()?;
            match self.peek() {
                Some(',') | Some(';') => {
                    self.bump();
                }
                Some('}') => {}
                _ => return self.err("expected `,` or `}`"),
            }
        }
        Ok(match is_table {
            Some(true) => Val::Tab(tab),
            _ => Val::List(list),
        })
    }

    /// `[ "a", "b" ]`
    fn list(&mut self) -> Result<Val, String> {
        self.bump(); // '['
        let mut list = Vec::new();
        loop {
            self.skip_ws()?;
            match self.peek() {
                None => return self.err("unterminated list"),
                Some(']') => {
                    self.bump();
                    break;
                }
                _ => {}
            }
            list.push(self.value()?);
            self.skip_ws()?;
            match self.peek() {
                Some(',') | Some(';') => {
                    self.bump();
                }
                Some(']') => {}
                _ => return self.err("expected `,` or `]`"),
            }
        }
        Ok(Val::List(list))
    }
}

/// Walk/create nested tables along `path`, then store `value` at the leaf.
fn insert_path(root: &mut Table, path: &mut Vec<String>, value: Val) {
    if path.is_empty() {
        return;
    }
    let key = path.remove(0);
    if path.is_empty() {
        root.insert_owned(key, value);
        return;
    }
    let sub = root.table_or_insert_owned(key);
    insert_path(sub, path, value);
}

fn insert_section_path(root: &mut Table, section: &[String], path: &mut Vec<String>, value: Val) {
    let Some((key, rest)) = section.split_first() else {
        insert_path(root, path, value);
        return;
    };
    let sub = root.table_or_insert(key);
    insert_section_path(sub, rest, path, value);
}
