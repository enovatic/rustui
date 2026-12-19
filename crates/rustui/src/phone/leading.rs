//! Compare un ou deux chiffres au début d'un motif, que les expressions régulières ne savent pas lire en partie.

/// Morceau d'un motif de premiers chiffres.
#[derive(Debug)]
enum Node {
    Char(char),
    /// Un caractère parmi plusieurs.
    Set(Vec<char>),
    /// Une suite parmi plusieurs.
    Any(Vec<Vec<Node>>),
}

#[derive(Debug, PartialEq)]
enum Match {
    /// Nombre de chiffres reconnus.
    Full(usize),
    /// Les chiffres s'arrêtent avant la fin du motif.
    Partial,
    /// Les chiffres dépassent le motif.
    Over,
}

/// Vrai si les chiffres peuvent être le début d'un numéro qui suit `pattern`.
pub(super) fn begins(digits: &str, pattern: &str) -> bool {
    let mut chars: std::iter::Peekable<std::str::Chars> = pattern.chars().peekable();
    let digits: Vec<char> = digits.chars().collect();
    matches_any(&digits, &branches(&mut chars), true).is_some()
}

fn branches(chars: &mut std::iter::Peekable<std::str::Chars>) -> Vec<Vec<Node>> {
    let mut out = vec![Vec::new()];
    while let Some(c) = chars.next() {
        let node = match c {
            ')' => break,
            '|' => {
                out.push(Vec::new());
                continue;
            }
            '(' => {
                // « (?: »
                chars.next();
                chars.next();
                Node::Any(branches(chars))
            }
            '[' => Node::Set(set(chars)),
            c => Node::Char(c),
        };
        if let Some(branch) = out.last_mut() {
            branch.push(node);
        }
    }
    out
}

fn set(chars: &mut std::iter::Peekable<std::str::Chars>) -> Vec<char> {
    let mut out: Vec<char> = Vec::new();
    while let Some(c) = chars.next().filter(|c| *c != ']') {
        match (c, out.last().copied(), chars.peek().copied()) {
            ('-', Some(first), Some(last)) => out.extend((first..last).skip(1)),
            _ => out.push(c),
        }
    }
    out
}

fn matches_any(digits: &[char], branches: &[Vec<Node>], last: bool) -> Option<Match> {
    let mut partial = None;
    for branch in branches {
        match matches_all(digits, branch, last) {
            Some(Match::Partial) => partial = Some(Match::Partial),
            None => {}
            found => return found,
        }
    }
    partial
}

fn matches_all(digits: &[char], nodes: &[Node], last: bool) -> Option<Match> {
    let mut read = 0;
    for (at, node) in nodes.iter().enumerate() {
        let end = at == nodes.len() - 1;
        match matches_one(&digits[read..], node, last && end)? {
            Match::Full(count) => read += count,
            other => return Some(other),
        }
        if read == digits.len() {
            return Some(if end { Match::Full(read) } else { Match::Partial });
        }
    }
    Some(if last { Match::Over } else { Match::Full(read) })
}

fn matches_one(digits: &[char], node: &Node, last: bool) -> Option<Match> {
    let known = match node {
        Node::Any(branches) => return matches_any(digits, branches, last),
        Node::Char(c) => digits[0] == *c,
        Node::Set(set) => set.contains(&digits[0]),
    };
    known.then_some(if last && digits.len() > 1 { Match::Over } else { Match::Full(1) })
}

#[cfg(test)]
mod tests {
    use super::begins;

    #[test]
    fn reads_the_start_of_a_pattern() {
        for (digits, pattern, expected) in [
            ("2", "2(?:1|3[4-6])", true),
            ("21", "2(?:1|3[4-6])", true),
            ("23", "2(?:1|3[4-6])", true),
            ("22", "2(?:1|3[4-6])", false),
            ("27", "2", true),
            ("5", "[2-46]", false),
            ("3", "[2-46]", true),
            ("66", "1|[2-46]", true),
        ] {
            assert_eq!(begins(digits, pattern), expected, "{digits} {pattern}");
        }
    }
}
