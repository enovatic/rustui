//! Données du filtre : valeurs, requête, opérateurs, champs et options.
//! D'après `filters-types.tsx` de ReUI (MIT).

use super::FilterLabels;
use super::editors::FilterEditorProps;
use leptos::prelude::{AnyView, Callback, ViewFn};
use std::any::Any;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

// ------------------------------------------------------------------ valeurs

/// Valeur d'une règle. Des données simples : une vue enregistrée les garde telles quelles.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum FilterValue {
    /// Rien n'est encore saisi.
    #[default]
    Empty,
    Text(String),
    Number(f64),
    Bool(bool),
    /// Plusieurs choix, ou les deux bornes d'un intervalle.
    List(Vec<FilterValue>),
    /// Valeur à plusieurs parties, par exemple un montant et sa devise.
    Record(Vec<(String, FilterValue)>),
}

impl FilterValue {
    pub fn record<K: Into<String>, V: Into<FilterValue>>(parts: impl IntoIterator<Item = (K, V)>) -> Self {
        Self::Record(parts.into_iter().map(|(key, value)| (key.into(), value.into())).collect())
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }

    /// Ni valeur, ni texte : `false` et `0` sont des valeurs.
    pub fn is_blank(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Text(text) => text.is_empty(),
            _ => false,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        if let Self::Text(text) = self { Some(text) } else { None }
    }

    pub fn as_number(&self) -> Option<f64> {
        if let Self::Number(number) = self { Some(*number) } else { None }
    }

    pub fn as_bool(&self) -> Option<bool> {
        if let Self::Bool(on) = self { Some(*on) } else { None }
    }

    pub fn as_list(&self) -> Option<&[FilterValue]> {
        if let Self::List(list) = self { Some(list) } else { None }
    }

    /// Partie d'une valeur composée.
    pub fn get(&self, key: &str) -> Option<&FilterValue> {
        let Self::Record(parts) = self else { return None };
        parts.iter().find(|(name, _)| name == key).map(|(_, value)| value)
    }

    /// La valeur sous forme de liste : vide sans valeur, d'un élément pour une valeur seule.
    pub fn to_values(&self) -> Vec<FilterValue> {
        match self {
            Self::Empty => Vec::new(),
            Self::List(list) => list.clone(),
            other => vec![other.clone()],
        }
    }

    /// Les valeurs sous forme de texte, pour les rapprocher de celles des options.
    pub fn to_strings(&self) -> Vec<String> {
        self.to_values().iter().map(ToString::to_string).collect()
    }
}

impl fmt::Display for FilterValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => Ok(()),
            Self::Text(text) => f.write_str(text),
            Self::Number(number) => write!(f, "{number}"),
            Self::Bool(on) => write!(f, "{on}"),
            Self::List(list) => {
                for (at, value) in list.iter().enumerate() {
                    if at > 0 {
                        f.write_str(",")?;
                    }
                    write!(f, "{value}")?;
                }
                Ok(())
            }
            Self::Record(_) => f.write_str("[object Object]"),
        }
    }
}

impl From<&str> for FilterValue {
    fn from(text: &str) -> Self {
        Self::Text(text.to_string())
    }
}

impl From<String> for FilterValue {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<bool> for FilterValue {
    fn from(on: bool) -> Self {
        Self::Bool(on)
    }
}

macro_rules! from_numbers {
    ($($kind:ty),+) => {
        $(impl From<$kind> for FilterValue {
            fn from(number: $kind) -> Self {
                Self::Number(f64::from(number))
            }
        })+
    };
}
from_numbers!(f64, f32, i32, u32, i16, u16, i8, u8);

impl<T: Into<FilterValue>> From<Option<T>> for FilterValue {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Empty, Into::into)
    }
}

