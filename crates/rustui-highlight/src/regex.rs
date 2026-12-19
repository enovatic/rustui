//! Expressions régulières des grammaires TextMate (syntaxe Oniguruma).
//!
//! Le comportement est celui du moteur JavaScript de shiki : une expression est d'abord réécrite (appels de groupes
//! recopiés, références résolues), puis exécutée avec retour arrière.

use crate::unicode::{CONNECTOR, DIGIT, LETTER, MARK, NUMBER};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// Niveaux d'imbrication d'un groupe qui s'appelle lui-même.
const RECURSION_LIMIT: usize = 5;
/// Au-delà, la recherche est abandonnée : une expression ne doit pas bloquer la page.
const STEP_LIMIT: usize = 4_000_000;
const UNSET: usize = usize::MAX;

/// Position de chaque groupe, 0 étant le texte entier. `None` pour un groupe qui n'a pas servi.
pub(crate) type Captures = Rc<[Option<(usize, usize)>]>;

// ---------------------------------------------------------------- caractères

#[derive(Clone, Copy, Debug, PartialEq)]
enum Property {
    Alphabetic,
    Letter,
    Mark,
    Number,
    Digit,
    Connector,
    Upper,
    Lower,
    Space,
    Word,
    PosixWord,
    Alnum,
    Hex,
    Ascii,
    Blank,
    Control,
    Graph,
    Print,
    Punctuation,
}

fn in_ranges(table: &[(u32, u32)], c: char) -> bool {
    let c = c as u32;
    let i = table.partition_point(|(_, end)| *end < c);
    table.get(i).is_some_and(|(start, _)| *start <= c)
}

impl Property {
    fn parse(name: &str) -> Option<Self> {
        let slug: String =
            name.chars().filter(|c| !matches!(c, ' ' | '-' | '_')).flat_map(char::to_lowercase).collect();
        Some(match slug.as_str() {
            "alpha" | "alphabetic" => Self::Alphabetic,
            "l" | "letter" => Self::Letter,
            "m" | "mark" => Self::Mark,
            "n" | "number" => Self::Number,
            "nd" | "digit" => Self::Digit,
            "pc" => Self::Connector,
            "upper" | "uppercase" => Self::Upper,
            "lower" | "lowercase" => Self::Lower,
            "space" | "whitespace" => Self::Space,
            "word" => Self::PosixWord,
            "alnum" => Self::Alnum,
            "xdigit" | "ahex" => Self::Hex,
            "ascii" => Self::Ascii,
            "blank" => Self::Blank,
            "cntrl" => Self::Control,
            "graph" => Self::Graph,
            "print" => Self::Print,
            "punct" => Self::Punctuation,
            _ => return None,
        })
    }

    fn has(self, c: char) -> bool {
        match self {
            Self::Alphabetic => c.is_alphabetic(),
            Self::Letter => {
                if c.is_ascii() {
                    c.is_ascii_alphabetic()
                } else {
                    in_ranges(LETTER, c)
                }
            }
            Self::Mark => !c.is_ascii() && in_ranges(MARK, c),
            Self::Number => {
                if c.is_ascii() {
                    c.is_ascii_digit()
                } else {
                    in_ranges(NUMBER, c)
                }
            }
            Self::Digit => {
                if c.is_ascii() {
                    c.is_ascii_digit()
                } else {
                    in_ranges(DIGIT, c)
                }
            }
            Self::Connector => c == '_' || (!c.is_ascii() && in_ranges(CONNECTOR, c)),
            Self::Upper => c.is_uppercase(),
            Self::Lower => c.is_lowercase(),
            Self::Space => c.is_whitespace(),
            Self::Word => [Self::Letter, Self::Mark, Self::Number, Self::Connector].iter().any(|p| p.has(c)),
            Self::PosixWord => [Self::Alphabetic, Self::Mark, Self::Digit, Self::Connector].iter().any(|p| p.has(c)),
            Self::Alnum => c.is_alphabetic() || Self::Digit.has(c),
            Self::Hex => c.is_ascii_hexdigit(),
            Self::Ascii => c.is_ascii(),
            Self::Blank => {
                c == ' '
                    || c == '\t'
                    || (!c.is_ascii()
                        && c.is_whitespace()
                        && !Self::Control.has(c)
                        && !matches!(c, '\u{2028}' | '\u{2029}'))
            }
            Self::Control => c.is_control(),
            Self::Graph => !c.is_whitespace() && !c.is_control(),
            Self::Print => !c.is_control() && !matches!(c, '\u{2028}' | '\u{2029}'),
            Self::Punctuation => {
                c.is_ascii_punctuation()
                    || (!c.is_ascii()
                        && !c.is_alphanumeric()
                        && !c.is_whitespace()
                        && !c.is_control()
                        && !Self::Mark.has(c))
            }
        }
    }
}

#[derive(Clone, Debug)]
enum Class {
    Char(char),
    Range(char, char),
    Property(Property, bool),
    Union(Vec<Class>, bool),
    Intersection(Vec<Class>, bool),
}

/// Autre casse d'un caractère, ou lui-même.
fn other_case(c: char) -> char {
    let single = |mut it: Box<dyn Iterator<Item = char>>| match (it.next(), it.next()) {
        (Some(one), None) => one,
        _ => c,
    };
    let lower = single(Box::new(c.to_lowercase()));
    if lower != c { lower } else { single(Box::new(c.to_uppercase())) }
}

fn same_letter(a: char, b: char) -> bool {
    a == b || other_case(a) == b
}

impl Class {
    fn has(&self, c: char, fold: bool) -> bool {
        match self {
            Self::Char(x) => *x == c || (fold && other_case(c) == *x),
            Self::Range(a, b) => (*a..=*b).contains(&c) || (fold && (*a..=*b).contains(&other_case(c))),
            Self::Property(p, negated) => (p.has(c) || (fold && p.has(other_case(c)))) != *negated,
            Self::Union(all, negated) => all.iter().any(|x| x.has(c, fold)) != *negated,
            Self::Intersection(all, negated) => all.iter().all(|x| x.has(c, fold)) != *negated,
        }
    }
}

/// Ensemble de caractères : une carte de bits pour l'ASCII, la description d'origine pour le reste.
#[derive(Clone, Debug)]
struct Set {
    ascii: u128,
    class: Class,
    fold: bool,
}

impl Set {
    fn new(class: Class, fold: bool) -> Self {
        let ascii = (0..128u8).filter(|c| class.has(*c as char, fold)).fold(0, |bits, c| bits | 1 << c);
        Self { ascii, class, fold }
    }

    #[inline]
    fn has(&self, c: char) -> bool {
        if c.is_ascii() { self.ascii >> (c as u32) & 1 == 1 } else { self.class.has(c, self.fold) }
    }
}

// ---------------------------------------------------------------- lecture

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Greedy,
    Lazy,
    Possessive,
}

#[derive(Clone, Debug, PartialEq)]
enum Target {
    Number(usize),
    Name(Rc<str>),
}

