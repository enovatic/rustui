//! Découpe d'un texte par une grammaire TextMate, réécrite d'après vscode-textmate (MIT, Microsoft).

use crate::json::Json;
use crate::languages::Language;
use crate::regex::{Captures, Regex};
use crate::theme::{Palette, ScopePath, Style, starts_with_scope};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

type RuleId = usize;

// ---------------------------------------------------------------- expressions

/// Expression d'une règle, avant le choix de ses ancres.
struct Source {
    text: Rc<str>,
    /// Contient `\A` ou `\G`, que le moment de la recherche autorise ou non.
    anchored: bool,
    /// Contient `\1`, à remplacer par ce que le début de la règle a reconnu.
    references: bool,
    patterns: [OnceCell<Option<Rc<Pattern>>>; 4],
}

struct Pattern {
    regex: Regex,
    /// Dernière recherche : ligne, point de départ, résultat.
    last: RefCell<(u64, usize, Option<Captures>)>,
}

impl Pattern {
    fn find(&self, line: Line, start: usize) -> Option<Captures> {
        if self.regex.depends_on_start() {
            return self.regex.find(line.text, start);
        }
        let mut last = self.last.borrow_mut();
        let (id, from, found) = &*last;
        let reusable = *id == line.id && *from <= start && found.as_ref().is_none_or(|c| whole(c).0 >= start);
        if !reusable {
            *last = (line.id, start, self.regex.find(line.text, start));
        }
        last.2.clone()
    }
}

/// Étendue du texte reconnu.
fn whole(captures: &Captures) -> (usize, usize) {
    captures[0].expect("le groupe 0 existe toujours")
}

/// Découpe `text` autour des `\` suivis d'un caractère.
fn escapes(text: &str, mut each: impl FnMut(&mut String, char)) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some(next) => each(&mut out, next),
                None => out.push(c),
            },
            c => out.push(c),
        }
    }
    out
}

/// Remplace chaque `\1` de `text`. Comme l'original, ne regarde pas si la barre est elle-même échappée.
fn references(text: &str, mut value: impl FnMut(usize) -> String) -> Option<String> {
    let mut out = String::new();
    let mut rest = text;
    let mut found = false;
    while let Some(i) = rest.find('\\') {
        let digits = rest[i + 1..].bytes().take_while(u8::is_ascii_digit).count();
        out.push_str(&rest[..i]);
        if digits == 0 {
            out.push('\\');
        } else {
            found = true;
            out.push_str(&value(rest[i + 1..i + 1 + digits].parse().unwrap_or(usize::MAX)));
        }
        rest = &rest[i + 1 + digits..];
    }
    out.push_str(rest);
    found.then_some(out)
}

impl Source {
    fn new(text: &str) -> Rc<Self> {
        let mut anchored = false;
        let text = escapes(text, |out, c| match c {
            'z' => out.push_str("$(?!\\n)(?<!\\n)"),
            c => {
                anchored |= matches!(c, 'A' | 'G');
                out.extend(['\\', c]);
            }
        });
        let has_references = references(&text, |_| String::new()).is_some();
        Rc::new(Self { text: text.into(), anchored, references: has_references, patterns: Default::default() })
    }

    fn resolve(&self, line: &[char], captures: &Captures) -> Option<Rc<str>> {
        references(&self.text, |n| {
            let Some(Some((start, end))) = captures.get(n) else { return String::new() };
            let mut out = String::new();
            for c in &line[*start..*end] {
                if c.is_whitespace() || "-\\{}*+?|^$.,[]()#".contains(*c) {
                    out.push('\\');
                }
                out.push(*c);
            }
            out
        })
        .map(Into::into)
    }
}

// ---------------------------------------------------------------- règles

/// Nom de portée, qui peut reprendre une partie du texte : `entity.name.$1`.
struct Name {
    text: Rc<str>,
    captures: bool,
}

impl Name {
    fn new(text: &str) -> Self {
        let mut name = Self { text: text.into(), captures: false };
        name.captures = name.fill(&[], None).is_some();
        name
    }