impl<T: Into<FilterValue>> From<Vec<T>> for FilterValue {
    fn from(list: Vec<T>) -> Self {
        Self::List(list.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<FilterValue>, const N: usize> From<[T; N]> for FilterValue {
    fn from(list: [T; N]) -> Self {
        Self::List(list.into_iter().map(Into::into).collect())
    }
}

// ------------------------------------------------------------------ requête

/// Lien entre les conditions d'un groupe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterCombinator {
    #[default]
    And,
    Or,
}

impl FilterCombinator {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::And => "and",
            Self::Or => "or",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::And => Self::Or,
            Self::Or => Self::And,
        }
    }
}

/// Une condition.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FilterRule {
    pub id: String,
    /// Identifiants des champs traversés, du premier niveau à celui qui est filtré.
    pub path: Vec<String>,
    /// Vide tant que la condition n'est pas choisie.
    pub operator: String,
    pub value: FilterValue,
    pub negated: bool,
}

impl FilterRule {
    pub fn new<S: Into<String>>(
        id: impl Into<String>,
        path: impl IntoIterator<Item = S>,
        operator: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            path: path.into_iter().map(Into::into).collect(),
            operator: operator.into(),
            ..Self::default()
        }
    }

    pub fn value(mut self, value: impl Into<FilterValue>) -> Self {
        self.value = value.into();
        self
    }

    pub fn negated(mut self, negated: bool) -> Self {
        self.negated = negated;
        self
    }

    /// La condition est choisie. Une règle existe dès que son champ l'est.
    pub fn is_complete(&self) -> bool {
        !self.operator.is_empty()
    }
}

/// Conditions et groupes liés par un seul opérateur. La requête elle-même en est un.
#[derive(Clone, Debug, PartialEq)]
pub struct FilterGroup {
    pub id: String,
    pub combinator: FilterCombinator,
    pub rules: Vec<FilterNode>,
}

impl Default for FilterGroup {
    fn default() -> Self {
        Self { id: "root".to_string(), combinator: FilterCombinator::And, rules: Vec::new() }
    }
}

impl FilterGroup {
    /// Requête dont toutes les conditions s'appliquent.
    pub fn new<N: Into<FilterNode>>(rules: impl IntoIterator<Item = N>) -> Self {
        Self { rules: rules.into_iter().map(Into::into).collect(), ..Self::default() }
    }

    /// Groupe à placer dans une requête.
    pub fn nested<N: Into<FilterNode>>(
        id: impl Into<String>,
        combinator: FilterCombinator,
        rules: impl IntoIterator<Item = N>,
    ) -> Self {
        Self { id: id.into(), combinator, rules: rules.into_iter().map(Into::into).collect() }
    }

    pub fn combinator(mut self, combinator: FilterCombinator) -> Self {
        self.combinator = combinator;
        self
    }
}

/// La requête : un groupe, jamais une simple liste.
pub type FilterQuery = FilterGroup;

#[derive(Clone, Debug, PartialEq)]
pub enum FilterNode {
    Rule(FilterRule),
    Group(FilterGroup),
}

impl FilterNode {
    pub fn id(&self) -> &str {
        match self {
            Self::Rule(rule) => &rule.id,
            Self::Group(group) => &group.id,
        }
    }

    pub fn as_rule(&self) -> Option<&FilterRule> {
        if let Self::Rule(rule) = self { Some(rule) } else { None }
    }

    pub fn as_group(&self) -> Option<&FilterGroup> {
        if let Self::Group(group) = self { Some(group) } else { None }
    }
}

impl From<FilterRule> for FilterNode {
    fn from(rule: FilterRule) -> Self {
        Self::Rule(rule)
    }
}

impl From<FilterGroup> for FilterNode {
    fn from(group: FilterGroup) -> Self {
        Self::Group(group)
    }
}

/// Nature d'un changement de la requête.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterChangeReason {
    Add,
    Update,
    Remove,
    Duplicate,
    Negate,
    Reorder,
    Combinator,
    Clear,
}