#[derive(Clone, Debug)]
enum Node {
    Char(char, bool),
    Set(Rc<Set>),
    Start,
    End,
    EndOrNewline,
    Word(bool),
    Search,
    Fail,
    Group { atomic: bool, alternatives: Vec<Vec<Node>> },
    Capture { number: usize, name: Option<Rc<str>>, alternatives: Rc<Vec<Vec<Node>>> },
    Look { behind: bool, negated: bool, alternatives: Vec<Vec<Node>> },
    Repeat { kind: Kind, min: usize, max: usize, body: Box<Node> },
    Back(Target, bool),
    Call(Target),
}

#[derive(Debug)]
pub(crate) struct Unsupported;

type Parsed<T> = Result<T, Unsupported>;

struct Parser<'a> {
    text: &'a [char],
    pos: usize,
    groups: usize,
    fold: bool,
    dot_all: bool,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.text.get(self.pos).copied()
    }

    fn next(&mut self) -> Parsed<char> {
        let c = self.peek().ok_or(Unsupported)?;
        self.pos += 1;
        Ok(c)
    }

    fn eat(&mut self, expected: &str) -> bool {
        let n = expected.chars().count();
        let found =
            self.text.len() >= self.pos + n && expected.chars().eq(self.text[self.pos..self.pos + n].iter().copied());
        if found {
            self.pos += n;
        }
        found
    }

    fn until(&mut self, end: char) -> Parsed<String> {
        let mut out = String::new();
        loop {
            match self.next()? {
                c if c == end => return Ok(out),
                c => out.push(c),
            }
        }
    }

    /// Alternatives jusqu'à la parenthèse fermante, ou jusqu'au bout.
    fn alternatives(&mut self) -> Parsed<Vec<Vec<Node>>> {
        let (fold, dot_all) = (self.fold, self.dot_all);
        let mut all = vec![Vec::new()];
        while let Some(c) = self.peek() {
            match c {
                ')' => break,
                '|' => {
                    self.pos += 1;
                    all.push(Vec::new());
                }
                _ => {
                    if let Some(node) = self.item()? {
                        let node = self.repeated(node)?;
                        all.last_mut().expect("une alternative").push(node);
                    }
                }
            }
        }
        (self.fold, self.dot_all) = (fold, dot_all);
        Ok(all)
    }

    fn repeated(&mut self, mut node: Node) -> Parsed<Node> {
        while let Some((kind, min, max)) = self.quantifier() {
            node = Node::Repeat { kind, min, max, body: Box::new(node) };
        }
        Ok(node)
    }

    fn quantifier(&mut self) -> Option<(Kind, usize, usize)> {
        let (min, max) = match self.peek()? {
            '?' => (0, 1),
            '*' => (0, usize::MAX),
            '+' => (1, usize::MAX),
            '{' => return self.interval(),
            _ => return None,
        };
        self.pos += 1;
        let kind = if self.eat("+") {
            Kind::Possessive
        } else if self.eat("?") {
            Kind::Lazy
        } else {
            Kind::Greedy
        };
        Some((kind, min, max))
    }

    /// `{n}`, `{n,}`, `{n,m}` ou `{,m}`. Autrement, l'accolade est un caractère ordinaire.
    fn interval(&mut self) -> Option<(Kind, usize, usize)> {
        let close = self.text[self.pos..].iter().position(|c| *c == '}')? + self.pos;
        let inner: String = self.text[self.pos + 1..close].iter().collect();
        let (low, high) = match inner.split_once(',') {
            Some((low, high)) => (low, Some(high)),
            None => (inner.as_str(), None),
        };
        let digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
        if !digits(low) || !digits(high.unwrap_or("")) || (low.is_empty() && high.unwrap_or("").is_empty()) {
            return None;
        }
        self.pos = close + 1;
        let min = low.parse().unwrap_or(0);
        let max = match high {
            None => min,
            Some("") => usize::MAX,
            Some(high) => high.parse().ok()?,
        };
        if min > max {
            return Some((Kind::Possessive, max, min));
        }
        Some((if self.eat("?") { Kind::Lazy } else { Kind::Greedy }, min, max))
    }

    fn set(&self, class: Class) -> Node {
        Node::Set(Rc::new(Set::new(class, self.fold)))
    }

    /// Élément suivant. `None` pour ce qui ne correspond à aucun texte : options et commentaires.
    fn item(&mut self) -> Parsed<Option<Node>> {
        Ok(Some(match self.next()? {
            '\\' => self.escape()?,
            '(' => return self.group(),
            '[' => {
                let class = self.class()?;
                self.set(class)
            }
            '.' if self.dot_all => self.set(Class::Union(Vec::new(), true)),
            '.' => self.set(Class::Union(vec![Class::Char('\n')], true)),
            '^' => Node::Start,
            '$' => Node::EndOrNewline,
            c => Node::Char(c, self.fold),
        }))
    }

    fn group(&mut self) -> Parsed<Option<Node>> {
        if self.eat("?#") {
            self.until(')')?;
            return Ok(None);
        }
        let outer = (self.fold, self.dot_all);
        let node = if !self.eat("?") {
            if self.peek() == Some('*') {
                return Err(Unsupported);
            }
            self.groups += 1;
            let number = self.groups;
            Node::Capture { number, name: None, alternatives: Rc::new(self.alternatives()?) }
        } else if self.eat(":") {
            Node::Group { atomic: false, alternatives: self.alternatives()? }
        } else if self.eat(">") {
            Node::Group { atomic: true, alternatives: self.alternatives()? }
        } else if self.eat("=") {
            Node::Look { behind: false, negated: false, alternatives: self.alternatives()? }
        } else if self.eat("!") {
            Node::Look { behind: false, negated: true, alternatives: self.alternatives()? }
        } else if self.eat("<=") {
            Node::Look { behind: true, negated: false, alternatives: self.alternatives()? }
        } else if self.eat("<!") {
            Node::Look { behind: true, negated: true, alternatives: self.alternatives()? }
        } else if self.eat("~") {
            let body = Node::Look { behind: false, negated: true, alternatives: self.alternatives()? };
            let any = Node::Set(Rc::new(Set::new(Class::Union(Vec::new(), true), false)));
            let step = Node::Group { atomic: false, alternatives: vec![vec![body, any]] };
            Node::Repeat { kind: Kind::Greedy, min: 0, max: usize::MAX, body: Box::new(step) }
        } else if self.eat("<") {
            let name = self.until('>')?;
            self.groups += 1;
            let number = self.groups;
            Node::Capture { number, name: Some(name.into()), alternatives: Rc::new(self.alternatives()?) }
        } else {
            let mut on = true;
            loop {
                match self.next()? {
                    '-' => on = false,
                    'i' => self.fold = on,
                    'm' => self.dot_all = on,
                    // Jusqu'à la fin du groupe en cours, alternatives suivantes comprises.
                    ')' => return Ok(None),
                    ':' => break,
                    _ => return Err(Unsupported),
                }
            }
            Node::Group { atomic: false, alternatives: self.alternatives()? }
        };
        (self.fold, self.dot_all) = outer;
        if self.next()? != ')' {
            return Err(Unsupported);
        }
        Ok(Some(node))
    }

    fn escape(&mut self) -> Parsed<Node> {
        let c = self.next()?;
        Ok(match c {
            'A' => Node::Start,
            'z' => Node::End,
            'Z' => Node::EndOrNewline,
            'b' => Node::Word(false),
            'B' => Node::Word(true),
            'G' => Node::Search,
            'N' => self.set(Class::Union(vec![Class::Char('\n')], true)),
            'O' => self.set(Class::Union(Vec::new(), true)),
            'R' => {
                let newline = |c| Node::Char(c, false);
                let others = "\n\u{b}\u{c}\u{85}\u{2028}\u{2029}".chars().map(Class::Char).collect();
                let rn = Node::Repeat { kind: Kind::Greedy, min: 0, max: 1, body: Box::new(newline('\n')) };
                Node::Group {
                    atomic: true,
                    alternatives: vec![vec![newline('\r'), rn], vec![self.set(Class::Union(others, false))]],
                }
            }
            'K' | 'X' | 'y' | 'Y' => return Err(Unsupported),
            'k' if matches!(self.peek(), Some('<' | '\'')) => Node::Back(self.target()?, self.fold),
            'g' if matches!(self.peek(), Some('<' | '\'')) => Node::Call(self.target()?),
            '1'..='9' => {
                let start = self.pos - 1;
                while self.pos - start < 3 && self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.pos += 1;
                }
                let digits: String = self.text[start..self.pos].iter().collect();
                let number = digits.parse().map_err(|_| Unsupported)?;
                // Deux chiffres et plus ne désignent un groupe que s'il existe.
                if digits.len() > 1 && number > count_groups(self.text) {
                    self.pos = start;
                    let c = self.octal();
                    return Ok(Node::Char(c, self.fold));
                }
                Node::Back(Target::Number(number), self.fold)
            }
            _ => match self.class_escape(c)? {
                Class::Char(c) => Node::Char(c, self.fold),
                class => self.set(class),
            },
        })
    }

    fn target(&mut self) -> Parsed<Target> {
        let close = if self.next()? == '<' { '>' } else { '\'' };
        let name = self.until(close)?;
        let relative = |n: usize| (self.groups + 1).checked_sub(n).ok_or(Unsupported);
        Ok(match name.strip_prefix('-').map(str::parse) {
            Some(Ok(n)) => Target::Number(relative(n)?),
            _ => name.parse().map(Target::Number).unwrap_or_else(|_| Target::Name(name.into())),
        })
    }

    fn octal(&mut self) -> char {
        let mut value = 0;
        let start = self.pos;
        while self.pos - start < 3 {
            match self.peek().and_then(|c| c.to_digit(8)) {
                Some(d) if value * 8 + d < 128 => value = value * 8 + d,
                _ => break,
            }
            self.pos += 1;
        }
        if self.pos == start {
            self.pos += 1;
            return self.text[start];
        }
        char::from_u32(value).unwrap_or('\0')
    }

    fn hex(&mut self, most: usize) -> Parsed<char> {
        let mut value = 0;
        let start = self.pos;
        while self.pos - start < most {
            let Some(d) = self.peek().and_then(|c| c.to_digit(16)) else { break };
            value = value * 16 + d;
            self.pos += 1;
        }
        if self.pos == start && most == 4 {
            return Err(Unsupported);
        }
        // Une moitié de paire UTF-16 ne se trouve jamais dans un texte Rust.
        Ok(char::from_u32(value).unwrap_or('\u{FFFF}'))
    }

    /// Échappements valables aussi entre crochets. `c` suit la barre oblique.
    fn class_escape(&mut self, c: char) -> Parsed<Class> {
        Ok(match c {
            'd' | 'D' => Class::Property(Property::Digit, c == 'D'),
            'h' | 'H' => Class::Property(Property::Hex, c == 'H'),
            's' | 'S' => Class::Property(Property::Space, c == 'S'),
            'w' | 'W' => Class::Property(Property::Word, c == 'W'),
            'p' | 'P' if self.peek() == Some('{') => {
                self.pos += 1;
                let caret = self.eat("^");
                let name = self.until('}')?;
                Class::Property(Property::parse(&name).ok_or(Unsupported)?, caret != (c == 'P'))
            }
            'a' => Class::Char('\u{7}'),
            'b' => Class::Char('\u{8}'),
            'e' => Class::Char('\u{1b}'),
            'f' => Class::Char('\u{c}'),
            'n' => Class::Char('\n'),
            'r' => Class::Char('\r'),
            't' => Class::Char('\t'),
            'v' => Class::Char('\u{b}'),
            'x' if self.eat("{") => {
                let c = self.hex(8)?;
                self.until('}')?;
                Class::Char(c)
            }
            'x' => Class::Char(self.hex(2)?),
            'u' => Class::Char(self.hex(4)?),
            'c' => Class::Char((self.next()?.to_ascii_uppercase() as u8).saturating_sub(64) as char),
            '0'..='9' => {
                self.pos -= 1;
                Class::Char(self.octal())
            }
            c => Class::Char(c),
        })
    }

    /// Contenu d'une classe, le crochet ouvrant étant déjà lu.
    fn class(&mut self) -> Parsed<Class> {
        let negated = self.eat("^");
        let mut parts = vec![Vec::new()];
        let mut first = true;
        loop {
            let c = self.next()?;
            let last = parts.last_mut().expect("une partie");
            let item = match c {
                ']' if !first => break,
                '[' if self.peek() == Some(':') => match self.posix()? {
                    Some(class) => class,
                    None => self.class()?,
                },
                '[' => self.class()?,
                '&' if self.eat("&") => {
                    parts.push(Vec::new());
                    continue;
                }
                '-' => {
                    let ends = self.peek() == Some(']')
                        || (self.peek() == Some('&') && self.text.get(self.pos + 1) == Some(&'&'));
                    match last.last() {
                        Some(Class::Char(low)) if !ends && self.peek() != Some('[') => {
                            let low = *low;
                            let high = match self.next()? {
                                '\\' => {
                                    let c = self.next()?;
                                    self.class_escape(c)?
                                }
                                c => Class::Char(c),
                            };
                            let Class::Char(high) = high else { return Err(Unsupported) };
                            last.pop();
                            Class::Range(low, high)
                        }
                        _ => Class::Char('-'),
                    }
                }
                '\\' => {
                    let c = self.next()?;
                    self.class_escape(c)?
                }
                c => Class::Char(c),
            };
            last.push(item);
            first = false;
        }
        if parts.len() == 1 {
            return Ok(Class::Union(parts.remove(0), negated));
        }
        Ok(Class::Intersection(parts.into_iter().map(|part| Class::Union(part, false)).collect(), negated))
    }

    /// `[:alpha:]`, le crochet ouvrant étant déjà lu.
    fn posix(&mut self) -> Parsed<Option<Class>> {
        let start = self.pos;
        self.pos += 1;
        let negated = self.eat("^");
        let mut name = String::new();
        while let Some(c) = self.peek().filter(char::is_ascii_lowercase) {
            name.push(c);
            self.pos += 1;
        }
        if !self.eat(":]") {
            self.pos = start;
            return Ok(None);
        }
        Ok(Some(Class::Property(Property::parse(&name).ok_or(Unsupported)?, negated)))
    }
}

