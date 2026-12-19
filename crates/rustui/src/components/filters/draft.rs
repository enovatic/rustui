//! Étapes de création d'un filtre. D'après `filters-draft.tsx` de ReUI (MIT).

use super::types::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterDraftStep {
    #[default]
    Field,
    Operator,
    Value,
}

/// Filtre en cours de création ou de reprise.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FilterDraft {
    pub step: FilterDraftStep,
    /// Le filtre peut rejoindre la requête.
    pub ready: bool,
    /// Règle reprise ; absente pour un nouveau filtre.
    pub rule_id: Option<String>,
    /// Champ choisi.
    pub path: Vec<String>,
    /// Niveau affiché par le sélecteur, distinct du champ choisi.
    pub browse: Vec<String>,
    pub operator: Option<String>,
    pub value: FilterValue,
    /// Texte cherché.
    pub query: String,
}

/// Action sur le filtre en cours. L'habillage fourni se sert de l'ouverture, du parcours, de la recherche et du choix
/// du champ ; les autres servent à un panneau composé à la main.
#[derive(Clone, Debug, PartialEq)]
pub enum FilterDraftAction {
    OpenCreate {
        browse: Vec<String>,
    },
    OpenAmend {
        rule_id: String,
        step: FilterDraftStep,
        path: Vec<String>,
        operator: Option<String>,
        value: FilterValue,
        /// Par défaut, le niveau du champ.
        browse: Option<Vec<String>>,
    },
    Close,
    Browse(Vec<String>),
    Query(String),
    SelectField {
        path: Vec<String>,
        default_operator: Option<String>,
    },
    SelectOperator {
        operator: String,
        arity: FilterArity,
        /// Déjà adaptée au nouvel opérateur.
        value: FilterValue,
    },
    SetValue(FilterValue),
    /// Sans valeur, garde celle qui est saisie.
    Commit(Option<FilterValue>),
    Back,
    Goto(FilterDraftStep),
}

impl FilterDraft {
    /// Applique une action ; `None` est l'état fermé.
    pub fn reduce(state: Option<Self>, action: FilterDraftAction) -> Option<Self> {
        match action {
            FilterDraftAction::OpenCreate { browse } => return Some(Self { browse, ..Self::default() }),
            FilterDraftAction::OpenAmend { rule_id, step, path, operator, value, browse } => {
                let browse = browse.unwrap_or_else(|| path[..path.len().saturating_sub(1)].to_vec());
                return Some(Self { step, rule_id: Some(rule_id), path, browse, operator, value, ..Self::default() });
            }
            FilterDraftAction::Close => return None,
            _ => {}
        }
        let state = state?;
        Some(match action {
            FilterDraftAction::Browse(browse) => Self { browse, ..state },
            FilterDraftAction::Query(query) => Self { query, ..state },
            // Choisir un champ suffit : la condition se choisit ensuite sur le filtre posé.
            FilterDraftAction::SelectField { path, default_operator } => Self {
                path,
                operator: default_operator,
                ready: true,
                value: FilterValue::Empty,
                step: FilterDraftStep::Operator,
                query: String::new(),
                ..state
            },
            FilterDraftAction::SelectOperator { operator, arity: FilterArity::None, .. } => {
                Self { operator: Some(operator), value: FilterValue::Empty, ready: true, query: String::new(), ..state }
            }
            FilterDraftAction::SelectOperator { operator, value, .. } => Self {
                operator: Some(operator),
                value,
                step: FilterDraftStep::Value,
                ready: false,
                query: String::new(),
                ..state
            },
            FilterDraftAction::SetValue(value) => Self { value, ..state },
            FilterDraftAction::Commit(value) => Self { value: value.unwrap_or(state.value), ready: true, ..state },
            FilterDraftAction::Back => {
                let step = match state.step {
                    FilterDraftStep::Value => FilterDraftStep::Operator,
                    FilterDraftStep::Operator => FilterDraftStep::Field,
                    FilterDraftStep::Field => return None,
                };
                Self { step, ready: false, query: String::new(), ..state }
            }
            FilterDraftAction::Goto(step) if step != state.step => {
                Self { step, ready: false, query: String::new(), ..state }
            }
            _ => state,
        })
    }

    /// Un champ suffit : ni la condition ni la valeur ne sont nécessaires.
    pub fn is_committable(&self) -> bool {
        !self.path.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picking_a_field_is_enough() {
        let draft = FilterDraft::reduce(None, FilterDraftAction::OpenCreate { browse: vec![] });
        assert!(draft.as_ref().is_some_and(|draft| !draft.is_committable()));
        let picked = FilterDraftAction::SelectField { path: vec!["name".into()], default_operator: None };
        let draft = FilterDraft::reduce(draft, picked).unwrap();
        assert!(draft.ready && draft.is_committable());
        assert_eq!(draft.step, FilterDraftStep::Operator);
    }

    #[test]
    fn back_walks_the_steps_then_closes() {
        let amend = FilterDraftAction::OpenAmend {
            rule_id: "r".into(),
            step: FilterDraftStep::Value,
            path: vec!["name".into(), "first".into()],
            operator: Some("is".into()),
            value: "Ada".into(),
            browse: None,
        };
        let draft = FilterDraft::reduce(None, amend);
        assert_eq!(draft.as_ref().unwrap().browse, ["name"]);
        let draft = FilterDraft::reduce(draft, FilterDraftAction::Back);
        let draft = FilterDraft::reduce(draft, FilterDraftAction::Back);
        assert_eq!(draft.as_ref().unwrap().step, FilterDraftStep::Field);
        assert_eq!(FilterDraft::reduce(draft, FilterDraftAction::Back), None);
    }

    #[test]
    fn an_operator_without_value_is_ready_at_once() {
        let draft = Some(FilterDraft { path: vec!["name".into()], value: "x".into(), ..FilterDraft::default() });
        let pick = |arity| FilterDraftAction::SelectOperator { operator: "o".into(), arity, value: "x".into() };
        let empty = FilterDraft::reduce(draft.clone(), pick(FilterArity::None)).unwrap();
        assert!(empty.ready && empty.value.is_empty());
        let one = FilterDraft::reduce(draft, pick(FilterArity::One)).unwrap();
        assert!(!one.ready && one.step == FilterDraftStep::Value);
    }
}
