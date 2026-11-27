//! Minimal Valve KeyValues (VDF) parser/serializer for `localconfig.vdf` and
//! `libraryfolders.vdf`. Preserves key order. Refuses files with conditionals
//! (`[$WIN32]`) rather than risk dropping them.

use crate::domain::{OptError, OptResult};

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Value(String),
    Object(Vec<(String, Node)>),
}

impl Node {
    pub fn get(&self, key: &str) -> Option<&Node> {
        match self {
            Node::Object(items) => items.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Node> {
        match self {
            Node::Object(items) => items.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Node::Value(s) => Some(s),
            _ => None,
        }
    }
    /// Get or create a child object.
    pub fn object_mut(&mut self, key: &str) -> OptResult<&mut Node> {
        let Node::Object(items) = self else {
            return Err(OptError::Other(format!("vdf: `{key}` parent is not an object")));
        };
        let idx = match items.iter().position(|(k, _)| k.eq_ignore_ascii_case(key)) {
            Some(i) => i,
            None => {
                items.push((key.to_string(), Node::Object(vec![])));
                items.len() - 1
            }
        };
        match &mut items[idx].1 {
            n @ Node::Object(_) => Ok(n),
            _ => Err(OptError::Other(format!("vdf: `{key}` is a value, expected object"))),
        }
    }
    pub fn set_value(&mut self, key: &str, value: &str) -> OptResult<()> {
        let Node::Object(items) = self else {
            return Err(OptError::Other("vdf: not an object".into()));
        };
        match items.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(key)) {
            Some((_, v)) => *v = Node::Value(value.to_string()),
            None => items.push((key.to_string(), Node::Value(value.to_string()))),
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
enum Tok {
    Str(String),
    Open,
    Close,
}

fn tokenize(src: &str) -> OptResult<Vec<Tok>> {
    let mut toks = Vec::new();
    let mut it = src.chars().peekable();
    while let Some(&c) = it.peek() {
        match c {
            c if c.is_whitespace() || c == '\u{feff}' => {
                it.next();
            }
            '/' => {
                it.next();
                if it.peek() == Some(&'/') {
                    for ch in it.by_ref() {
                        if ch == '\n' {
                            break;
                        }
                    }
                } else {
                    return Err(OptError::Other("vdf: unexpected '/'".into()));
                }
            }
            '{' => {
                it.next();
                toks.push(Tok::Open);
            }
            '}' => {
                it.next();
                toks.push(Tok::Close);
            }
            '[' => return Err(OptError::Other("vdf: conditional blocks are not supported; file left unchanged".into())),
            '"' => {
                it.next();
                let mut s = String::new();
                loop {
                    match it.next() {
                        None => return Err(OptError::Other("vdf: unterminated string".into())),
                        Some('"') => break,
                        Some('\\') => match it.next() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some('\\') => s.push('\\'),
                            Some('"') => s.push('"'),
                            Some(o) => {
                                s.push('\\');
                                s.push(o);
                            }
                            None => return Err(OptError::Other("vdf: bad escape".into())),
                        },
                        Some(ch) => s.push(ch),
                    }
                }
                toks.push(Tok::Str(s));
            }
            _ => {
                // unquoted token
                let mut s = String::new();
                while let Some(&ch) = it.peek() {
                    if ch.is_whitespace() || ch == '{' || ch == '}' || ch == '"' {
                        break;
                    }
                    s.push(ch);
                    it.next();
                }
                toks.push(Tok::Str(s));
            }
        }
    }
    Ok(toks)
}

fn parse_object(toks: &[Tok], pos: &mut usize, top: bool) -> OptResult<Vec<(String, Node)>> {
    let mut items = Vec::new();
    loop {
        match toks.get(*pos) {
            None if top => return Ok(items),
            None => return Err(OptError::Other("vdf: unexpected end of file".into())),
            Some(Tok::Close) if !top => {
                *pos += 1;
                return Ok(items);
            }
            Some(Tok::Str(k)) => {
                let key = k.clone();
                *pos += 1;
                match toks.get(*pos) {
                    Some(Tok::Str(v)) => {
                        items.push((key, Node::Value(v.clone())));
                        *pos += 1;
                    }
                    Some(Tok::Open) => {
                        *pos += 1;
                        let child = parse_object(toks, pos, false)?;
                        items.push((key, Node::Object(child)));
                    }
                    _ => return Err(OptError::Other(format!("vdf: key `{key}` has no value"))),
                }
            }
            Some(t) => return Err(OptError::Other(format!("vdf: unexpected token {t:?}"))),
        }
    }
}

/// Parse a whole file into a root object.
pub fn parse(src: &str) -> OptResult<Node> {
    let toks = tokenize(src)?;
    let mut pos = 0;
    Ok(Node::Object(parse_object(&toks, &mut pos, true)?))
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn write_items(out: &mut String, items: &[(String, Node)], depth: usize) {
    let indent = "\t".repeat(depth);
    for (k, v) in items {
        match v {
            Node::Value(s) => {
                out.push_str(&format!("{indent}\"{}\"\t\t\"{}\"\n", escape(k), escape(s)));
            }
            Node::Object(children) => {
                out.push_str(&format!("{indent}\"{}\"\n{indent}{{\n", escape(k)));
                write_items(out, children, depth + 1);
                out.push_str(&format!("{indent}}}\n"));
            }
        }
    }
}

/// Serialize in Steam's own style (tabs).
pub fn serialize(root: &Node) -> String {
    let mut out = String::new();
    if let Node::Object(items) = root {
        write_items(&mut out, items, 0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_edit() {
        let src = "\"UserLocalConfigStore\"\n{\n\t\"Software\"\n\t{\n\t\t\"Valve\"\n\t\t{\n\t\t\t\"Steam\"\n\t\t\t{\n\t\t\t\t\"apps\"\n\t\t\t\t{\n\t\t\t\t\t\"730\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"LastPlayed\"\t\t\"1700000000\"\n\t\t\t\t\t\t\"LaunchOptions\"\t\t\"-novid \\\"quoted\\\"\"\n\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t}\n\t\t}\n\t}\n}\n";
        let mut root = parse(src).unwrap();
        let app = root
            .object_mut("UserLocalConfigStore").unwrap()
            .object_mut("Software").unwrap()
            .object_mut("Valve").unwrap()
            .object_mut("Steam").unwrap()
            .object_mut("apps").unwrap()
            .object_mut("730").unwrap();
        assert_eq!(app.get("launchoptions").unwrap().as_str(), Some("-novid \"quoted\""));
        app.set_value("LaunchOptions", "-high").unwrap();
        let out = serialize(&root);
        let again = parse(&out).unwrap();
        assert_eq!(serialize(&again), out);
        assert!(out.contains("\"LaunchOptions\"\t\t\"-high\""));
        assert!(out.contains("\"LastPlayed\""));
    }

    #[test]
    fn rejects_conditionals() {
        assert!(parse("\"a\" \"b\" [$WIN32]").is_err());
    }
}