/// Nombre de groupes capturants d'une expression.
fn count_groups(text: &[char]) -> usize {
    let (mut count, mut depth, mut i) = (0, 0, 0);
    while i < text.len() {
        match text[i] {
            '\\' => i += 1,
            '[' => depth += 1,
            ']' if depth > 0 => depth -= 1,
            '(' if depth == 0 => {
                let rest = &text[i + 1..];
                let named = rest.starts_with(&['?', '<']) && !matches!(rest.get(2), Some('=' | '!'));
                count += usize::from(named || rest.first() != Some(&'?'));
            }
            _ => {}
        }
        i += 1;
    }
    count
}

// ---------------------------------------------------------------- \G

/// `\G` placés au début de toutes les alternatives : la recherche n'essaie alors qu'une position.
fn leading_search(nodes: &[Node]) -> bool {
    let lone = |node: &Node| matches!(node, Node::Look { negated: false, alternatives, .. } if matches!(alternatives.as_slice(), [only] if matches!(only.as_slice(), [Node::Search])));
    let zero =
        |node: &Node| matches!(node, Node::Start | Node::End | Node::EndOrNewline | Node::Word(_) | Node::Look { .. });
    match nodes.iter().find(|node| matches!(node, Node::Search) || lone(node) || !zero(node)) {
        Some(Node::Search) => true,
        Some(node) if lone(node) => true,
        Some(Node::Group { alternatives, .. }) => alternatives.iter().all(|a| leading_search(a)),
        Some(Node::Capture { alternatives, .. }) => alternatives.iter().all(|a| leading_search(a)),
        _ => false,
    }
}