    fn fill(&self, line: &[char], captures: Option<&Captures>) -> Option<Rc<str>> {
        let mut out = String::new();
        let mut rest = &*self.text;
        let mut found = false;
        while let Some(i) = rest.find('$') {
            out.push_str(&rest[..i]);
            let after = &rest[i + 1..];
            let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
            // `$1` ou `${1:/downcase}`.
            let (number, command, length) = match after.strip_prefix('{') {
                None => (&after[..digits(after)], "", digits(after)),
                Some(inner) => {
                    let n = digits(inner);
                    let command = ["downcase", "upcase"].into_iter().find(|c| {
                        inner[n..]
                            .strip_prefix(":/")
                            .and_then(|s| s.strip_prefix(*c))
                            .is_some_and(|s| s.starts_with('}'))
                    });
                    match command {
                        Some(command) => (&inner[..n], command, n + command.len() + 4),
                        None => ("", "", 0),
                    }
                }
            };
            if number.is_empty() {
                out.push('$');
                rest = after;
                continue;
            }
            found = true;
            match number.parse().ok().and_then(|n: usize| captures?.get(n)) {
                Some(range) => {
                    let (start, end) = range.unwrap_or_default();
                    let text: String = line[start..end].iter().skip_while(|c| **c == '.').collect();
                    out.push_str(&match command {
                        "downcase" => text.to_lowercase(),
                        "upcase" => text.to_uppercase(),
                        _ => text,
                    });
                }
                None => out.push_str(&rest[i..i + 1 + length]),
            }
            rest = &after[length..];
        }
        out.push_str(rest);
        found.then(|| out.into())
    }

    fn get(&self, line: &[char], captures: &Captures) -> Rc<str> {
        if self.captures {
            self.fill(line, Some(captures)).unwrap_or_else(|| self.text.clone())
        } else {
            self.text.clone()
        }
    }
}

/// Règle à appliquer à chaque groupe, dans l'ordre des groupes.
type CaptureRules = Vec<Option<Capture>>;

struct Capture {
    name: Option<Name>,
    content_name: Option<Name>,
    /// Règle avec laquelle découper de nouveau le texte du groupe.
    inner: Option<RuleId>,
}

#[derive(Default)]
struct Patterns {
    rules: Vec<RuleId>,
    missing: bool,
}

enum Kind {
    /// Règle en cours de lecture, qui se contient elle-même.
    Pending,
    Match {
        source: Rc<Source>,
        captures: CaptureRules,
    },
    Include(Patterns),
    BeginEnd {
        begin: Rc<Source>,
        end: Rc<Source>,
        begin_captures: CaptureRules,
        end_captures: CaptureRules,
        end_last: bool,
        patterns: Patterns,
    },
    BeginWhile {
        begin: Rc<Source>,
        condition: Rc<Source>,
        begin_captures: CaptureRules,
        while_captures: CaptureRules,
        patterns: Patterns,
    },
}

type Items = Rc<[(Rc<Source>, RuleId)]>;

struct Rule {
    name: Option<Name>,
    content_name: Option<Name>,
    kind: Kind,
    /// Expressions à essayer à l'intérieur de la règle, sans celle qui la termine.
    items: OnceCell<Items>,
}

/// Tables où chercher les règles nommées, la plus proche en dernier.
#[derive(Clone)]
struct Repository<'a> {
    owner: Owner,
    tables: Vec<&'a Json>,
}

/// Grammaire à laquelle appartient une règle. La principale est distincte de la même grammaire incluse par une autre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Owner {
    Main,
    Included(usize),
}

struct Reader<'a> {
    language: &'static Language,
    main: &'a Json,
    files: &'a [OnceCell<Json>],
    rules: Vec<Rule>,
    ids: HashMap<(bool, *const Json), RuleId>,
}

impl<'a> Reader<'a> {
    fn grammar(&self, owner: Owner) -> (&'a Json, &'static str) {
        match owner {
            Owner::Main => (self.main, self.language.scope),
            Owner::Included(i) => {
                let files = self.files;
                (files[i].get_or_init(|| Json::parse(self.language.grammars[i].1)), self.language.grammars[i].0)
            }
        }
    }

