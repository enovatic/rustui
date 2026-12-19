//! Choix de la couleur d'une portée, avec les règles de priorité de TextMate.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Couleurs d'un thème, de la plus générale à la plus précise.
///
/// La règle dont la portée est `""` donne la couleur du texte ordinaire.
#[derive(Debug)]
pub struct CodeTheme {
    pub name: &'static str,
    pub rules: &'static [CodeThemeRule],
}

#[derive(Debug)]
pub struct CodeThemeRule {
    /// Sélecteurs TextMate, par exemple `"string"` ou `"meta.tag string"`.
    pub scopes: &'static [&'static str],
    pub foreground: Option<&'static str>,
    pub background: Option<&'static str>,
    /// 1 italique, 2 gras, 4 souligné, 8 barré. `Some(0)` remet le texte droit.
    pub font_style: Option<u8>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Style {
    pub foreground: Option<&'static str>,
    pub background: Option<&'static str>,
    pub font_style: Option<u8>,
}

impl Style {
    pub fn over(self, below: Self) -> Self {
        Self {
            foreground: self.foreground.or(below.foreground),
            background: self.background.or(below.background),
            font_style: self.font_style.or(below.font_style),
        }
    }
}

/// Portées ouvertes à un endroit du texte, de la plus proche à la racine.
pub(crate) struct ScopePath {
    pub parent: Option<Rc<ScopePath>>,
    pub name: Rc<str>,
}

#[derive(Clone)]
struct Rule {
    depth: usize,
    /// Portées qui doivent entourer celle-ci, de la plus proche à la plus lointaine.
    parents: Vec<&'static str>,
    style: Style,
}

impl Rule {
    fn overwrite(&mut self, depth: usize, style: Style) {
        self.depth = depth;
        self.style = style.over(self.style);
    }

    fn accepts(&self, path: Option<&Rc<ScopePath>>) -> bool {
        let mut path = path;
        let mut parents = self.parents.iter();
        while let Some(mut wanted) = parents.next() {
            let direct = *wanted == ">";
            if direct {
                let Some(next) = parents.next() else { return false };
                wanted = next;
            }
            loop {
                let Some(scope) = path else { return false };
                path = scope.parent.as_ref();
                if starts_with_scope(&scope.name, wanted) {
                    break;
                }
                if direct {
                    return false;
                }
            }
        }
        true
    }

    fn lengths(&self) -> impl Iterator<Item = usize> {
        self.parents.iter().filter(|p| **p != ">").map(|p| p.len())
    }
}

/// `scope` est `wanted`, ou une de ses sous-portées.
pub(crate) fn starts_with_scope(scope: &str, wanted: &str) -> bool {
    scope.strip_prefix(wanted).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

#[derive(Clone)]
struct Branch {
    main: Rule,
    with_parents: Vec<Rule>,
    children: HashMap<&'static str, Branch>,
}

impl Branch {
    fn insert(&mut self, depth: usize, scope: &'static str, parents: &[&'static str], style: Style) {
        if scope.is_empty() {
            if parents.is_empty() {
                self.main.overwrite(depth, style);
            } else if let Some(rule) = self.with_parents.iter_mut().find(|rule| rule.parents == parents) {
                rule.overwrite(depth, style);
            } else {
                self.with_parents.push(Rule { depth, parents: parents.to_vec(), style: style.over(self.main.style) });
            }
            return;
        }
        let (head, tail) = scope.split_once('.').unwrap_or((scope, ""));
        let child = self.children.entry(head).or_insert_with(|| Branch {
            main: self.main.clone(),
            with_parents: self.with_parents.clone(),
            children: HashMap::new(),
        });
        child.insert(depth + 1, tail, parents, style);
    }

    fn rules(&self, scope: &str) -> Rc<[Rule]> {
        if !scope.is_empty() {
            let (head, tail) = scope.split_once('.').unwrap_or((scope, ""));
            if let Some(child) = self.children.get(head) {
                return child.rules(tail);
            }
        }
        let mut rules = self.with_parents.clone();
        rules.push(self.main.clone());
        rules.sort_by(|a, b| {
            let by_length = || a.lengths().zip(b.lengths()).map(|(a, b)| b.cmp(&a)).find(|order| order.is_ne());
            b.depth.cmp(&a.depth).then_with(|| by_length().unwrap_or_else(|| b.parents.len().cmp(&a.parents.len())))
        });
        rules.into()
    }
}

/// Thème prêt à répondre.
pub(crate) struct Palette {
    root: Branch,
    pub defaults: Style,
    known: RefCell<HashMap<Rc<str>, Rc<[Rule]>>>,
}

impl Palette {
    pub fn new(theme: &CodeTheme) -> Self {
        let mut rules = Vec::new();
        for rule in theme.rules {
            for selector in rule.scopes {
                let mut parents: Vec<&'static str> = selector.trim().split(' ').collect();
                let scope = parents.pop().unwrap_or("");
                parents.reverse();
                let style =
                    Style { foreground: rule.foreground, background: rule.background, font_style: rule.font_style };
                rules.push((scope, parents, style));
            }
        }
        // Le tri est stable : à égalité, la dernière règle écrite l'emporte.
        rules.sort_by(|a, b| a.0.cmp(b.0).then_with(|| a.1.len().cmp(&b.1.len())).then_with(|| a.1.cmp(&b.1)));
        let mut defaults = Style { foreground: Some("#000000"), background: Some("#FFFFFF"), font_style: Some(0) };
        let mut root = Branch {
            main: Rule { depth: 0, parents: Vec::new(), style: Style::default() },
            with_parents: Vec::new(),
            children: HashMap::new(),
        };
        for (scope, parents, style) in rules {
            if scope.is_empty() {
                defaults = style.over(defaults);
            } else {
                root.insert(0, scope, &parents, style);
            }
        }
        Self { root, defaults, known: RefCell::default() }
    }

    /// Ce que la portée la plus proche change au style de celles qui l'entourent.
    pub fn style(&self, path: &ScopePath) -> Style {
        let rules =
            self.known.borrow_mut().entry(path.name.clone()).or_insert_with(|| self.root.rules(&path.name)).clone();
        rules.iter().find(|rule| rule.accepts(path.parent.as_ref())).map(|rule| rule.style).unwrap_or_default()
    }
}
