//! Opérateurs par nature de valeur. D'après `filters-operators.tsx` de ReUI (MIT).

use super::types::*;

/// Textes d'opérateurs à remplacer, par exemple `&[("is", "est"), ("is_not", "n'est pas")]`.
pub type FilterOperatorLabels = &'static [(&'static str, &'static str)];

/// Les textes anglais d'origine.
pub const DEFAULT_FILTER_OPERATOR_LABELS: FilterOperatorLabels = &[
    ("contains", "contains"),
    ("not_contains", "does not contain"),
    ("starts_with", "starts with"),
    ("ends_with", "ends with"),
    ("is", "is"),
    ("is_not", "is not"),
    ("is_any_of", "is any of"),
    ("is_none_of", "is none of"),
    ("has_any_of", "has any of"),
    ("has_all_of", "has all of"),
    ("has_none_of", "has none of"),
    ("eq", "equals"),
    ("neq", "does not equal"),
    ("gt", "is greater than"),
    ("gte", "is greater than or equal to"),
    ("lt", "is less than"),
    ("lte", "is less than or equal to"),
    ("between", "is between"),
    ("not_between", "is not between"),
    ("is_before", "is before"),
    ("is_after", "is after"),
    ("is_on_or_before", "is on or before"),
    ("is_on_or_after", "is on or after"),
    ("empty", "is empty"),
    ("not_empty", "is not empty"),
];

/// Valeur, nombre de valeurs attendues et opérateur contraire.
type Entry = (&'static str, FilterArity, Option<&'static str>);

const EMPTY: Entry = ("empty", FilterArity::None, Some("not_empty"));
const NOT_EMPTY: Entry = ("not_empty", FilterArity::None, Some("empty"));
const IS: Entry = ("is", FilterArity::One, Some("is_not"));
const IS_NOT: Entry = ("is_not", FilterArity::One, Some("is"));
const BETWEEN: Entry = ("between", FilterArity::Range, Some("not_between"));
const NOT_BETWEEN: Entry = ("not_between", FilterArity::Range, Some("between"));

fn entries(value_type: FilterValueType) -> &'static [Entry] {
    use FilterArity::{Many, One};
    match value_type {
        FilterValueType::Text => &[
            ("contains", One, Some("not_contains")),
            ("not_contains", One, Some("contains")),
            ("starts_with", One, None),
            ("ends_with", One, None),
            IS,
            IS_NOT,
            EMPTY,
            NOT_EMPTY,
        ],
        FilterValueType::Number => &[
            ("eq", One, Some("neq")),
            ("neq", One, Some("eq")),
            ("gt", One, Some("lte")),
            ("gte", One, Some("lt")),
            ("lt", One, Some("gte")),
            ("lte", One, Some("gt")),
            BETWEEN,
            NOT_BETWEEN,
            EMPTY,
            NOT_EMPTY,
        ],
        FilterValueType::Range => &[BETWEEN, NOT_BETWEEN, EMPTY, NOT_EMPTY],
        FilterValueType::Select => &[
            IS,
            IS_NOT,
            ("is_any_of", Many, Some("is_none_of")),
            ("is_none_of", Many, Some("is_any_of")),
            EMPTY,
            NOT_EMPTY,
        ],
        FilterValueType::Multiselect => &[
            ("has_any_of", Many, Some("has_none_of")),
            ("has_all_of", Many, None),
            ("has_none_of", Many, Some("has_any_of")),
            EMPTY,
            NOT_EMPTY,
        ],
        FilterValueType::Boolean => &[IS, IS_NOT, EMPTY, NOT_EMPTY],
    }
}

/// Opérateurs fournis pour une nature de valeur, avec les textes donnés par-dessus ceux d'origine.
pub fn filter_operators(value_type: FilterValueType, labels: FilterOperatorLabels) -> Vec<FilterOperator> {
    let label = |value: &str| {
        labels
            .iter()
            .chain(DEFAULT_FILTER_OPERATOR_LABELS)
            .find(|(name, _)| *name == value)
            .map_or_else(|| value.to_string(), |(_, label)| (*label).to_string())
    };
    entries(value_type)
        .iter()
        .map(|(value, arity, inverse)| FilterOperator {
            value: (*value).to_string(),
            label: label(value),
            arity: *arity,
            inverse: inverse.map(str::to_string),
            hidden: false,
        })
        .collect()
}