    fn repository(&self, owner: Owner) -> Repository<'a> {
        Repository { owner, tables: self.grammar(owner).0.get("repository").into_iter().collect() }
    }

    /// Numéro de la règle écrite dans `desc`, lue au premier appel.
    fn rule(&mut self, owner: Owner, desc: &'a Json, read: impl FnOnce(&mut Self) -> Rule) -> RuleId {
        let key = (owner == Owner::Main, std::ptr::from_ref(desc));
        if let Some(id) = self.ids.get(&key) {
            return *id;
        }
        let id = self.rules.len();
        self.ids.insert(key, id);
        self.rules.push(Rule { name: None, content_name: None, kind: Kind::Pending, items: OnceCell::new() });
        self.rules[id] = read(self);
        id
    }

    /// La grammaire elle-même, prise comme une règle.
    fn whole(&mut self, owner: Owner, repository: &Repository<'a>) -> RuleId {
        let (json, scope) = self.grammar(owner);
        self.rule(owner, json, |reader| Rule {
            name: Some(Name::new(scope)),
            content_name: None,
            kind: Kind::Include(reader.patterns(json.get("patterns").and_then(Json::list), repository)),
            items: OnceCell::new(),
        })
    }

    fn described(&mut self, desc: &'a Json, repository: &Repository<'a>) -> RuleId {
        self.rule(repository.owner, desc, |reader| {
            let patterns = desc.get("patterns").and_then(Json::list);
            let kind = if let Some(source) = desc.text("match") {
                Kind::Match { source: Source::new(source), captures: reader.captures(desc, "captures", repository) }
            } else if desc.get("begin").is_none() {
                let mut repository = repository.clone();
                repository.tables.extend(desc.get("repository"));
                Kind::Include(match (patterns, desc.text("include")) {
                    (None, Some(_)) => reader.patterns(Some(std::slice::from_ref(desc)), &repository),
                    _ => reader.patterns(patterns, &repository),
                })
            } else {
                let begin = Source::new(desc.text("begin").unwrap_or_default());
                let begin_captures = reader.captures(desc, "beginCaptures", repository);
                if let Some(condition) = desc.text("while") {
                    Kind::BeginWhile {
                        begin,
                        condition: Source::new(condition),
                        begin_captures,
                        while_captures: reader.captures(desc, "whileCaptures", repository),
                        patterns: reader.patterns(patterns, repository),
                    }
                } else {
                    Kind::BeginEnd {
                        begin,
                        end: Source::new(desc.text("end").unwrap_or("\u{FFFF}")),
                        begin_captures,
                        end_captures: reader.captures(desc, "endCaptures", repository),
                        end_last: desc.flag("applyEndPatternLast"),
                        patterns: reader.patterns(patterns, repository),
                    }
                }
            };
            let is_match = matches!(kind, Kind::Match { .. });
            Rule {
                name: desc.text("name").map(Name::new),
                content_name: desc.text("contentName").filter(|_| !is_match).map(Name::new),
                kind,
                items: OnceCell::new(),
            }
        })
    }

    fn captures(&mut self, desc: &'a Json, key: &str, repository: &Repository<'a>) -> CaptureRules {
        let mut out = CaptureRules::new();
        let Some(captures) = desc.get(key).or_else(|| desc.get("captures")) else { return out };
        for (number, capture) in captures.entries() {
            let Ok(number) = number.parse::<usize>() else { continue };
            if out.len() <= number {
                out.resize_with(number + 1, || None);
            }
            out[number] = Some(Capture {
                name: capture.text("name").map(Name::new),
                content_name: capture.text("contentName").map(Name::new),
                inner: capture.get("patterns").map(|_| self.described(capture, repository)),
            });
        }
        out
    }

    fn patterns(&mut self, list: Option<&'a [Json]>, repository: &Repository<'a>) -> Patterns {
        let list = list.unwrap_or_default();
        let mut rules = Vec::with_capacity(list.len());
        for pattern in list {
            let id = match pattern.text("include") {
                Some(include) => self.included(include, repository),
                None => Some(self.described(pattern, repository)),
            };
            let Some(id) = id else { continue };
            // Une règle dont tout le contenu manque ne sert à rien.
            let inner = match &self.rules[id].kind {
                Kind::Include(patterns) | Kind::BeginEnd { patterns, .. } | Kind::BeginWhile { patterns, .. } => {
                    Some(patterns)
                }
                Kind::Pending | Kind::Match { .. } => None,
            };
            if !inner.is_some_and(|patterns| patterns.missing && patterns.rules.is_empty()) {
                rules.push(id);
            }
        }
        Patterns { missing: rules.len() != list.len(), rules }
    }

    fn included(&mut self, include: &str, repository: &Repository<'a>) -> Option<RuleId> {
        let named =
            |repository: &Repository<'a>, name: &str| repository.tables.iter().rev().find_map(|table| table.get(name));
        match include.split_once('#') {
            None if include == "$self" => Some(self.whole(repository.owner, repository)),
            None if include == "$base" => Some(self.whole(Owner::Main, repository)),
            Some(("", name)) => named(repository, name).map(|desc| self.described(desc, repository)),
            found => {
                let (scope, name) = found.map_or((include, None), |(scope, name)| (scope, Some(name)));
                let owner = Owner::Included(self.language.grammars.iter().position(|(s, _)| *s == scope)?);
                let repository = self.repository(owner);
                match name {
                    Some(name) => named(&repository, name).map(|desc| self.described(desc, &repository)),
                    None => Some(self.whole(owner, &repository)),
                }
            }
        }
    }
}