impl FilterChangeReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Update => "update",
            Self::Remove => "remove",
            Self::Duplicate => "duplicate",
            Self::Negate => "negate",
            Self::Reorder => "reorder",
            Self::Combinator => "combinator",
            Self::Clear => "clear",
        }
    }
}

/// Changement de la requête, demandé ou appliqué.
#[derive(Clone)]
pub struct FilterChange {
    /// La requête après le changement.
    pub query: FilterQuery,
    pub reason: FilterChangeReason,
    /// Règle concernée ; absente pour un groupe.
    pub rule: Option<FilterRule>,
    pub field: Option<Arc<FilterField>>,
}

// ------------------------------------------------------------------ opérateurs

/// Nombre de valeurs qu'un opérateur attend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterArity {
    /// « est vide » : la règle n'a pas de valeur à saisir.
    None,
    #[default]
    One,
    Many,
    /// Deux bornes.
    Range,
}

/// Un opérateur, par exemple « contient ».
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FilterOperator {
    pub value: String,
    pub label: String,
    pub arity: FilterArity,
    /// Opérateur contraire, que « Inverser » choisit.
    pub inverse: Option<String>,
    /// Absent du menu, mais compris dans une requête enregistrée.
    pub hidden: bool,
}

impl FilterOperator {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into(), ..Self::default() }
    }

    pub fn arity(mut self, arity: FilterArity) -> Self {
        self.arity = arity;
        self
    }

    pub fn inverse(mut self, inverse: impl Into<String>) -> Self {
        self.inverse = Some(inverse.into());
        self
    }

    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }
}

// ------------------------------------------------------------------ champs

/// Nature des valeurs d'un champ : elle décide des opérateurs et de l'éditeur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FilterValueType {
    #[default]
    Text,
    Number,
    Range,
    Select,
    Multiselect,
    Boolean,
}

impl FilterValueType {
    pub const ALL: &'static [Self] =
        &[Self::Text, Self::Number, Self::Range, Self::Select, Self::Multiselect, Self::Boolean];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Number => "number",
            Self::Range => "range",
            Self::Select => "select",
            Self::Multiselect => "multiselect",
            Self::Boolean => "boolean",
        }
    }
}

/// Une valeur proposée par un champ.
#[derive(Clone, Default)]
pub struct FilterOption {
    pub value: String,
    pub label: String,
    pub icon: Option<ViewFn>,
    pub description: Option<String>,
    /// Cherchés avec le libellé, jamais affichés.
    pub keywords: Vec<String>,
    pub disabled: bool,
    /// « Aucun » : la choisir retire toutes les autres, et en choisir une autre la retire.
    pub exclusive: bool,
    pub data: Option<Arc<dyn Any + Send + Sync>>,
}

impl FilterOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into(), ..Self::default() }
    }

    pub fn icon(mut self, icon: impl Into<ViewFn>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn keywords<S: Into<String>>(mut self, keywords: impl IntoIterator<Item = S>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn exclusive(mut self, exclusive: bool) -> Self {
        self.exclusive = exclusive;
        self
    }

    pub fn data<T: Any + Send + Sync>(mut self, data: T) -> Self {
        self.data = Some(Arc::new(data));
        self
    }

    /// Donnée attachée, si elle est du type demandé.
    pub fn data_as<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.data.as_deref().and_then(|data| data.downcast_ref())
    }
}

/// Ce que reçoit `load_options` avec le texte cherché.
#[derive(Clone, Debug, Default)]
pub struct FilterLoadContext {
    /// Curseur rendu par la page précédente.
    pub cursor: Option<String>,
    pub(super) aborted: Arc<AtomicBool>,
}

impl FilterLoadContext {
    /// La demande est remplacée par une autre, ou l'éditeur s'est fermé : sa réponse sera ignorée.
    pub fn is_aborted(&self) -> bool {
        self.aborted.load(Ordering::Relaxed)
    }
}

