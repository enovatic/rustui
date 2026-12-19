//! Lecture et réécriture de la requête. D'après `filters-query.tsx` de ReUI (MIT).
//!
//! Chaque réécriture rend `None` quand elle ne change rien : élément inconnu, déplacement impossible…

use super::types::*;

/// Une règle à plat, prête pour un prédicat. `values` est toujours une liste.
#[derive(Clone, Debug, PartialEq)]
pub struct FilterCondition {
    pub path: Vec<String>,
    /// Premier segment du chemin, suffisant quand les champs ne sont pas imbriqués.
    pub field: String,
    pub operator: String,
    /// Vide pour un opérateur sans valeur.
    pub values: Vec<FilterValue>,
    pub negated: bool,
}

/// Place d'un élément dans la requête.
#[derive(Clone, Copy, Debug)]
pub struct FilterPlace<'a> {
    pub node: FilterPlaced<'a>,
    /// Absent pour la racine.
    pub parent: Option<&'a FilterGroup>,
    pub index: usize,
}

#[derive(Clone, Copy, Debug)]
pub enum FilterPlaced<'a> {
    Rule(&'a FilterRule),
    Group(&'a FilterGroup),
}

impl<'a> From<&'a FilterNode> for FilterPlaced<'a> {
    fn from(node: &'a FilterNode) -> Self {
        match node {
            FilterNode::Rule(rule) => Self::Rule(rule),
            FilterNode::Group(group) => Self::Group(group),
        }
    }
}

impl FilterNode {
    /// `id` désigne cet élément ou l'un de ceux qu'il contient.
    pub(super) fn contains(&self, id: &str) -> bool {
        self.id() == id || self.as_group().is_some_and(|group| group.rules.iter().any(|child| child.contains(id)))
    }

    /// Copie complète, avec de nouveaux identifiants à tous les niveaux.
    fn cloned(&self, next_id: &mut dyn FnMut() -> String) -> Self {
        match self {
            Self::Rule(rule) => Self::Rule(FilterRule { id: next_id(), ..rule.clone() }),
            Self::Group(group) => Self::Group(FilterGroup {
                id: next_id(),
                combinator: group.combinator,
                rules: group.rules.iter().map(|child| child.cloned(next_id)).collect(),
            }),
        }
    }
}

/// Compare deux bornes ; `None` pour des valeurs sans ordre évident.
fn compare_bounds(from: &FilterValue, to: &FilterValue) -> Option<f64> {
    let difference = match (from, to) {
        (FilterValue::Number(from), FilterValue::Number(to)) => from - to,
        (FilterValue::Text(from), FilterValue::Text(to)) => moment(from)? - moment(to)?,
        _ => return None,
    };
    (!difference.is_nan()).then_some(difference)
}

/// Instant désigné par un texte, en millisecondes.
#[cfg(target_arch = "wasm32")]
fn moment(text: &str) -> Option<f64> {
    let moment = js_sys::Date::parse(text);
    (!moment.is_nan()).then_some(moment)
}

/// Hors du navigateur, seules les dates `AAAA-MM-JJ` se comparent : l'ordre du texte est celui des jours.
#[cfg(not(target_arch = "wasm32"))]
fn moment(text: &str) -> Option<f64> {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    text.replace('-', "").parse().ok()
}