/// Retire les `\G` que `leading_search` a reconnus.
fn strip_leading(nodes: &mut Vec<Node>) {
    let lone = |node: &Node| matches!(node, Node::Look { negated: false, alternatives, .. } if matches!(alternatives.as_slice(), [only] if matches!(only.as_slice(), [Node::Search])));
    let zero =
        |node: &Node| matches!(node, Node::Start | Node::End | Node::EndOrNewline | Node::Word(_) | Node::Look { .. });
    let Some(i) = nodes.iter().position(|node| matches!(node, Node::Search) || lone(node) || !zero(node)) else {
        return;
    };
    match &mut nodes[i] {
        Node::Group { alternatives, .. } => alternatives.iter_mut().for_each(strip_leading),
        Node::Capture { alternatives, .. } => Rc::make_mut(alternatives).iter_mut().for_each(strip_leading),
        _ => {
            nodes.remove(i);
        }
    }
}

fn always_moves(node: &Node) -> bool {
    match node {
        Node::Char(..) | Node::Set(_) => true,
        Node::Repeat { min, body, .. } => *min > 0 && matches!(**body, Node::Char(..) | Node::Set(_)),
        _ => false,
    }
}

/// Remplace les `\G` restants par le début du texte, que la recherche fera commencer à sa position.
fn clip(alternatives: &mut [Vec<Node>], clipped: &mut bool) {
    for nodes in alternatives {
        for i in 0..nodes.len() {
            if matches!(nodes[i], Node::Search) {
                nodes[i] = if i > 0 && always_moves(&nodes[i - 1]) {
                    Node::Fail
                } else {
                    *clipped = true;
                    Node::Start
                };
                continue;
            }
            let mut node = &mut nodes[i];
            while let Node::Repeat { body, .. } = node {
                node = body;
            }
            match node {
                Node::Group { alternatives, .. } | Node::Look { alternatives, .. } => clip(alternatives, clipped),
                Node::Capture { alternatives, .. } => clip(Rc::make_mut(alternatives).as_mut_slice(), clipped),
                _ => {}
            }
        }
    }
}

// ---------------------------------------------------------------- réécriture

/// Expression réécrite : plus d'appel de groupe, et des groupes désignés par leur emplacement.
#[derive(Debug)]
enum Plain {
    Char(char, bool),
    Set(Rc<Set>),
    Start,
    End,
    EndOrNewline,
    Word(bool),
    Fail,
    Any { atomic: bool, alternatives: Vec<Vec<Plain>> },
    Capture(usize, Vec<Vec<Plain>>),
    Look { behind: bool, negated: bool, alternatives: Vec<Vec<Plain>> },
    Repeat { kind: Kind, min: usize, max: usize, body: Box<Plain> },
    Back(Vec<usize>, bool),
}

#[derive(Clone, Copy)]
struct Reached {
    number: usize,
    slot: usize,
}

struct Rewriter {
    captures: HashMap<usize, Rc<Vec<Vec<Node>>>>,
    names: HashMap<Rc<str>, usize>,
    /// Emplacement du groupe d'origine, s'il est déjà écrit.
    written: HashMap<usize, usize>,
    /// Groupes dont l'écriture est en cours, avec leur profondeur d'imbrication.
    open: Vec<(usize, usize)>,
    /// Groupes déjà passés sur le chemin actuel.
    visible: Vec<Reached>,
    /// Dernier groupe écrit pour chaque référence possible.
    latest: Vec<(Option<Rc<str>>, Reached)>,
    slots: usize,
    transfers: Vec<(usize, usize)>,
    copying: bool,
    /// Dans un niveau d'imbrication supplémentaire, les groupes ne sont plus rapportés.
    nested: usize,
}

impl Rewriter {
    fn collect(&mut self, alternatives: &[Vec<Node>]) {
        for node in alternatives.iter().flatten() {
            let mut node = node;
            while let Node::Repeat { body, .. } = node {
                node = body;
            }
            match node {
                Node::Capture { number, name, alternatives } => {
                    self.captures.insert(*number, alternatives.clone());
                    if let Some(name) = name {
                        self.names.entry(name.clone()).or_insert(*number);
                    }
                    self.collect(alternatives);
                }
                Node::Group { alternatives, .. } | Node::Look { alternatives, .. } => self.collect(alternatives),
                _ => {}
            }
        }
    }

    fn alternatives(&mut self, all: &[Vec<Node>]) -> Parsed<Vec<Vec<Plain>>> {
        let mark = self.visible.len();
        let mut passed = Vec::new();
        let mut out = Vec::with_capacity(all.len());
        for nodes in all {
            out.push(nodes.iter().map(|node| self.node(node)).collect::<Parsed<Vec<_>>>()?);
            passed.extend(self.visible.drain(mark..));
        }
        self.visible.extend(passed);
        Ok(out)
    }

    fn capture(&mut self, number: usize, name: Option<&Rc<str>>, all: &[Vec<Node>], copied: bool) -> Parsed<Plain> {
        self.slots += 1;
        let slot = self.slots;
        if copied {
            if self.nested == 0
                && let Some(origin) = self.written.get(&number)
            {
                self.transfers.push((slot, *origin));
            }
        } else {
            self.written.insert(number, slot);
        }
        let reached = Reached { number, slot };
        // Une référence vise la dernière version d'un groupe, pas toutes ses copies.
        self.latest.retain(|(_, old)| old.number != number);
        self.latest.push((name.cloned(), reached));
        self.open.push((number, 1));
        let body = self.alternatives(all);
        self.open.pop();
        self.visible.push(reached);
        Ok(Plain::Capture(slot, body?))
    }