/// Réponse de `load_options`. Une simple liste d'options s'y convertit.
#[derive(Clone, Default)]
pub struct FilterLoadResult {
    pub items: Vec<FilterOption>,
    /// Curseur de la page suivante.
    pub next_cursor: Option<String>,
    /// Par défaut, la présence d'un `next_cursor`.
    pub has_more: Option<bool>,
}

impl FilterLoadResult {
    pub fn new(items: Vec<FilterOption>) -> Self {
        Self { items, ..Self::default() }
    }

    pub fn next_cursor(mut self, cursor: Option<String>) -> Self {
        self.next_cursor = cursor;
        self
    }

    pub fn has_more(mut self, has_more: bool) -> Self {
        self.has_more = Some(has_more);
        self
    }
}

impl From<Vec<FilterOption>> for FilterLoadResult {
    fn from(items: Vec<FilterOption>) -> Self {
        Self::new(items)
    }
}

/// Réponse attendue de `load_options` ; l'erreur est le message de l'échec.
pub type FilterLoadFuture = Pin<Box<dyn Future<Output = Result<FilterLoadResult, String>>>>;
/// Cherche des options à distance, page par page.
pub type FilterLoadOptions = Arc<dyn Fn(String, FilterLoadContext) -> FilterLoadFuture + Send + Sync>;
/// Réponse attendue de `resolve_values`.
pub type FilterResolveFuture = Pin<Box<dyn Future<Output = Result<Vec<FilterOption>, String>>>>;
/// Retrouve les options de valeurs enregistrées, que la recherche n'a jamais rendues.
pub type FilterResolveValues = Arc<dyn Fn(Vec<String>) -> FilterResolveFuture + Send + Sync>;
/// Dessine la valeur d'une règle.
pub type FilterValueView = Arc<dyn Fn(&FilterValueDisplay) -> AnyView + Send + Sync>;
/// Lit la valeur d'une règle à voix haute.
pub type FilterValueText = Arc<dyn Fn(&FilterValueDisplay) -> String + Send + Sync>;
/// Refuse une valeur, avec la phrase à montrer.
pub type FilterValidate = Arc<dyn Fn(&FilterValidation) -> Option<String> + Send + Sync>;
/// Éditeur de valeur.
pub type FilterEditor = Arc<dyn Fn(FilterEditorProps) -> AnyView + Send + Sync>;

/// Opérateurs propres à un champ.
#[derive(Clone)]
pub enum FilterOperators {
    List(Vec<FilterOperator>),
    From(Arc<dyn Fn(&FilterField) -> Vec<FilterOperator> + Send + Sync>),
}

/// Éditeur d'un champ : un nom du registre, ou l'éditeur lui-même.
#[derive(Clone)]
pub enum FilterEditorRef {
    Named(String),
    Custom(FilterEditor),
}

/// Ordre des lignes d'un menu d'options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterSortSelected {
    /// L'ordre de déclaration.
    #[default]
    None,
    /// Par libellé, dans chaque groupe.
    Label,
    /// L'ordre de déclaration, avec les choix épinglés à l'ouverture seulement.
    Snapshot,
}