// ---------------------------------------------------------------- injections

/// Sélecteur de portées : `text.html - (comment.block, meta.tag)`.
enum Selector {
    Path(Vec<String>),
    Not(Option<Box<Selector>>),
    All(Vec<Selector>),
    Any(Vec<Selector>),
}

impl Selector {
    /// Chaque sélecteur, avec la priorité que lui donne `L:` ou `R:`.
    fn parse(text: &str) -> Vec<(i8, Self)> {
        let is_name = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':');
        let mut tokens = Vec::new();
        let mut rest = text;
        while let Some(i) = rest.find(|c| is_name(c) || ",|-()".contains(c)) {
            rest = &rest[i..];
            let length = if rest.starts_with("L:") || rest.starts_with("R:") {
                2
            } else if rest.starts_with(is_name) {
                rest.find(|c| !is_name(c) && c != '-').unwrap_or(rest.len())
            } else {
                1
            };
            tokens.push(&rest[..length]);
            rest = &rest[length..];
        }
        let mut tokens = tokens.into_iter().peekable();
        let mut out = Vec::new();
        while tokens.peek().is_some() {
            let priority = match tokens.next_if(|t| *t == "L:" || *t == "R:") {
                Some("L:") => -1,
                Some(_) => 1,
                None => 0,
            };
            out.push((priority, Self::all(&mut tokens)));
            if tokens.next() != Some(",") {
                break;
            }
        }
        out
    }

    fn all(tokens: &mut std::iter::Peekable<std::vec::IntoIter<&str>>) -> Self {
        Self::All(std::iter::from_fn(|| Self::operand(tokens)).collect())
    }

    fn operand(tokens: &mut std::iter::Peekable<std::vec::IntoIter<&str>>) -> Option<Self> {
        let is_name = |t: &&str| !matches!(*t, "," | "|" | "-" | "(" | ")");
        if tokens.next_if_eq(&"-").is_some() {
            return Some(Self::Not(Self::operand(tokens).map(Box::new)));
        }
        if tokens.next_if_eq(&"(").is_some() {
            let mut any = vec![Self::all(tokens)];
            while tokens.next_if(|t| matches!(*t, "|" | ",")).is_some() {
                while tokens.next_if(|t| matches!(*t, "|" | ",")).is_some() {}
                any.push(Self::all(tokens));
            }
            tokens.next_if_eq(&")");
            return Some(Self::Any(any));
        }
        let names: Vec<String> = std::iter::from_fn(|| tokens.next_if(is_name)).map(Into::into).collect();
        (!names.is_empty()).then_some(Self::Path(names))
    }

    /// `scopes` va de la racine à la portée la plus proche.
    fn matches(&self, scopes: &[Rc<str>]) -> bool {
        match self {
            Self::Path(names) => {
                let mut scopes = scopes.iter();
                names.iter().all(|name| scopes.any(|scope| starts_with_scope(scope, name)))
            }
            Self::Not(inner) => inner.as_ref().is_some_and(|inner| !inner.matches(scopes)),
            Self::All(all) => all.iter().all(|s| s.matches(scopes)),
            Self::Any(any) => any.iter().any(|s| s.matches(scopes)),
        }
    }
}

struct Injection {
    selector: Selector,
    priority: i8,
    rule: RuleId,
}

// ---------------------------------------------------------------- découpe

/// Ce que le rendu d'un morceau de texte dépend de ses portées. Deux morceaux voisins identiques n'en font qu'un.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Attributes {
    /// 1 commentaire, 2 chaîne, 3 expression régulière.
    token: u8,
    pub light: Style,
    pub dark: Style,
}

struct Scopes {
    path: Rc<ScopePath>,
    attributes: Attributes,
}

/// Règle ouverte, et celles qui l'entourent.
pub(crate) struct Frame {
    parent: Option<Rc<Frame>>,
    rule: RuleId,
    /// Position où la règle s'est ouverte sur la ligne actuelle.
    entered: Cell<Option<usize>>,
    anchor: Cell<Option<usize>>,
    /// Le début de la règle allait jusqu'au bout de la ligne.
    to_end: bool,
    end: Option<Rc<str>>,
    name: Rc<Scopes>,
    content: Rc<Scopes>,
}

impl Frame {
    fn with_content(self: &Rc<Self>, content: Rc<Scopes>) -> Rc<Self> {
        if Rc::ptr_eq(&self.content, &content) { self.clone() } else { Rc::new(Self { content, ..self.copy() }) }
    }