    fn node(&mut self, node: &Node) -> Parsed<Plain> {
        Ok(match node {
            Node::Char(c, fold) => Plain::Char(*c, *fold && other_case(*c) != *c),
            Node::Set(set) => Plain::Set(set.clone()),
            Node::Start => Plain::Start,
            Node::End => Plain::End,
            Node::EndOrNewline => Plain::EndOrNewline,
            Node::Word(negated) => Plain::Word(*negated),
            Node::Search | Node::Fail => Plain::Fail,
            Node::Group { atomic, alternatives } => {
                Plain::Any { atomic: *atomic, alternatives: self.alternatives(alternatives)? }
            }
            Node::Look { behind, negated, alternatives } => {
                Plain::Look { behind: *behind, negated: *negated, alternatives: self.alternatives(alternatives)? }
            }
            Node::Repeat { kind, min, max, body } => {
                Plain::Repeat { kind: *kind, min: *min, max: *max, body: Box::new(self.node(body)?) }
            }
            Node::Capture { number, name, alternatives } => {
                self.capture(*number, name.as_ref(), alternatives, self.copying)?
            }
            Node::Back(target, fold) => {
                if let Target::Number(n) = target
                    && !self.captures.contains_key(n)
                {
                    // Groupe inexistant : comme en JavaScript, la référence ne demande rien.
                    return Ok(Plain::Any { atomic: false, alternatives: vec![Vec::new()] });
                }
                let wanted = |name: &Option<Rc<str>>, reached: &Reached| match target {
                    Target::Number(n) => reached.number == *n,
                    Target::Name(wanted) => name.as_ref() == Some(wanted),
                };
                let slots: Vec<usize> = self
                    .latest
                    .iter()
                    .rev()
                    .filter(|(name, reached)| {
                        wanted(name, reached) && self.visible.iter().any(|v| v.slot == reached.slot)
                    })
                    .map(|(_, reached)| reached.slot)
                    .collect();
                if slots.is_empty() { Plain::Fail } else { Plain::Back(slots, *fold) }
            }
            Node::Call(target) => {
                let number = match target {
                    Target::Number(n) => *n,
                    Target::Name(name) => *self.names.get(name).ok_or(Unsupported)?,
                };
                let body = self.captures.get(&number).cloned().ok_or(Unsupported)?;
                let copying = std::mem::replace(&mut self.copying, true);
                let depth = self.open.iter().rev().find(|(n, _)| *n == number).map(|(_, depth)| *depth);
                let out = match depth {
                    Some(RECURSION_LIMIT) => Plain::Fail,
                    Some(depth) => {
                        self.open.push((number, depth + 1));
                        self.nested += 1;
                        let alternatives = self.alternatives(&body);
                        self.nested -= 1;
                        self.open.pop();
                        Plain::Any { atomic: false, alternatives: alternatives? }
                    }
                    None => {
                        let name = self.names.iter().find(|(_, n)| **n == number).map(|(name, _)| name.clone());
                        self.capture(number, name.as_ref(), &body, true)?
                    }
                };
                self.copying = copying;
                out
            }
        })
    }
}

impl Plain {
    /// Longueurs possibles du texte reconnu.
    fn width(&self) -> (usize, usize) {
        match self {
            Self::Char(..) | Self::Set(_) => (1, 1),
            Self::Any { alternatives, .. } | Self::Capture(_, alternatives) => widths(alternatives),
            Self::Repeat { min, max, body, .. } => {
                let (low, high) = body.width();
                (low.saturating_mul(*min), if high == 0 { 0 } else { high.saturating_mul(*max) })
            }
            Self::Back(..) => (0, usize::MAX),
            _ => (0, 0),
        }
    }

    fn slots(&self, out: &mut Option<(usize, usize)>) {
        match self {
            Self::Capture(slot, alternatives) => {
                let (low, high) = out.unwrap_or((*slot, *slot));
                *out = Some((low.min(*slot), high.max(*slot)));
                alternatives.iter().flatten().for_each(|n| n.slots(out));
            }
            Self::Any { alternatives, .. } | Self::Look { alternatives, .. } => {
                alternatives.iter().flatten().for_each(|n| n.slots(out))
            }
            Self::Repeat { body, .. } => body.slots(out),
            _ => {}
        }
    }
}

fn widths(alternatives: &[Vec<Plain>]) -> (usize, usize) {
    alternatives
        .iter()
        .map(|nodes| {
            nodes
                .iter()
                .map(Plain::width)
                .fold((0usize, 0usize), |a, b| (a.0.saturating_add(b.0), a.1.saturating_add(b.1)))
        })
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        .unwrap_or((0, 0))
}

// ---------------------------------------------------------------- premiers caractères

/// Caractères par lesquels un texte reconnu peut commencer.
#[derive(Clone, Copy)]
struct First {
    ascii: u128,
    others: bool,
    /// Le texte reconnu peut être vide : n'importe quel caractère peut suivre.
    empty: bool,
}

impl First {
    const ANY: Self = Self { ascii: u128::MAX, others: true, empty: true };
    const NONE: Self = Self { ascii: 0, others: false, empty: false };
    const NOTHING: Self = Self { ascii: 0, others: false, empty: true };

    fn or(self, other: Self) -> Self {
        Self { ascii: self.ascii | other.ascii, others: self.others || other.others, empty: self.empty || other.empty }
    }

    fn of(node: &Plain) -> Self {
        match node {
            Plain::Char(c, fold) => {
                let mut out = Self::NONE;
                for c in [*c, if *fold { other_case(*c) } else { *c }] {
                    if c.is_ascii() { out.ascii |= 1 << c as u32 } else { out.others = true }
                }
                out
            }
            Plain::Set(set) => Self { ascii: set.ascii, others: true, empty: false },
            Plain::Fail => Self::NONE,
            Plain::Any { alternatives, .. } | Plain::Capture(_, alternatives) => Self::of_all(alternatives),
            Plain::Repeat { min, body, .. } => {
                let mut out = Self::of(body);
                out.empty |= *min == 0;
                out
            }
            Plain::Back(..) => Self::ANY,
            _ => Self::NOTHING,
        }
    }

    fn of_all(alternatives: &[Vec<Plain>]) -> Self {
        alternatives.iter().fold(Self::NONE, |all, nodes| {
            let mut out = Self::NOTHING;
            // Une avance positive en tête restreint aussi le premier caractère.
            let mut limit: Option<Self> = None;
            for node in nodes {
                if let Plain::Look { behind: false, negated: false, alternatives } = node {
                    let ahead = Self::of_all(alternatives);
                    if !ahead.empty && limit.is_none() && out.ascii == 0 && !out.others {
                        limit = Some(ahead);
                    }
                    continue;
                }
                let next = Self::of(node);
                out = Self { empty: next.empty, ..out.or(next) };
                if !next.empty {
                    break;
                }
            }
            if let Some(limit) = limit {
                out = if out.empty {
                    limit
                } else {
                    Self { ascii: out.ascii & limit.ascii, others: out.others && limit.others, empty: false }
                };
            }
            all.or(out)
        })
    }