/// Un champ sur lequel filtrer, ou une branche qui en contient.
#[derive(Clone, Default)]
pub struct FilterField {
    /// Unique parmi ses voisins.
    pub id: String,
    pub label: String,
    pub icon: Option<ViewFn>,
    pub description: Option<String>,
    /// Cherchés avec le libellé, jamais affichés.
    pub keywords: Vec<String>,
    /// Nombre affiché sur une branche ; par défaut, celui de ses champs.
    pub count: Option<usize>,
    pub fields: Vec<Arc<FilterField>>,
    /// Une branche sur laquelle on peut aussi filtrer. Le sélecteur fourni l'ignore : il ouvre les branches.
    pub selectable: bool,
    pub disabled: bool,
    pub value_type: FilterValueType,
    pub options: Option<Arc<Vec<FilterOption>>>,
    pub load_options: Option<FilterLoadOptions>,
    pub resolve_values: Option<FilterResolveValues>,
    pub operators: Option<FilterOperators>,
    pub default_operator: Option<String>,
    pub editor: Option<FilterEditorRef>,
    pub render_value: Option<FilterValueView>,
    /// Nécessaire quand la valeur n'est pas un simple texte : c'est elle que lit un lecteur d'écran.
    pub value_text: Option<FilterValueText>,
    pub placeholder: Option<String>,
    /// Affiche la recherche du menu d'options.
    pub searchable: bool,
    /// Monte les options choisies en tête du menu.
    pub pin_selected: bool,
    pub sort_selected: FilterSortSelected,
    pub validate: Option<FilterValidate>,
    /// Classes du panneau de l'éditeur, par exemple une largeur.
    pub class: Option<String>,
    pub column: Option<String>,
    pub data: Option<Arc<dyn Any + Send + Sync>>,
}

impl FilterField {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), searchable: true, ..Self::default() }
    }

    pub fn value_type(mut self, value_type: FilterValueType) -> Self {
        self.value_type = value_type;
        self
    }

    pub fn icon(mut self, icon: impl Into<ViewFn>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn keywords<S: Into<String>>(mut self, keywords: impl IntoIterator<Item = S>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// Fait du champ une branche.
    pub fn fields(mut self, fields: impl IntoIterator<Item = FilterField>) -> Self {
        self.fields = fields.into_iter().map(Arc::new).collect();
        self
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = FilterOption>) -> Self {
        self.options = Some(Arc::new(options.into_iter().collect()));
        self
    }

    pub fn load_options<F, Fut>(mut self, load: F) -> Self
    where
        F: Fn(String, FilterLoadContext) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<FilterLoadResult, String>> + 'static,
    {
        self.load_options = Some(Arc::new(move |query, context| Box::pin(load(query, context))));
        self
    }

    pub fn resolve_values<F, Fut>(mut self, resolve: F) -> Self
    where
        F: Fn(Vec<String>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Vec<FilterOption>, String>> + 'static,
    {
        self.resolve_values = Some(Arc::new(move |values| Box::pin(resolve(values))));
        self
    }

    pub fn operators(mut self, operators: impl IntoIterator<Item = FilterOperator>) -> Self {
        self.operators = Some(FilterOperators::List(operators.into_iter().collect()));
        self
    }

    pub fn operators_from(
        mut self,
        operators: impl Fn(&FilterField) -> Vec<FilterOperator> + Send + Sync + 'static,
    ) -> Self {
        self.operators = Some(FilterOperators::From(Arc::new(operators)));
        self
    }

    pub fn default_operator(mut self, operator: impl Into<String>) -> Self {
        self.default_operator = Some(operator.into());
        self
    }

    /// Éditeur du registre `editors`, par son nom.
    pub fn editor_named(mut self, name: impl Into<String>) -> Self {
        self.editor = Some(FilterEditorRef::Named(name.into()));
        self
    }

    /// Éditeur propre au champ.
    pub fn editor(mut self, editor: impl Fn(FilterEditorProps) -> AnyView + Send + Sync + 'static) -> Self {
        self.editor = Some(FilterEditorRef::Custom(Arc::new(editor)));
        self
    }

    pub fn render_value(mut self, render: impl Fn(&FilterValueDisplay) -> AnyView + Send + Sync + 'static) -> Self {
        self.render_value = Some(Arc::new(render));
        self
    }

    pub fn value_text(mut self, text: impl Fn(&FilterValueDisplay) -> String + Send + Sync + 'static) -> Self {
        self.value_text = Some(Arc::new(text));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    pub fn pin_selected(mut self, pin_selected: bool) -> Self {
        self.pin_selected = pin_selected;
        self
    }

    pub fn sort_selected(mut self, sort_selected: FilterSortSelected) -> Self {
        self.sort_selected = sort_selected;
        self
    }

    pub fn validate(mut self, validate: impl Fn(&FilterValidation) -> Option<String> + Send + Sync + 'static) -> Self {
        self.validate = Some(Arc::new(validate));
        self
    }

    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }

    pub fn column(mut self, column: impl Into<String>) -> Self {
        self.column = Some(column.into());
        self
    }

    pub fn data<T: Any + Send + Sync>(mut self, data: T) -> Self {
        self.data = Some(Arc::new(data));
        self
    }

    /// Donnée attachée, si elle est du type demandé.
    pub fn data_as<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.data.as_deref().and_then(|data| data.downcast_ref())
    }

    /// Le champ en contient d'autres.
    pub fn is_branch(&self) -> bool {
        !self.fields.is_empty()
    }

    /// Le sélecteur fourni peut choisir ce champ : les feuilles seulement, car un clic sur une branche l'ouvre.
    pub fn is_pickable(&self) -> bool {
        !self.disabled && !self.is_branch()
    }

    /// Les valeurs se choisissent au lieu de se taper.
    pub fn has_options(&self) -> bool {
        matches!(self.value_type, FilterValueType::Select | FilterValueType::Multiselect)
            || self.options.as_ref().is_some_and(|options| !options.is_empty())
            || self.load_options.is_some()
    }
}

// ------------------------------------------------------------------ affichage et contrôle

/// Ce que reçoivent `render_value` et `value_text`.
#[derive(Clone)]
pub struct FilterValueDisplay {
    pub value: FilterValue,
    pub values: Vec<FilterValue>,
    pub field: Arc<FilterField>,
    pub operator: FilterOperator,
    /// Options retrouvées derrière les valeurs ; il en manque tant qu'elles se chargent.
    pub options: Vec<FilterOption>,
    pub labels: FilterLabels,
}

/// Ce que reçoit `validate`, une fois la valeur complète.
#[derive(Clone)]
pub struct FilterValidation {
    pub value: FilterValue,
    pub values: Vec<FilterValue>,
    pub field: Arc<FilterField>,
    pub operator: FilterOperator,
    pub rule: FilterRule,
    pub labels: FilterLabels,
}

/// Pourquoi une requête ne peut pas être exécutée telle quelle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterIssueReason {
    MissingOperator,
    MissingValue,
    IncompleteRange,
    ReversedRange,
    EmptyGroup,
    /// Refusée par `validate`.
    Custom,
}