    fn copy(&self) -> Self {
        Self {
            parent: self.parent.clone(),
            rule: self.rule,
            entered: self.entered.clone(),
            anchor: self.anchor.clone(),
            to_end: self.to_end,
            end: self.end.clone(),
            name: self.name.clone(),
            content: self.content.clone(),
        }
    }

    /// Une règle identique s'est ouverte à la même position.
    fn repeats(&self, other: &Self) -> bool {
        let mut frame = Some(self);
        while let Some(f) = frame.filter(|f| f.entered == other.entered) {
            if f.rule == other.rule {
                return true;
            }
            frame = f.parent.as_deref();
        }
        false
    }
}

#[derive(Clone, Copy)]
struct Line<'t> {
    text: &'t [char],
    id: u64,
}

#[derive(Clone, Copy, PartialEq)]
enum Found {
    Rule(RuleId),
    End,
}

/// Morceaux d'une ligne : début de chacun, et ses attributs.
#[derive(Default)]
struct Pieces {
    starts: Vec<(usize, Attributes)>,
    end: usize,
}

impl Pieces {
    fn add(&mut self, scopes: &Scopes, end: usize) {
        if self.end >= end {
            return;
        }
        if self.starts.last().is_none_or(|(_, last)| *last != scopes.attributes) {
            self.starts.push((self.end, scopes.attributes));
        }
        self.end = end;
    }
}

pub(crate) struct Grammar {
    rules: Vec<Rule>,
    root: RuleId,
    injections: Vec<Injection>,
    patterns: RefCell<HashMap<Rc<str>, Option<Rc<Pattern>>>>,
    lines: Cell<u64>,
}

impl Grammar {
    pub fn new(language: &'static Language) -> Self {
        let main = language.grammars.iter().find(|(scope, _)| *scope == language.scope).map_or("{}", |(_, text)| text);
        let main = Json::parse(main);
        let files: Vec<OnceCell<Json>> = language.grammars.iter().map(|_| OnceCell::new()).collect();
        let mut reader = Reader { language, main: &main, files: &files, rules: Vec::new(), ids: HashMap::new() };
        let repository = reader.repository(Owner::Main);
        let root = reader.whole(Owner::Main, &repository);
        let mut injections = Vec::new();
        for (selector, desc) in main.get("injections").map(Json::entries).unwrap_or_default() {
            let rule = reader.described(desc, &repository);
            injections.extend(Selector::parse(selector).into_iter().map(|(priority, selector)| Injection {
                selector,
                priority,
                rule,
            }));
        }
        injections.sort_by_key(|injection| injection.priority);
        Self { rules: reader.rules, root, injections, patterns: RefCell::default(), lines: Cell::new(0) }
    }