    fn accepts(&self, c: char) -> bool {
        if c.is_ascii() { self.ascii >> (c as u32) & 1 == 1 } else { self.others }
    }
}

// ---------------------------------------------------------------- programme

#[derive(Debug)]
enum Op {
    Char(char),
    CharFold(char),
    Set(Rc<Set>),
    Start,
    End,
    EndOrNewline,
    Word(bool),
    Fail,
    /// Essaie la première adresse, puis la seconde.
    Split(usize, usize),
    Jump(usize),
    Save(usize),
    Clear(usize, usize),
    Back(Rc<[usize]>, bool),
    /// Le corps suit, jusqu'à `Accept`. La suite est à `end`.
    Look {
        behind: Option<(usize, usize)>,
        negated: bool,
        end: usize,
    },
    Atomic {
        end: usize,
    },
    Accept,
    Mark(usize),
    /// Échoue si rien n'a été lu depuis `Mark`.
    Moved(usize),
    /// Répétition d'un seul caractère.
    Run {
        one: One,
        min: usize,
        max: usize,
        kind: Kind,
    },
}

#[derive(Debug)]
enum One {
    Char(char),
    Fold(char),
    Set(Rc<Set>),
}

impl One {
    #[inline]
    fn has(&self, c: char) -> bool {
        match self {
            Self::Char(x) => *x == c,
            Self::Fold(x) => same_letter(c, *x),
            Self::Set(set) => set.has(c),
        }
    }
}

#[derive(Default)]
struct Writer {
    ops: Vec<Op>,
    marks: usize,
}

impl Writer {
    fn alternatives(&mut self, all: &[Vec<Plain>]) {
        let mut jumps = Vec::new();
        for (i, nodes) in all.iter().enumerate() {
            let split = (i + 1 < all.len()).then(|| self.push(Op::Fail));
            nodes.iter().for_each(|node| self.node(node));
            if let Some(split) = split {
                jumps.push(self.push(Op::Fail));
                self.ops[split] = Op::Split(split + 1, self.ops.len());
            }
        }
        for jump in jumps {
            self.ops[jump] = Op::Jump(self.ops.len());
        }
    }

    fn push(&mut self, op: Op) -> usize {
        self.ops.push(op);
        self.ops.len() - 1
    }

    fn node(&mut self, node: &Plain) {
        match node {
            Plain::Char(c, false) => drop(self.push(Op::Char(*c))),
            Plain::Char(c, true) => drop(self.push(Op::CharFold(*c))),
            Plain::Set(set) => drop(self.push(Op::Set(set.clone()))),
            Plain::Start => drop(self.push(Op::Start)),
            Plain::End => drop(self.push(Op::End)),
            Plain::EndOrNewline => drop(self.push(Op::EndOrNewline)),
            Plain::Word(negated) => drop(self.push(Op::Word(*negated))),
            Plain::Fail => drop(self.push(Op::Fail)),
            Plain::Back(slots, fold) => drop(self.push(Op::Back(slots.as_slice().into(), *fold))),
            Plain::Any { atomic: false, alternatives } => self.alternatives(alternatives),
            Plain::Any { atomic: true, alternatives } => self.atomic(|w| w.alternatives(alternatives)),
            Plain::Capture(slot, alternatives) => {
                self.push(Op::Save(slot * 2));
                self.alternatives(alternatives);
                self.push(Op::Save(slot * 2 + 1));
            }
            Plain::Look { behind, negated, alternatives } => {
                let at = self.push(Op::Fail);
                self.alternatives(alternatives);
                self.push(Op::Accept);
                let behind = behind.then(|| widths(alternatives));
                self.ops[at] = Op::Look { behind, negated: *negated, end: self.ops.len() };
            }
            Plain::Repeat { kind, min, max, body } => self.repeat(*kind, *min, *max, body),
        }
    }

    fn atomic(&mut self, body: impl FnOnce(&mut Self)) {
        let at = self.push(Op::Fail);
        body(self);
        self.push(Op::Accept);
        self.ops[at] = Op::Atomic { end: self.ops.len() };
    }

    fn repeat(&mut self, kind: Kind, min: usize, max: usize, body: &Plain) {
        let one = match body {
            Plain::Char(c, false) => Some(One::Char(*c)),
            Plain::Char(c, true) => Some(One::Fold(*c)),
            Plain::Set(set) => Some(One::Set(set.clone())),
            _ => None,
        };
        if let Some(one) = one {
            self.push(Op::Run { one, min, max, kind });
            return;
        }
        if kind == Kind::Possessive {
            return self.atomic(|w| w.repeat(Kind::Greedy, min, max, body));
        }
        let mut slots = None;
        body.slots(&mut slots);
        let once = |w: &mut Self| {
            if let Some((low, high)) = slots {
                w.push(Op::Clear(low, high));
            }
            w.node(body);
        };
        let can_be_empty = body.width().0 == 0;
        // Un tour facultatif qui ne lit rien est refusé, comme en JavaScript.
        let optional = |w: &mut Self| {
            let mark = can_be_empty.then(|| {
                w.marks += 1;
                w.push(Op::Mark(w.marks - 1));
                w.marks - 1
            });
            once(w);
            if let Some(mark) = mark {
                w.push(Op::Moved(mark));
            }
        };
        (0..min).for_each(|_| once(self));
        let split = |w: &mut Self, at: usize, out: usize| {
            w.ops[at] = if kind == Kind::Lazy { Op::Split(out, at + 1) } else { Op::Split(at + 1, out) };
        };
        if max == usize::MAX {
            let at = self.push(Op::Fail);
            optional(self);
            self.push(Op::Jump(at));
            let out = self.ops.len();
            split(self, at, out);
            return;
        }
        let splits: Vec<usize> = (min..max)
            .map(|_| {
                let at = self.push(Op::Fail);
                optional(self);
                at
            })
            .collect();
        let out = self.ops.len();
        splits.into_iter().for_each(|at| split(self, at, out));
    }
}

// ---------------------------------------------------------------- exécution

enum Undo {
    Branch {
        op: usize,
        pos: usize,
    },
    /// Répétition d'un caractère : positions encore possibles pour la suite.
    Shorter {
        op: usize,
        least: usize,
        pos: usize,
    },
    Longer {
        run: usize,
        pos: usize,
        left: usize,
    },
    Slot {
        slot: usize,
        old: usize,
    },
    Mark {
        mark: usize,
        old: usize,
    },
}

#[derive(Default)]
struct Memory {
    undo: Vec<Undo>,
    slots: Vec<usize>,
    marks: Vec<usize>,
}

thread_local! {
    static MEMORY: RefCell<Memory> = RefCell::default();
}

struct Machine<'a> {
    ops: &'a [Op],
    text: &'a [char],
    /// Début visible du texte.
    low: usize,
    memory: &'a mut Memory,
    steps: &'a Cell<usize>,
}