/// Les opérateurs d'un champ : les siens, sinon ceux de sa nature.
pub fn resolve_filter_operators(field: &FilterField, labels: FilterOperatorLabels) -> Vec<FilterOperator> {
    match &field.operators {
        Some(FilterOperators::List(list)) => list.clone(),
        Some(FilterOperators::From(operators)) => operators(field),
        None => filter_operators(field.value_type, labels),
    }
}

/// Un opérateur par sa valeur ; rien pour une valeur vide.
pub fn find_filter_operator<'a>(operators: &'a [FilterOperator], value: &str) -> Option<&'a FilterOperator> {
    operators.iter().find(|operator| !value.is_empty() && operator.value == value)
}

pub(super) fn arity_of(operator: Option<&FilterOperator>) -> FilterArity {
    operator.map_or(FilterArity::One, |operator| operator.arity)
}

/// L'opérateur de départ d'un champ : celui qu'il nomme s'il le propose, sinon le premier visible.
pub fn default_filter_operator(field: &FilterField, operators: &[FilterOperator]) -> Option<String> {
    let named = field.default_operator.as_deref().and_then(|value| find_filter_operator(operators, value));
    named
        .or_else(|| operators.iter().find(|operator| !operator.hidden))
        .or_else(|| operators.first())
        .map(|operator| operator.value.clone())
}

/// Inverse une règle : l'opérateur contraire s'il existe, sinon la négation de la règle.
pub fn negate_filter_operator(
    operator: Option<&FilterOperator>,
    operators: &[FilterOperator],
    negated: bool,
) -> (Option<String>, bool) {
    let inverse = operator.and_then(|o| o.inverse.as_deref()).and_then(|value| find_filter_operator(operators, value));
    match inverse {
        Some(inverse) => (Some(inverse.value.clone()), negated),
        None => (operator.map(|operator| operator.value.clone()), !negated),
    }
}

/// Adapte la valeur quand l'opérateur en attend un autre nombre : élargir garde le choix, réduire garde le premier.
pub fn coerce_filter_value(
    value: FilterValue,
    from: Option<&FilterOperator>,
    to: Option<&FilterOperator>,
) -> FilterValue {
    let next = arity_of(to);
    if next == FilterArity::None {
        return FilterValue::Empty;
    }
    if value.is_empty() || arity_of(from) == next {
        return value;
    }
    let mut values = value.to_values().into_iter();
    match next {
        FilterArity::Many => FilterValue::List(values.collect()),
        FilterArity::Range => {
            FilterValue::List(vec![values.next().unwrap_or_default(), values.next().unwrap_or_default()])
        }
        _ => values.next().unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_inverse_is_offered() {
        for value_type in FilterValueType::ALL {
            let operators = filter_operators(*value_type, &[]);
            for operator in &operators {
                assert_ne!(operator.label, "", "{}", operator.value);
                if let Some(inverse) = &operator.inverse {
                    assert!(find_filter_operator(&operators, inverse).is_some(), "{inverse}");
                }
            }
        }
    }

    #[test]
    fn labels_replace_one_operator_at_a_time() {
        let operators = filter_operators(FilterValueType::Boolean, &[("is", "est")]);
        let labels: Vec<&str> = operators.iter().map(|operator| operator.label.as_str()).collect();
        assert_eq!(labels, ["est", "is not", "is empty", "is not empty"]);
    }

    #[test]
    fn negation_prefers_the_inverse() {
        let operators = filter_operators(FilterValueType::Text, &[]);
        let contains = find_filter_operator(&operators, "contains");
        assert_eq!(negate_filter_operator(contains, &operators, false), (Some("not_contains".into()), false));
        let starts = find_filter_operator(&operators, "starts_with");
        assert_eq!(negate_filter_operator(starts, &operators, false), (Some("starts_with".into()), true));
    }

    #[test]
    fn values_follow_the_arity() {
        let of = |arity| FilterOperator::new("x", "x").arity(arity);
        let (one, many, range, none) =
            (of(FilterArity::One), of(FilterArity::Many), of(FilterArity::Range), of(FilterArity::None));
        let coerce = |value: FilterValue, from, to| coerce_filter_value(value, Some(from), Some(to));
        assert_eq!(coerce("a".into(), &one, &many), ["a"].into());
        assert_eq!(coerce(["a", "b"].into(), &many, &one), "a".into());
        assert_eq!(coerce(5.into(), &one, &range), FilterValue::List(vec![5.into(), FilterValue::Empty]));
        assert_eq!(coerce("a".into(), &one, &none), FilterValue::Empty);
    }
}