    fn line<'t>(&self, text: &'t [char]) -> Line<'t> {
        self.lines.set(self.lines.get() + 1);
        Line { text, id: self.lines.get() }
    }

    fn pattern(&self, text: &str) -> Option<Rc<Pattern>> {
        if let Some(known) = self.patterns.borrow().get(text) {
            return known.clone();
        }
        // Une expression que le moteur ne sait pas lire est ignorée, comme avec l'option `forgiving` de shiki.
        let pattern = Regex::new(text).ok().map(|regex| Rc::new(Pattern { regex, last: RefCell::new((0, 0, None)) }));
        self.patterns.borrow_mut().insert(text.into(), pattern.clone());
        pattern
    }

    /// Expression à employer selon que la position de recherche est le début du texte, ou la fin de la dernière règle.
    fn anchored(&self, source: &Source, text: &str, first: bool, anchor: bool) -> Option<Rc<Pattern>> {
        if !source.anchored {
            return self.pattern(text);
        }
        self.pattern(&escapes(text, |out, c| {
            out.extend(['\\', if (c == 'A' && !first) || (c == 'G' && !anchor) { '\u{FFFF}' } else { c }]);
        }))
    }

    fn compiled(&self, source: &Source, first: bool, anchor: bool) -> Option<Rc<Pattern>> {
        let variant = if source.anchored { usize::from(first) * 2 + usize::from(anchor) } else { 0 };
        source.patterns[variant].get_or_init(|| self.anchored(source, &source.text, first, anchor)).clone()
    }

    fn collect(&self, rule: RuleId, out: &mut Vec<(Rc<Source>, RuleId)>) {
        match &self.rules[rule].kind {
            Kind::Match { source, .. } => out.push((source.clone(), rule)),
            Kind::BeginEnd { begin, .. } | Kind::BeginWhile { begin, .. } => out.push((begin.clone(), rule)),
            Kind::Include(patterns) => patterns.rules.iter().for_each(|rule| self.collect(*rule, out)),
            Kind::Pending => {}
        }
    }

    fn items(&self, id: RuleId) -> Items {
        let rule = &self.rules[id];
        rule.items
            .get_or_init(|| {
                let mut out = Vec::new();
                match &rule.kind {
                    Kind::BeginEnd { patterns, .. } | Kind::BeginWhile { patterns, .. } => {
                        patterns.rules.iter().for_each(|rule| self.collect(*rule, &mut out));
                    }
                    _ => self.collect(id, &mut out),
                }
                out.into()
            })
            .clone()
    }

    /// Première règle qui s'applique à partir de `pos` à l'intérieur de `rule`.
    fn search(
        &self,
        rule: RuleId,
        end: Option<&str>,
        line: Line,
        pos: usize,
        first: bool,
        anchor: bool,
    ) -> Option<(Captures, Found)> {
        let end = match &self.rules[rule].kind {
            Kind::BeginEnd { end: source, end_last, .. } => {
                let pattern = if source.references {
                    end.and_then(|end| self.anchored(source, end, first, anchor))
                } else {
                    self.compiled(source, first, anchor)
                };
                Some((pattern, *end_last))
            }
            _ => None,
        };
        let items = self.items(rule);
        let before = end.iter().filter(|(_, last)| !last).map(|(pattern, _)| (pattern.clone(), Found::End));
        let after = end.iter().filter(|(_, last)| *last).map(|(pattern, _)| (pattern.clone(), Found::End));
        let inside = items.iter().map(|(source, rule)| (self.compiled(source, first, anchor), Found::Rule(*rule)));
        let mut best: Option<(Captures, Found)> = None;
        for (pattern, found) in before.chain(inside).chain(after) {
            let Some(captures) = pattern.and_then(|pattern| pattern.find(line, pos)) else { continue };
            let start = whole(&captures).0;
            if best.as_ref().is_none_or(|(best, _)| start < whole(best).0) {
                best = Some((captures, found));
            }
            if start == pos {
                break;
            }
        }
        best
    }

    fn search_all(
        &self,
        frame: &Frame,
        line: Line,
        pos: usize,
        first: bool,
        anchor: bool,
    ) -> Option<(Captures, Found)> {
        let inside = self.search(frame.rule, frame.end.as_deref(), line, pos, first, anchor);
        if self.injections.is_empty() {
            return inside;
        }
        let mut scopes = Vec::new();
        let mut path = Some(&frame.content.path);
        while let Some(scope) = path {
            scopes.push(scope.name.clone());
            path = scope.parent.as_ref();
        }
        scopes.reverse();
        let mut best: Option<(Captures, Found, i8)> = None;
        for injection in self.injections.iter().filter(|injection| injection.selector.matches(&scopes)) {
            let Some((captures, found)) = self.search(injection.rule, None, line, pos, first, anchor) else { continue };
            let start = whole(&captures).0;
            if best.as_ref().is_none_or(|(best, ..)| start < whole(best).0) {
                best = Some((captures, found, injection.priority));
            }
            if start == pos {
                break;
            }
        }
        match (inside, best) {
            (inside, None) => inside,
            (None, Some((captures, found, _))) => Some((captures, found)),
            (Some(inside), Some((captures, found, priority))) => {
                let (a, b) = (whole(&inside.0).0, whole(&captures).0);
                Some(if b < a || (priority == -1 && a == b) { (captures, found) } else { inside })
            }
        }
    }
}

/// Une découpe en cours : la grammaire et les deux thèmes.
pub(crate) struct Tokenizer {
    pub grammar: Rc<Grammar>,
    pub light: Rc<Palette>,
    pub dark: Rc<Palette>,
}

impl Tokenizer {
    /// Découpe une ligne, sans son retour à la ligne. `state` est celui que la précédente a laissé.
    pub fn line(&self, text: &str, state: Option<&Rc<Frame>>) -> (Vec<(usize, Attributes)>, Rc<Frame>) {
        let first = state.is_none();
        let frame = state.cloned().unwrap_or_else(|| self.start());
        let mut open = Some(&frame);
        while let Some(f) = open {
            f.entered.set(None);
            f.anchor.set(None);
            open = f.parent.as_ref();
        }
        let text: Vec<char> = text.chars().chain(['\n']).collect();
        let line = self.grammar.line(&text);
        let mut pieces = Pieces::default();
        let (frame, pos, first, anchor) = self.conditions(line, first, frame, &mut pieces);
        let frame = self.run(line, first, pos, anchor, frame, &mut pieces);
        // Le retour à la ligne ne fait pas partie du résultat.
        if pieces.starts.last().is_some_and(|(start, _)| start + 1 == text.len()) {
            pieces.starts.pop();
        }
        if pieces.starts.is_empty() {
            pieces.starts.push((0, frame.content.attributes));
        }
        (pieces.starts, frame)
    }