/// Partie de la ligne à corriger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterIssueColumn {
    Operator,
    Value,
    Group,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterIssue {
    pub node_id: String,
    pub column: FilterIssueColumn,
    pub reason: FilterIssueReason,
    /// Phrase de `validate`.
    pub message: Option<String>,
}

impl FilterIssue {
    /// Phrase à montrer.
    pub fn label(&self, labels: &FilterLabels) -> String {
        if let Some(message) = self.message.as_ref().filter(|message| !message.is_empty()) {
            return message.clone();
        }
        match self.reason {
            FilterIssueReason::MissingOperator => labels.issue_operator,
            FilterIssueReason::IncompleteRange => labels.issue_range,
            FilterIssueReason::ReversedRange => labels.issue_range_order,
            FilterIssueReason::EmptyGroup => labels.issue_empty_group,
            FilterIssueReason::MissingValue | FilterIssueReason::Custom => labels.issue_value,
        }
        .to_string()
    }
}

/// Ce que reçoit `render_empty`.
#[derive(Clone)]
pub struct FilterEmptyState {
    pub labels: FilterLabels,
    pub read_only: bool,
    /// Le constructeur est posé dans la page.
    pub inline: bool,
    pub add_filter: Callback<()>,
    pub add_group: Callback<()>,
}
