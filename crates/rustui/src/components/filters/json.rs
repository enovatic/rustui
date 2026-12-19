//! Écriture d'une requête en JSON, dans la forme que produit l'original.

use super::types::*;
use std::fmt::Write;

impl FilterGroup {
    /// La requête en JSON indenté, dans la même forme que la version React de ReUI : à envoyer à un serveur, ou à
    /// enregistrer comme une vue.
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        group(self, 0, &mut out);
        out
    }
}

fn text(value: &str, out: &mut String) {
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => _ = write!(out, "\\u{:04x}", u32::from(c)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn line(depth: usize, out: &mut String) {
    out.push('\n');
    out.push_str(&"  ".repeat(depth));
}

/// Écrit `items` entre deux crochets, un par ligne.
fn block<T>(
    (open, close): (char, char),
    items: impl IntoIterator<Item = T>,
    depth: usize,
    out: &mut String,
    mut write: impl FnMut(T, &mut String),
) {
    out.push(open);
    let mut empty = true;
    for item in items {
        if !empty {
            out.push(',');
        }
        empty = false;
        line(depth + 1, out);
        write(item, out);
    }
    if !empty {
        line(depth, out);
    }
    out.push(close);
}

fn value(entry: &FilterValue, depth: usize, out: &mut String) {
    match entry {
        FilterValue::Empty => out.push_str("null"),
        FilterValue::Text(content) => text(content, out),
        FilterValue::Number(number) => _ = write!(out, "{number}"),
        FilterValue::Bool(flag) => _ = write!(out, "{flag}"),
        FilterValue::List(items) => block(('[', ']'), items, depth, out, |item, out| value(item, depth + 1, out)),
        FilterValue::Record(fields) => block(('{', '}'), fields, depth, out, |(name, field), out| {
            text(name, out);
            out.push_str(": ");
            value(field, depth + 1, out);
        }),
    }
}

type Entry<'a> = (&'static str, Box<dyn Fn(&mut String) + 'a>);

fn object(entries: Vec<Entry<'_>>, depth: usize, out: &mut String) {
    block(('{', '}'), entries, depth, out, |(name, write), out| {
        _ = write!(out, "\"{name}\": ");
        write(out);
    });
}

fn rule(entry: &FilterRule, depth: usize, out: &mut String) {
    let mut entries: Vec<Entry<'_>> = vec![
        ("id", Box::new(|out| text(&entry.id, out))),
        ("type", Box::new(|out| text("rule", out))),
        ("path", Box::new(move |out| block(('[', ']'), &entry.path, depth + 1, out, |id, out| text(id, out)))),
        ("operator", Box::new(|out| text(&entry.operator, out))),
    ];
    if entry.value != FilterValue::Empty {
        entries.push(("value", Box::new(move |out| value(&entry.value, depth + 1, out))));
    }
    if entry.negated {
        entries.push(("negated", Box::new(|out| out.push_str("true"))));
    }
    object(entries, depth, out);
}

fn group(entry: &FilterGroup, depth: usize, out: &mut String) {
    let entries: Vec<Entry<'_>> = vec![
        ("id", Box::new(|out| text(&entry.id, out))),
        ("type", Box::new(|out| text("group", out))),
        ("combinator", Box::new(|out| text(entry.combinator.as_str(), out))),
        (
            "rules",
            Box::new(move |out| {
                block(('[', ']'), &entry.rules, depth + 1, out, |node, out| match node {
                    FilterNode::Rule(node) => rule(node, depth + 2, out),
                    FilterNode::Group(node) => group(node, depth + 2, out),
                });
            }),
        ),
    ];
    object(entries, depth, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_original_shape() {
        let query = FilterGroup::new([
            FilterRule::new("a", ["name"], "is").value("say \"hi\"").negated(true),
            FilterRule::new("b", ["tags"], "has_any_of").value(vec!["x", "y"]),
        ]);
        let expected = r#"{
  "id": "root",
  "type": "group",
  "combinator": "and",
  "rules": [
    {
      "id": "a",
      "type": "rule",
      "path": [
        "name"
      ],
      "operator": "is",
      "value": "say \"hi\"",
      "negated": true
    },
    {
      "id": "b",
      "type": "rule",
      "path": [
        "tags"
      ],
      "operator": "has_any_of",
      "value": [
        "x",
        "y"
      ]
    }
  ]
}"#;
        assert_eq!(query.to_json(), expected);
        assert!(FilterGroup::default().to_json().ends_with("\"rules\": []\n}"));
    }
}