    fn start(&self) -> Rc<Frame> {
        let root = &self.grammar.rules[self.grammar.root];
        let name = root.name.as_ref().map_or_else(|| "unknown".into(), |name| name.text.clone());
        let base = Attributes { token: 0, light: self.light.defaults, dark: self.dark.defaults };
        let scopes = self.scope(None, base, name);
        Rc::new(Frame {
            parent: None,
            rule: self.grammar.root,
            entered: Cell::new(None),
            anchor: Cell::new(None),
            to_end: false,
            end: None,
            name: scopes.clone(),
            content: scopes,
        })
    }

    fn scope(&self, parent: Option<Rc<ScopePath>>, base: Attributes, name: Rc<str>) -> Rc<Scopes> {
        let token = token_type(&name).unwrap_or(base.token);
        let path = ScopePath { parent, name };
        let attributes = Attributes {
            token,
            light: self.light.style(&path).over(base.light),
            dark: self.dark.style(&path).over(base.dark),
        };
        Rc::new(Scopes { path: Rc::new(path), attributes })
    }

    fn push(&self, scopes: &Rc<Scopes>, name: Option<&Name>, line: Line, captures: &Captures) -> Rc<Scopes> {
        let Some(name) = name else { return scopes.clone() };
        name.get(line.text, captures)
            .split(' ')
            .fold(scopes.clone(), |scopes, name| self.scope(Some(scopes.path.clone()), scopes.attributes, name.into()))
    }

    /// Referme les règles dont la condition `while` ne tient plus au début de cette ligne.
    fn conditions(
        &self,
        line: Line,
        mut first: bool,
        mut frame: Rc<Frame>,
        pieces: &mut Pieces,
    ) -> (Rc<Frame>, usize, bool, Option<usize>) {
        let mut anchor = frame.to_end.then_some(0);
        let mut pos = 0;
        let mut open = Vec::new();
        let mut node = Some(frame.clone());
        while let Some(f) = node {
            node = f.parent.clone();
            if matches!(self.grammar.rules[f.rule].kind, Kind::BeginWhile { .. }) {
                open.push(f);
            }
        }
        for f in open.into_iter().rev() {
            let Kind::BeginWhile { condition, while_captures, .. } = &self.grammar.rules[f.rule].kind else {
                unreachable!()
            };
            let allowed = anchor == Some(pos);
            let pattern = if condition.references {
                self.grammar.anchored(condition, f.end.as_deref().unwrap_or("\u{FFFF}"), first, allowed)
            } else {
                self.grammar.compiled(condition, first, allowed)
            };
            let Some(captures) = pattern.and_then(|pattern| pattern.find(line, pos)) else {
                if let Some(parent) = &f.parent {
                    frame = parent.clone();
                }
                break;
            };
            let (start, end) = whole(&captures);
            pieces.add(&f.content, start);
            self.captures(line, first, &f, pieces, while_captures, &captures);
            pieces.add(&f.content, end);
            anchor = Some(end);
            if end > pos {
                pos = end;
                first = false;
            }
        }
        (frame, pos, first, anchor)
    }

