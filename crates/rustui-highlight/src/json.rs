//! Lecture des grammaires, écrites en JSON par `tools/codegen/grammars.mjs`.

use std::borrow::Cow;

#[derive(Debug)]
pub(crate) enum Json {
    Text(Cow<'static, str>),
    List(Vec<Json>),
    Object(Vec<(Cow<'static, str>, Json)>),
    Flag(bool),
    /// Nombres et `null`, que les grammaires n'emploient pas.
    Other,
}

impl Json {
    pub fn parse(text: &'static str) -> Self {
        Parser { text, pos: 0 }.value()
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        self.entries().iter().find(|(k, _)| k == key).map(|(_, value)| value)
    }

    pub fn entries(&self) -> &[(Cow<'static, str>, Json)] {
        match self {
            Self::Object(entries) => entries,
            _ => &[],
        }
    }

    pub fn list(&self) -> Option<&[Json]> {
        match self {
            Self::List(items) => Some(items),
            _ => None,
        }
    }

    /// Texte non vide de la propriété `key`.
    pub fn text(&self, key: &str) -> Option<&str> {
        match self.get(key) {
            Some(Self::Text(text)) if !text.is_empty() => Some(text),
            _ => None,
        }
    }

    pub fn flag(&self, key: &str) -> bool {
        // Certaines grammaires écrivent `1` au lieu de `true`.
        matches!(self.get(key), Some(Self::Flag(true) | Self::Other))
    }
}

struct Parser {
    text: &'static str,
    pos: usize,
}

impl Parser {
    fn peek(&mut self) -> u8 {
        let bytes = self.text.as_bytes();
        while matches!(bytes[self.pos], b' ' | b'\n' | b'\t' | b'\r' | b',' | b':') {
            self.pos += 1;
        }
        bytes[self.pos]
    }

    fn value(&mut self) -> Json {
        match self.peek() {
            b'{' => {
                self.pos += 1;
                let mut entries = Vec::new();
                while self.peek() != b'}' {
                    entries.push((self.string(), self.value()));
                }
                self.pos += 1;
                Json::Object(entries)
            }
            b'[' => {
                self.pos += 1;
                let mut items = Vec::new();
                while self.peek() != b']' {
                    items.push(self.value());
                }
                self.pos += 1;
                Json::List(items)
            }
            b'"' => Json::Text(self.string()),
            first => {
                let rest = &self.text[self.pos..];
                self.pos += rest.find([',', '}', ']']).unwrap_or(rest.len());
                match first {
                    b't' => Json::Flag(true),
                    b'f' => Json::Flag(false),
                    _ => Json::Other,
                }
            }
        }
    }

    fn string(&mut self) -> Cow<'static, str> {
        self.peek();
        self.pos += 1;
        let start = self.pos;
        let rest = &self.text[start..];
        let stop = rest.find(['"', '\\']).expect("chaîne fermée");
        self.pos += stop;
        if rest.as_bytes()[stop] == b'"' {
            self.pos += 1;
            return Cow::Borrowed(&rest[..stop]);
        }
        let mut out = String::from(&rest[..stop]);
        loop {
            let rest = &self.text[self.pos..];
            let stop = rest.find(['"', '\\']).expect("chaîne fermée");
            out.push_str(&rest[..stop]);
            self.pos += stop + 1;
            if rest.as_bytes()[stop] == b'"' {
                return Cow::Owned(out);
            }
            let escaped = self.text.as_bytes()[self.pos];
            self.pos += 1;
            out.push(match escaped {
                b'n' => '\n',
                b't' => '\t',
                b'r' => '\r',
                b'b' => '\u{8}',
                b'f' => '\u{c}',
                b'u' => {
                    let code = u32::from_str_radix(&self.text[self.pos..self.pos + 4], 16).unwrap_or(0xFFFF);
                    self.pos += 4;
                    char::from_u32(code).unwrap_or('\u{FFFF}')
                }
                other => other as char,
            });
        }
    }
}