impl FilterGroup {
    /// Toutes les règles, en profondeur ; les groupes disparaissent.
    pub fn flat_rules(&self) -> Vec<&FilterRule> {
        fn walk<'a>(group: &'a FilterGroup, out: &mut Vec<&'a FilterRule>) {
            for child in &group.rules {
                match child {
                    FilterNode::Rule(rule) => out.push(rule),
                    FilterNode::Group(group) => walk(group, out),
                }
            }
        }
        let mut out = Vec::new();
        walk(self, &mut out);
        out
    }

    /// Les règles complètes, à plat. Juste seulement si tous les groupes ont le même lien que la racine : sinon,
    /// parcourir `rules` en suivant chaque `combinator`.
    pub fn conditions(&self) -> Vec<FilterCondition> {
        self.flat_rules()
            .into_iter()
            .filter(|rule| rule.is_complete())
            .map(|rule| FilterCondition {
                path: rule.path.clone(),
                field: rule.path.first().cloned().unwrap_or_default(),
                operator: rule.operator.clone(),
                values: rule.value.to_values(),
                negated: rule.negated,
            })
            .collect()
    }

    /// Nombre de règles, à toute profondeur.
    pub fn count_rules(&self) -> usize {
        self.flat_rules().len()
    }

    /// Aucune règle : la requête laisse tout passer.
    pub fn is_empty(&self) -> bool {
        self.count_rules() == 0
    }

    /// Ce qui empêche d'exécuter la requête telle quelle, dans l'ordre du document.
    ///
    /// `arity_of` rend `None` pour une règle qu'il ne peut pas juger ; `validate` n'est demandé que pour une règle
    /// déjà complète. Un groupe d'une seule condition n'est pas un problème, et la racine vide non plus.
    pub fn issues(
        &self,
        arity_of: &dyn Fn(&FilterRule) -> Option<FilterArity>,
        validate: &dyn Fn(&FilterRule) -> Option<String>,
    ) -> Vec<FilterIssue> {
        let mut issues = Vec::new();
        self.visit_issues(true, arity_of, validate, &mut issues);
        issues
    }

    fn visit_issues(
        &self,
        root: bool,
        arity_of: &dyn Fn(&FilterRule) -> Option<FilterArity>,
        validate: &dyn Fn(&FilterRule) -> Option<String>,
        issues: &mut Vec<FilterIssue>,
    ) {
        let issue = |id: &str, column, reason| FilterIssue { node_id: id.to_string(), column, reason, message: None };
        if !root && self.rules.is_empty() {
            issues.push(issue(&self.id, FilterIssueColumn::Group, FilterIssueReason::EmptyGroup));
        }
        for child in &self.rules {
            let rule = match child {
                FilterNode::Rule(rule) => rule,
                FilterNode::Group(group) => {
                    group.visit_issues(false, arity_of, validate, issues);
                    continue;
                }
            };
            let Some(arity) = arity_of(rule) else { continue };
            if !rule.is_complete() {
                issues.push(issue(&rule.id, FilterIssueColumn::Operator, FilterIssueReason::MissingOperator));
                continue;
            }
            let values = rule.value.to_values();
            let reason = match arity {
                FilterArity::None => None,
                FilterArity::Range => match (values.first(), values.get(1)) {
                    (Some(from), Some(to)) if !from.is_blank() && !to.is_blank() => {
                        compare_bounds(from, to).filter(|d| *d > 0.0).map(|_| FilterIssueReason::ReversedRange)
                    }
                    _ => Some(FilterIssueReason::IncompleteRange),
                },
                _ if values.iter().all(FilterValue::is_blank) => Some(FilterIssueReason::MissingValue),
                _ => {
                    if let Some(message) = validate(rule).filter(|message| !message.is_empty()) {
                        issues.push(FilterIssue {
                            message: Some(message),
                            ..issue(&rule.id, FilterIssueColumn::Value, FilterIssueReason::Custom)
                        });
                    }
                    None
                }
            };
            issues.extend(reason.map(|reason| issue(&rule.id, FilterIssueColumn::Value, reason)));
        }
    }

    /// Retrouve un élément et son groupe.
    pub fn find(&self, id: &str) -> Option<FilterPlace<'_>> {
        fn walk<'a>(group: &'a FilterGroup, id: &str) -> Option<FilterPlace<'a>> {
            for (index, child) in group.rules.iter().enumerate() {
                if child.id() == id {
                    return Some(FilterPlace { node: child.into(), parent: Some(group), index });
                }
                if let Some(found) = child.as_group().and_then(|child| walk(child, id)) {
                    return Some(found);
                }
            }
            None
        }
        if self.id == id {
            return Some(FilterPlace { node: FilterPlaced::Group(self), parent: None, index: 0 });
        }
        walk(self, id)
    }

    pub fn find_rule(&self, id: &str) -> Option<&FilterRule> {
        match self.find(id)?.node {
            FilterPlaced::Rule(rule) => Some(rule),
            FilterPlaced::Group(_) => None,
        }
    }

    pub fn find_group(&self, id: &str) -> Option<&FilterGroup> {
        match self.find(id)?.node {
            FilterPlaced::Group(group) => Some(group),
            FilterPlaced::Rule(_) => None,
        }
    }

    /// Un élément qui n'est pas la racine, son groupe et son rang.
    pub(super) fn located(&self, id: &str) -> Option<(FilterNode, &FilterGroup, usize)> {
        let found = self.find(id)?;
        let parent = found.parent?;
        Some((parent.rules[found.index].clone(), parent, found.index))
    }

    /// Réécrit le groupe `id`.
    fn rewritten(&self, id: &str, rewrite: impl FnOnce(&mut FilterGroup)) -> Option<Self> {
        fn find_mut<'a>(group: &'a mut FilterGroup, id: &str) -> Option<&'a mut FilterGroup> {
            if group.id == id {
                return Some(group);
            }
            group.rules.iter_mut().find_map(|child| match child {
                FilterNode::Group(child) => find_mut(child, id),
                FilterNode::Rule(_) => None,
            })
        }
        let mut next = self.clone();
        rewrite(find_mut(&mut next, id)?);
        Some(next)
    }

    /// Modifie une règle.
    pub fn with_rule(&self, id: &str, update: impl FnOnce(&mut FilterRule)) -> Option<Self> {
        let (_, parent, index) = self.located(id).filter(|(node, ..)| node.as_rule().is_some())?;
        self.rewritten(&parent.id, |group| {
            if let FilterNode::Rule(rule) = &mut group.rules[index] {
                update(rule);
            }
        })
    }

    /// Retire un élément, et les groupes que ce retrait vide.
    pub fn without(&self, id: &str) -> Option<Self> {
        /// `None` quand rien n'a changé dans ce groupe.
        fn prune(group: &FilterGroup, id: &str) -> Option<FilterGroup> {
            let mut changed = false;
            let mut rules = Vec::with_capacity(group.rules.len());
            for child in &group.rules {
                if child.id() == id {
                    changed = true;
                    continue;
                }
                let FilterNode::Group(inner) = child else {
                    rules.push(child.clone());
                    continue;
                };
                let next = prune(inner, id);
                changed |= next.is_some();
                let next = next.unwrap_or_else(|| inner.clone());
                if !next.rules.is_empty() {
                    rules.push(next.into());
                }
            }
            changed.then(|| FilterGroup { rules, ..group.clone() })
        }
        prune(self, id)
    }

    /// Ajoute un élément à un groupe, la racine par défaut, à la fin par défaut.
    pub fn with_node(&self, node: FilterNode, parent: Option<&str>, index: Option<usize>) -> Option<Self> {
        self.rewritten(parent.unwrap_or(&self.id), |group| {
            let at = index.unwrap_or(group.rules.len()).min(group.rules.len());
            group.rules.insert(at, node);
        })
    }

    /// Copie un élément à côté de l'original.
    pub fn with_duplicate(&self, id: &str, next_id: &mut dyn FnMut() -> String) -> Option<Self> {
        let (node, parent, index) = self.located(id)?;
        self.with_node(node.cloned(next_id), Some(&parent.id), Some(index + 1))
    }

    pub fn with_combinator(&self, group: &str, combinator: FilterCombinator) -> Option<Self> {
        if self.find_group(group)?.combinator == combinator {
            return None;
        }
        self.rewritten(group, |group| group.combinator = combinator)
    }

    pub fn with_toggled_combinator(&self, group: &str) -> Option<Self> {
        self.with_combinator(group, self.find_group(group)?.combinator.toggled())
    }

    /// Déplace un élément dans son groupe.
    pub fn with_moved(&self, id: &str, delta: isize) -> Option<Self> {
        let (node, parent, from) = self.located(id)?;
        let to = from.checked_add_signed(delta).filter(|to| *to < parent.rules.len() && *to != from)?;
        self.rewritten(&parent.id, |group| {
            group.rules.remove(from);
            group.rules.insert(to, node);
        })
    }

    /// Déplace un élément vers un groupe. Refuse la racine, et un groupe vers lui-même ou l'un de ses descendants.
    pub fn with_moved_to(&self, id: &str, parent_id: &str, index: usize) -> Option<Self> {
        let (node, parent, from) = self.located(id)?;
        if node.contains(parent_id) {
            return None;
        }
        self.find_group(parent_id)?;
        // Dans le même groupe, la place quittée se referme : les rangs suivants reculent d'un cran.
        let same = parent.id == parent_id;
        let target = if same && from < index { index - 1 } else { index };
        if same && target == from {
            return None;
        }
        // Le groupe quitté reste, même vide : il peut être celui que vise le déplacement.
        let detached = self.rewritten(&parent.id, |group| {
            group.rules.remove(from);
        })?;
        detached.with_node(node, Some(parent_id), Some(target))
    }

    /// Copie un élément dans un groupe, à une place donnée.
    pub fn with_copy_to(
        &self,
        id: &str,
        parent_id: &str,
        index: usize,
        next_id: &mut dyn FnMut() -> String,
    ) -> Option<Self> {
        let (node, ..) = self.located(id)?;
        self.find_group(parent_id)?;
        self.with_node(node.cloned(next_id), Some(parent_id), Some(index))
    }

    /// Enferme un élément dans un nouveau groupe.
    pub fn with_wrapped(&self, id: &str, group_id: &str, combinator: FilterCombinator) -> Option<Self> {
        let (node, parent, index) = self.located(id)?;
        self.rewritten(&parent.id, |group| {
            group.rules[index] = FilterGroup::nested(group_id, combinator, [node]).into();
        })
    }

    /// Remplace un groupe par ce qu'il contient.
    pub fn with_unwrapped(&self, group_id: &str) -> Option<Self> {
        let (node, parent, index) = self.located(group_id)?;
        let FilterNode::Group(dissolved) = node else { return None };
        self.rewritten(&parent.id, |group| {
            group.rules.splice(index..=index, dissolved.rules);
        })
    }

    /// La requête vidée, avec son identifiant et son lien.
    pub fn cleared(&self) -> Option<Self> {
        (!self.rules.is_empty()).then(|| Self { rules: Vec::new(), ..self.clone() })
    }

    /// Sans groupes vides, ni groupe dont le seul contenu est un groupe. À appeler avant d'enregistrer.
    pub fn pruned(&self) -> Self {
        fn prune(node: &FilterNode) -> Option<FilterNode> {
            let FilterNode::Group(group) = node else { return Some(node.clone()) };
            let mut rules: Vec<FilterNode> = group.rules.iter().filter_map(prune).collect();
            match rules.len() {
                0 => None,
                1 if rules[0].as_group().is_some() => rules.pop(),
                _ => Some(FilterNode::Group(FilterGroup { rules, ..group.clone() })),
            }
        }
        Self { rules: self.rules.iter().filter_map(prune).collect(), ..self.clone() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(id: &str) -> FilterRule {
        FilterRule::new(id, ["name"], "is").value("x")
    }

    /// `a, (b, c), d`
    fn sample() -> FilterQuery {
        FilterQuery::new([
            FilterNode::from(rule("a")),
            FilterGroup::nested("g", FilterCombinator::Or, [rule("b"), rule("c")]).into(),
            rule("d").into(),
        ])
    }

    fn shape(group: &FilterGroup) -> String {
        let inner: Vec<String> = group
            .rules
            .iter()
            .map(|node| match node {
                FilterNode::Rule(rule) => rule.id.clone(),
                FilterNode::Group(group) => format!("{}({})", group.id, shape(group)),
            })
            .collect();
        inner.join(" ")
    }

    #[test]
    fn moves_across_groups_keep_an_emptied_group() {
        let query = sample();
        assert_eq!(shape(&query.with_moved_to("a", "g", 1).unwrap()), "g(b a c) d");
        assert_eq!(shape(&query.with_moved_to("b", "root", 0).unwrap()), "b a g(c) d");
        let single = FilterQuery::new([FilterGroup::nested("g", FilterCombinator::Or, [rule("b")])]);
        assert_eq!(shape(&single.with_moved_to("b", "root", 1).unwrap()), "g() b");
    }

    #[test]
    fn moves_within_a_group_close_the_gap() {
        let query = sample();
        assert_eq!(shape(&query.with_moved_to("a", "root", 3).unwrap()), "g(b c) d a");
        assert!(query.with_moved_to("a", "root", 0).is_none());
        assert!(query.with_moved_to("a", "root", 1).is_none());
        assert_eq!(shape(&query.with_moved("d", -1).unwrap()), "a d g(b c)");
        assert!(query.with_moved("a", -1).is_none());
    }

    #[test]
    fn a_group_never_enters_itself() {
        let nested = FilterGroup::nested("in", FilterCombinator::And, [rule("x")]);
        let query = FilterQuery::new([FilterGroup::nested("g", FilterCombinator::Or, [nested])]);
        assert!(query.with_moved_to("g", "in", 0).is_none());
        assert!(query.with_moved_to("g", "g", 0).is_none());
        assert!(query.with_moved_to("root", "g", 0).is_none());
    }

    #[test]
    fn removing_prunes_emptied_groups() {
        let query = sample().without("b").unwrap();
        assert_eq!(shape(&query), "a g(c) d");
        assert_eq!(shape(&query.without("c").unwrap()), "a d");
        assert!(query.without("zzz").is_none());
        assert!(query.without("root").is_none());
    }

    #[test]
    fn wrap_and_unwrap_round_trip() {
        let query = sample();
        let wrapped = query.with_wrapped("d", "n", FilterCombinator::Or).unwrap();
        assert_eq!(shape(&wrapped), "a g(b c) n(d)");
        assert_eq!(wrapped.with_unwrapped("n").unwrap(), query);
        assert!(query.with_unwrapped("root").is_none());
        assert!(query.with_unwrapped("a").is_none());
    }

    #[test]
    fn copies_take_fresh_ids() {
        let mut counter = 0;
        let mut next = || {
            counter += 1;
            format!("n{counter}")
        };
        assert_eq!(shape(&sample().with_duplicate("g", &mut next).unwrap()), "a g(b c) n1(n2 n3) d");
        assert_eq!(shape(&sample().with_copy_to("g", "g", 0, &mut next).unwrap()), "a g(n4(n5 n6) b c) d");
    }

    #[test]
    fn issues_follow_the_document() {
        let query = FilterQuery::new([
            FilterNode::from(FilterRule::new("none", ["name"], "")),
            FilterRule::new("blank", ["name"], "is").value("").into(),
            FilterRule::new("half", ["name"], "between").value([FilterValue::Number(1.0), FilterValue::Empty]).into(),
            FilterRule::new("back", ["name"], "between").value([9, 2]).into(),
            FilterRule::new("dates", ["name"], "between").value(["2024-05-02", "2024-05-01"]).into(),
            FilterRule::new("zero", ["name"], "is").value(0).into(),
            FilterRule::new("bad", ["name"], "is").value("no").into(),
            FilterRule::new("skip", ["gone"], "").into(),
            FilterGroup::nested("void", FilterCombinator::And, Vec::<FilterNode>::new()).into(),
        ]);
        let arity = |rule: &FilterRule| match (rule.path[0].as_str(), rule.operator.as_str()) {
            ("gone", _) => None,
            (_, "between") => Some(FilterArity::Range),
            _ => Some(FilterArity::One),
        };
        let validate = |rule: &FilterRule| (rule.value.as_str() == Some("no")).then(|| "Refused".to_string());
        let found: Vec<(String, FilterIssueReason)> =
            query.issues(&arity, &validate).into_iter().map(|issue| (issue.node_id, issue.reason)).collect();
        let expected = [
            ("none", FilterIssueReason::MissingOperator),
            ("blank", FilterIssueReason::MissingValue),
            ("half", FilterIssueReason::IncompleteRange),
            ("back", FilterIssueReason::ReversedRange),
            ("dates", FilterIssueReason::ReversedRange),
            ("bad", FilterIssueReason::Custom),
            ("void", FilterIssueReason::EmptyGroup),
        ];
        assert_eq!(found, expected.map(|(id, reason)| (id.to_string(), reason)));
    }

    #[test]
    fn conditions_leave_out_unfinished_rules() {
        let mut query = sample();
        query.rules.push(FilterRule::new("e", ["name", "first"], "").into());
        assert_eq!(query.count_rules(), 5);
        let conditions = query.conditions();
        assert_eq!(conditions.len(), 4);
        assert_eq!(conditions[0].values, vec![FilterValue::from("x")]);
    }

    #[test]
    fn pruning_collapses_lonely_groups() {
        let inner = FilterGroup::nested("in", FilterCombinator::And, [rule("x"), rule("y")]);
        let query = FilterQuery::new([
            FilterGroup::nested("out", FilterCombinator::Or, [FilterNode::from(inner)]),
            FilterGroup::nested("void", FilterCombinator::Or, Vec::<FilterNode>::new()),
        ]);
        assert_eq!(shape(&query.pruned()), "in(x y)");
    }
}