    fn run(
        &self,
        line: Line,
        mut first: bool,
        mut pos: usize,
        mut anchor: Option<usize>,
        mut frame: Rc<Frame>,
        pieces: &mut Pieces,
    ) -> Rc<Frame> {
        let length = line.text.len();
        loop {
            let Some((captures, found)) = self.grammar.search_all(&frame, line, pos, first, anchor == Some(pos)) else {
                pieces.add(&frame.content, length);
                return frame;
            };
            let (start, end) = whole(&captures);
            let advanced = end > pos;
            pieces.add(&frame.content, start);
            let Found::Rule(id) = found else {
                let Kind::BeginEnd { end_captures, .. } = &self.grammar.rules[frame.rule].kind else { unreachable!() };
                let popped = frame.with_content(frame.name.clone());
                self.captures(line, first, &popped, pieces, end_captures, &captures);
                pieces.add(&popped.content, end);
                anchor = popped.anchor.get();
                // Une règle ouverte et refermée sans rien lire recommencerait sans fin.
                let Some(parent) = popped.parent.clone().filter(|_| advanced || popped.entered.get() != Some(pos))
                else {
                    pieces.add(&popped.content, length);
                    return popped;
                };
                frame = parent;
                if advanced {
                    pos = end;
                    first = false;
                }
                continue;
            };
            let rule = &self.grammar.rules[id];
            let before = frame.clone();
            let name = self.push(&frame.content, rule.name.as_ref(), line, &captures);
            let pushed = Rc::new(Frame {
                parent: Some(frame),
                rule: id,
                entered: Cell::new(Some(pos)),
                anchor: Cell::new(anchor),
                to_end: end == length,
                end: None,
                name: name.clone(),
                content: name.clone(),
            });
            match &rule.kind {
                Kind::BeginEnd { begin_captures, end: closing, .. }
                | Kind::BeginWhile { begin_captures, condition: closing, .. } => {
                    self.captures(line, first, &pushed, pieces, begin_captures, &captures);
                    pieces.add(&pushed.content, end);
                    anchor = Some(end);
                    let content = self.push(&name, rule.content_name.as_ref(), line, &captures);
                    let resolved = if closing.references { closing.resolve(line.text, &captures) } else { None };
                    let opened = Rc::new(Frame { content, end: resolved, ..pushed.copy() });
                    if !advanced && before.repeats(&opened) {
                        pieces.add(&before.content, length);
                        return before;
                    }
                    frame = opened;
                }
                Kind::Match { captures: rules, .. } => {
                    self.captures(line, first, &pushed, pieces, rules, &captures);
                    pieces.add(&pushed.content, end);
                    if !advanced {
                        let frame = before.parent.clone().unwrap_or(before);
                        pieces.add(&frame.content, length);
                        return frame;
                    }
                    frame = before;
                }
                Kind::Include(_) | Kind::Pending => {
                    unreachable!("seules les règles avec une expression sont cherchées")
                }
            }
            if advanced {
                pos = end;
                first = false;
            }
        }
    }

    fn captures(
        &self,
        line: Line,
        first: bool,
        frame: &Rc<Frame>,
        pieces: &mut Pieces,
        rules: &CaptureRules,
        captures: &Captures,
    ) {
        let limit = whole(captures).1;
        let mut open: Vec<(Rc<Scopes>, usize)> = Vec::new();
        for (rule, range) in rules.iter().zip(captures.iter()) {
            let (Some(rule), Some((start, end))) = (rule, *range) else { continue };
            if start == end {
                continue;
            }
            if start > limit {
                break;
            }
            while let Some((scopes, until)) = open.pop_if(|(_, until)| *until <= start) {
                pieces.add(&scopes, until);
            }
            pieces.add(open.last().map_or(&frame.content, |(scopes, _)| scopes), start);
            if let Some(inner) = rule.inner {
                let name = self.push(&frame.content, rule.name.as_ref(), line, captures);
                let content = self.push(&name, rule.content_name.as_ref(), line, captures);
                let inside = Rc::new(Frame {
                    parent: Some(frame.clone()),
                    rule: inner,
                    entered: Cell::new(Some(start)),
                    anchor: Cell::new(None),
                    to_end: false,
                    end: None,
                    name,
                    content,
                });
                let text = self.grammar.line(&line.text[..end]);
                self.run(text, first && start == 0, start, None, inside, pieces);
            } else if let Some(name) = &rule.name {
                let scopes = open.last().map_or(&frame.content, |(scopes, _)| scopes).clone();
                open.push((self.push(&scopes, Some(name), line, captures), end));
            }
        }
        while let Some((scopes, until)) = open.pop() {
            pieces.add(&scopes, until);
        }
    }
}

/// Nature du texte d'après le nom de sa portée. `None` quand le nom n'en dit rien.
fn token_type(scope: &str) -> Option<u8> {
    const KINDS: [(&str, u8); 4] = [("comment", 1), ("string", 2), ("regex", 3), ("meta.embedded", 0)];
    let is_word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
    KINDS
        .iter()
        .flat_map(|(word, kind)| scope.match_indices(word).map(|(i, word)| (i, word.len(), *kind)))
        .filter(|(i, length, _)| {
            !is_word(scope[..*i].chars().next_back()) && !is_word(scope[i + length..].chars().next())
        })
        .min_by_key(|(i, ..)| *i)
        .map(|(.., kind)| kind)
}