impl Machine<'_> {
    fn is_word(&self, pos: usize) -> bool {
        self.text[pos].is_ascii_alphanumeric() || self.text[pos] == '_'
    }

    fn boundary(&self, pos: usize) -> bool {
        (pos > self.low && self.is_word(pos - 1)) != (pos < self.text.len() && self.is_word(pos))
    }

    fn save(&mut self, slot: usize, value: usize) {
        let old = std::mem::replace(&mut self.memory.slots[slot], value);
        if old != value {
            self.memory.undo.push(Undo::Slot { slot, old });
        }
    }

    /// Annule tout ce qui a été fait depuis `base`.
    fn rewind(&mut self, base: usize) {
        while self.memory.undo.len() > base {
            match self.memory.undo.pop() {
                Some(Undo::Slot { slot, old }) => self.memory.slots[slot] = old,
                Some(Undo::Mark { mark, old }) => self.memory.marks[mark] = old,
                _ => {}
            }
        }
    }

    /// Oublie les autres chemins possibles depuis `base`, en gardant ce qu'il faut pour annuler les groupes.
    fn commit(&mut self, base: usize) {
        let mut keep = base;
        for i in base..self.memory.undo.len() {
            if matches!(self.memory.undo[i], Undo::Slot { .. } | Undo::Mark { .. }) {
                self.memory.undo.swap(keep, i);
                keep += 1;
            }
        }
        self.memory.undo.truncate(keep);
    }

    /// Reprend au dernier choix possible.
    fn back(&mut self, base: usize) -> Option<(usize, usize)> {
        while self.memory.undo.len() > base {
            match self.memory.undo.pop()? {
                Undo::Slot { slot, old } => self.memory.slots[slot] = old,
                Undo::Mark { mark, old } => self.memory.marks[mark] = old,
                Undo::Branch { op, pos } => return Some((op, pos)),
                Undo::Shorter { op, least, pos } => {
                    if pos > least {
                        self.memory.undo.push(Undo::Shorter { op, least, pos: pos - 1 });
                    }
                    return Some((op, pos));
                }
                Undo::Longer { run, pos, left } => {
                    let Op::Run { one, .. } = &self.ops[run] else { unreachable!() };
                    if left > 0 && self.text.get(pos).is_some_and(|c| one.has(*c)) {
                        self.memory.undo.push(Undo::Longer { run, pos: pos + 1, left: left - 1 });
                        return Some((run + 1, pos + 1));
                    }
                }
            }
        }
        None
    }

    /// Exécute le programme depuis `op` jusqu'à `Accept`, qui doit tomber à `end` s'il est donné.
    fn run(&mut self, mut op: usize, mut pos: usize, end: Option<usize>) -> Option<usize> {
        let base = self.memory.undo.len();
        loop {
            let steps = self.steps.get();
            if steps == 0 {
                return None;
            }
            self.steps.set(steps - 1);
            let here = self.text.get(pos).copied();
            let ok = match &self.ops[op] {
                Op::Char(c) => {
                    here == Some(*c) && {
                        pos += 1;
                        true
                    }
                }
                Op::CharFold(c) => {
                    here.is_some_and(|here| same_letter(here, *c)) && {
                        pos += 1;
                        true
                    }
                }
                Op::Set(set) => {
                    here.is_some_and(|here| set.has(here)) && {
                        pos += 1;
                        true
                    }
                }
                Op::Start => pos == self.low,
                Op::End => here.is_none(),
                Op::EndOrNewline => here.is_none() || (here == Some('\n') && pos + 1 == self.text.len()),
                Op::Word(negated) => self.boundary(pos) != *negated,
                Op::Fail => false,
                Op::Split(first, second) => {
                    self.memory.undo.push(Undo::Branch { op: *second, pos });
                    op = *first;
                    continue;
                }
                Op::Jump(to) => {
                    op = *to;
                    continue;
                }
                Op::Save(slot) => {
                    self.save(*slot, pos);
                    true
                }
                Op::Clear(low, high) => {
                    for slot in low * 2..=high * 2 + 1 {
                        self.save(slot, UNSET);
                    }
                    true
                }
                Op::Back(slots, fold) => {
                    let (from, to) = (self.memory.slots[slots[0] * 2], self.memory.slots[slots[0] * 2 + 1]);
                    let (slots, fold) = (slots.clone(), *fold);
                    self.same(from, to, pos, fold)
                        .or_else(|| {
                            slots[1..].iter().find_map(|s| {
                                self.same(self.memory.slots[s * 2], self.memory.slots[s * 2 + 1], pos, fold)
                            })
                        })
                        .is_some_and(|next| {
                            pos = next;
                            true
                        })
                }
                Op::Mark(mark) => {
                    let old = std::mem::replace(&mut self.memory.marks[*mark], pos);
                    self.memory.undo.push(Undo::Mark { mark: *mark, old });
                    true
                }
                Op::Moved(mark) => self.memory.marks[*mark] != pos,
                Op::Atomic { end } => {
                    let end = *end;
                    let inner = self.memory.undo.len();
                    match self.run(op + 1, pos, None) {
                        Some(next) => {
                            self.commit(inner);
                            (op, pos) = (end, next);
                            continue;
                        }
                        None => false,
                    }
                }
                Op::Look { behind, negated, end } => {
                    let (behind, negated, end) = (*behind, *negated, *end);
                    let inner = self.memory.undo.len();
                    let found = match behind {
                        None => self.run(op + 1, pos, None).is_some(),
                        Some((least, most)) => {
                            let room = pos - self.low;
                            least <= room
                                && (least..=most.min(room))
                                    .any(|width| self.run(op + 1, pos - width, Some(pos)).is_some())
                        }
                    };
                    if found && !negated {
                        self.commit(inner);
                    } else {
                        self.rewind(inner);
                    }
                    if found != negated {
                        op = end;
                        continue;
                    }
                    false
                }
                Op::Run { one, min, max, kind } => {
                    let rest = &self.text[pos..];
                    let most = if *kind == Kind::Lazy { *min } else { *max };
                    let count = rest.iter().take(most).take_while(|c| one.has(**c)).count();
                    if count < *min {
                        false
                    } else {
                        let least = pos + min;
                        pos += count;
                        match kind {
                            Kind::Greedy if pos > least => {
                                self.memory.undo.push(Undo::Shorter { op: op + 1, least, pos: pos - 1 });
                            }
                            Kind::Lazy if max > min => {
                                self.memory.undo.push(Undo::Longer { run: op, pos, left: max - min });
                            }
                            _ => {}
                        }
                        true
                    }
                }
                Op::Accept => {
                    if end.is_none_or(|end| end == pos) {
                        return Some(pos);
                    }
                    false
                }
            };
            if ok {
                op += 1;
            } else {
                (op, pos) = self.back(base)?;
            }
        }
    }

    /// Position après une copie du texte `from..to`. Un groupe qui n'a pas servi vaut un texte vide.
    fn same(&self, from: usize, to: usize, pos: usize, fold: bool) -> Option<usize> {
        if from == UNSET || to == UNSET {
            return Some(pos);
        }
        let copy = self.text.get(pos..pos + (to - from))?;
        let equal = copy.iter().zip(&self.text[from..to]).all(|(a, b)| if fold { same_letter(*a, *b) } else { a == b });
        equal.then_some(pos + (to - from))
    }
}

// ---------------------------------------------------------------- expression

pub(crate) struct Regex {
    ops: Vec<Op>,
    slots: usize,
    marks: usize,
    /// Emplacement de chaque groupe, dans l'ordre où l'appelant les numérote.
    groups: Vec<usize>,
    transfers: Vec<(usize, usize)>,
    first: First,
    /// N'essaie que la position de départ de la recherche.
    sticky: bool,
    /// Le texte commence à la position de recherche.
    clipped: bool,
    /// Ne peut réussir qu'au début du texte.
    anchored: bool,
}

impl Regex {
    pub fn new(pattern: &str) -> Parsed<Self> {
        let text: Vec<char> = pattern.chars().collect();
        let mut parser = Parser { text: &text, pos: 0, groups: 0, fold: false, dot_all: false };
        let mut tree = parser.alternatives()?;
        if parser.pos != text.len() {
            return Err(Unsupported);
        }
        let groups = parser.groups;

        for nodes in &mut tree {
            if matches!(nodes.as_slice(), [Node::Search]) {
                nodes.clear();
            }
        }
        let leading: Vec<bool> = tree.iter().map(|nodes| leading_search(nodes)).collect();
        // Une alternative vidée à l'instant ne compte pas contre les autres.
        let counted = || tree.iter().zip(&leading);
        let sticky = counted().any(|(_, g)| *g) && counted().all(|(nodes, g)| *g || nodes.is_empty());
        if sticky {
            tree.iter_mut().filter(|nodes| !nodes.is_empty()).for_each(strip_leading);
        }
        let mut clipped = false;
        clip(&mut tree, &mut clipped);

        let mut rewriter = Rewriter {
            captures: HashMap::new(),
            names: HashMap::new(),
            written: HashMap::new(),
            open: Vec::new(),
            visible: Vec::new(),
            latest: Vec::new(),
            slots: 0,
            transfers: Vec::new(),
            copying: false,
            nested: 0,
        };
        rewriter.collect(&tree);
        let plain = rewriter.alternatives(&tree)?;
        let mut writer = Writer::default();
        writer.alternatives(&plain);
        writer.push(Op::Accept);
        Ok(Self {
            ops: writer.ops,
            slots: rewriter.slots + 1,
            marks: writer.marks,
            groups: (1..=groups).map(|n| rewriter.written.get(&n).copied().unwrap_or(0)).collect(),
            transfers: rewriter.transfers,
            first: First::of_all(&plain),
            sticky,
            clipped,
            anchored: plain.iter().all(|nodes| matches!(nodes.first(), Some(Plain::Start))),
        })
    }

    /// Vrai si le résultat dépend de la position de départ, et ne peut donc pas être réutilisé.
    pub fn depends_on_start(&self) -> bool {
        self.sticky || self.clipped
    }

    /// Premier texte reconnu à partir de `start`.
    pub fn find(&self, text: &[char], start: usize) -> Option<Captures> {
        MEMORY.with_borrow_mut(|memory| {
            let steps = Cell::new(STEP_LIMIT);
            let low = if self.clipped { start } else { 0 };
            let last = if self.sticky {
                start
            } else if self.anchored {
                low
            } else {
                text.len()
            };
            memory.marks.clear();
            memory.marks.resize(self.marks, UNSET);
            for pos in start..=last {
                if !self.first.empty && !text.get(pos).is_some_and(|c| self.first.accepts(*c)) {
                    continue;
                }
                memory.undo.clear();
                memory.slots.clear();
                memory.slots.resize(self.slots * 2, UNSET);
                let mut machine = Machine { ops: &self.ops, text, low, memory, steps: &steps };
                if let Some(end) = machine.run(0, pos, None) {
                    return Some(self.captures(&memory.slots, pos, end));
                }
            }
            None
        })
    }

    fn captures(&self, slots: &[usize], start: usize, end: usize) -> Captures {
        let read = |slot: usize| {
            let (from, to) = (slots[slot * 2], slots[slot * 2 + 1]);
            (from != UNSET && to != UNSET).then_some((from, to))
        };
        let mut out: Vec<_> = std::iter::once(Some((start, end)))
            .chain(self.groups.iter().map(|slot| if *slot == 0 { None } else { read(*slot) }))
            .collect();
        for (copy, origin) in &self.transfers {
            if let (Some(range), Some(n)) = (read(*copy), self.groups.iter().position(|slot| slot == origin)) {
                out[n + 1] = Some(range);
            }
        }
        out.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(pattern: &str, text: &str, start: usize) -> Option<Vec<Option<(usize, usize)>>> {
        let text: Vec<char> = text.chars().collect();
        Regex::new(pattern).expect(pattern).find(&text, start).map(|c| c.to_vec())
    }

    fn range(pattern: &str, text: &str) -> Option<(usize, usize)> {
        find(pattern, text, 0).and_then(|c| c[0])
    }

    #[test]
    fn repeats() {
        assert_eq!(range("a{2,3}", "aaaa"), Some((0, 3)));
        assert_eq!(range("a*?b", "aab"), Some((0, 3)));
        assert_eq!(range("a++a", "aaa"), None);
        assert_eq!(range("(?:a|ab)(?:c|bcd)", "abcd"), Some((0, 4)));
        assert_eq!(range("(?:a*)*b", "aaab"), Some((0, 4)));
        assert_eq!(find("(?:(a)|b)*", "ab", 0), Some(vec![Some((0, 2)), None]));
    }

    #[test]
    fn looks_around() {
        assert_eq!(range("(?<=a|bc)d", "bcd"), Some((2, 3)));
        assert_eq!(range("(?<!a)b", "abb"), Some((2, 3)));
        assert_eq!(range(r"\bfoo(?!\w)", "foobar foo"), Some((7, 10)));
    }

    #[test]
    fn classes() {
        assert_eq!(range(r"[[:alpha:]&&[^a]]+", "abc"), Some((1, 3)));
        assert_eq!(range("(?i)[A-C]+x", "abCX"), Some((0, 4)));
        assert_eq!(range(r"\p{L}+", "1été"), Some((1, 4)));
        assert_eq!(range("[]a]+", "]a"), Some((0, 2)));
    }

    #[test]
    fn references() {
        assert_eq!(range(r#"(["'])x\1"#, r#""x' 'x'"#), Some((4, 7)));
        assert_eq!(range(r"(?<p>\((?:[^()]|\g<p>)*\))", "a(b(c)d)"), Some((1, 8)));
        assert_eq!(find(r"(?<w>\w)-\g<w>", "a-b", 0), Some(vec![Some((0, 3)), Some((2, 3))]));
    }

    #[test]
    fn search_start() {
        assert_eq!(find(r"\Gb", "ab", 0), None);
        assert!(find(r"\Gb", "ab", 1).is_some());
        assert_eq!(find(r"(?<!\G)b", "ab", 1), None);
        assert_eq!(range(r"a$", "ba\n"), Some((1, 2)));
    }
}
