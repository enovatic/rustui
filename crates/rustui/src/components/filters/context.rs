//! État partagé par les pièces du filtre. D'après `filters-context.tsx` et `filters.tsx` de ReUI (MIT).
//!
//! Toute modification de la requête passe par [`FiltersHandle::emit`] : c'est là que `disabled`, `read_only` et
//! `on_before_query_change` peuvent la refuser.

use super::draft::{FilterDraft, FilterDraftAction, FilterDraftStep};
use super::index::FilterIndex;
use super::labels::FilterLabels;
use super::operators::*;
use super::types::*;
use crate::components::cascader::CascaderCollapse;
use crate::components::{ButtonSize, ButtonVariant};
use leptos::prelude::*;
use std::collections::{HashMap, HashSet};
use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

/// Densité de la barre, puces comprises.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterSize {
    Sm,
    #[default]
    Default,
}

impl FilterSize {
    pub const ALL: &'static [Self] = &[Self::Sm, Self::Default];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
        }
    }

    /// Taille d'un bouton avec un texte.
    pub fn button(self) -> ButtonSize {
        match self {
            Self::Sm => ButtonSize::Sm,
            Self::Default => ButtonSize::Default,
        }
    }

    /// Taille d'un bouton réduit à son icône, qui fixe aussi la hauteur des puces.
    pub fn icon(self) -> ButtonSize {
        match self {
            Self::Sm => ButtonSize::IconSm,
            Self::Default => ButtonSize::Icon,
        }
    }
}

/// Habillage de la requête.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FiltersVariant {
    /// Une rangée de puces, toutes liées par « et ».
    #[default]
    Basic,
    /// Un constructeur en lignes, avec des groupes et leur lien.
    Advanced,
}

/// Partie d'une puce ou d'une ligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FilterSegment {
    Combinator,
    Field,
    Operator,
    Value,
    Add,
    Menu,
    Ungroup,
    Remove,
    Drag,
}

impl FilterSegment {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Combinator => "combinator",
            Self::Field => "field",
            Self::Operator => "operator",
            Self::Value => "value",
            Self::Add => "add",
            Self::Menu => "menu",
            Self::Ungroup => "ungroup",
            Self::Remove => "remove",
            Self::Drag => "drag",
        }
    }
}

/// Élément qui tient l'unique arrêt de tabulation de la barre.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilterFocus {
    pub id: Option<String>,
    pub segment: Option<FilterSegment>,
    /// Ouvre la surface de cette partie, au lieu d'y poser seulement le focus.
    pub auto_open: bool,
}

/// Schéma partagé ; deux versions ne sont égales que si elles sont la même.
#[derive(Clone, Default)]
pub struct SharedIndex(Arc<FilterIndex>);

impl PartialEq for SharedIndex {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Deref for SharedIndex {
    type Target = FilterIndex;

    fn deref(&self) -> &FilterIndex {
        &self.0
    }
}

/// Champ partagé ; égal à lui-même seulement.
#[derive(Clone)]
pub(super) struct FieldRef(pub Arc<FilterField>);

impl PartialEq for FieldRef {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// Options déjà rencontrées, par champ puis par valeur : l'affichage d'une puce et son éditeur les partagent.
#[derive(Clone, Copy)]
pub(super) struct Resolution {
    known: StoredValue<HashMap<String, HashMap<String, FilterOption>>>,
    claimed: StoredValue<HashSet<(String, String)>>,
    version: RwSignal<usize>,
}

impl Resolution {
    fn new() -> Self {
        Self {
            known: StoredValue::new(HashMap::new()),
            claimed: StoredValue::new(HashSet::new()),
            version: RwSignal::new(0),
        }
    }

    /// Suit l'arrivée de nouvelles options.
    pub fn track(self) {
        self.version.track();
    }

    pub fn get(self, field: &str, value: &str) -> Option<FilterOption> {
        self.known.with_value(|known| known.get(field)?.get(value).cloned())
    }

    pub fn set(self, field: &str, options: &[FilterOption]) {
        let landed = self.known.try_update_value(|known| {
            let known = known.entry(field.to_string()).or_default();
            let before = known.len();
            known.extend(options.iter().map(|option| (option.value.clone(), option.clone())));
            known.len() > before
        });
        if landed == Some(true) {
            self.version.update(|version| *version += 1);
        }
    }

    /// Réserve les valeurs à résoudre et rend celles que personne n'a encore demandées. Une valeur que la réponse
    /// ignore reste réservée : elle n'est pas redemandée sans fin.
    pub fn claim(self, field: &str, values: Vec<String>) -> Vec<String> {
        let unknown = values.into_iter().filter(|value| self.get(field, value).is_none()).collect::<Vec<_>>();
        self.claimed
            .try_update_value(|claimed| {
                unknown.into_iter().filter(|value| claimed.insert((field.to_string(), value.clone()))).collect()
            })
            .unwrap_or_default()
    }

    /// Libère les valeurs d'une demande en échec : un prochain affichage la retente.
    pub fn release(self, field: &str, values: &[String]) {
        self.claimed.try_update_value(|claimed| {
            for value in values {
                claimed.remove(&(field.to_string(), value.clone()));
            }
        });
    }
}

/// Rendus remplacés par l'appelant.
#[derive(Clone, Default)]
pub(super) struct Renders {
    pub value: Option<FilterValueView>,
    pub chip: Option<FilterChipView>,
    pub empty: Option<FilterEmptyView>,
}

/// Remplace une puce entière.
pub type FilterChipView = Arc<dyn Fn(FilterRule) -> AnyView + Send + Sync>;
/// Remplace l'état vide du constructeur.
pub type FilterEmptyView = Arc<dyn Fn(FilterEmptyState) -> AnyView + Send + Sync>;

/// Accès à la requête et à ses commandes, depuis toute pièce placée dans [`super::Filters`]. Voir [`use_filters`].
#[derive(Clone, Copy)]
pub struct FiltersHandle {
    pub(super) external: Signal<Option<FilterQuery>>,
    pub(super) internal: RwSignal<FilterQuery>,
    pub(super) on_change: Option<Callback<FilterChange>>,
    pub(super) on_before: Option<Callback<FilterChange, bool>>,
    pub(super) query: Memo<FilterQuery>,
    pub(super) index: Memo<SharedIndex>,
    pub labels: Signal<FilterLabels>,
    pub(super) operator_labels: Signal<FilterOperatorLabels>,
    pub(super) editors: StoredValue<HashMap<String, FilterEditor>>,
    pub size: Signal<FilterSize>,
    pub disabled: Signal<bool>,
    pub read_only: Signal<bool>,
    pub variant: Signal<FiltersVariant>,
    pub(super) menu_class: MaybeProp<String>,
    pub(super) field_picker_class: MaybeProp<String>,
    pub(super) convert: Option<Callback<()>>,
    pub(super) path_collapse: CascaderCollapse,
    pub(super) max_path_segments: usize,
    pub(super) reorderable: Signal<bool>,
    pub(super) renders: StoredValue<Renders>,
    pub(super) resolution: Resolution,
    pub(super) focus: RwSignal<FilterFocus>,
    /// Règles dont la valeur a été saisie : elles seules montrent leur défaut.
    pub(super) touched: RwSignal<HashSet<String>>,
    /// Règles ajoutées dont le champ reste à choisir.
    pub(super) pending: RwSignal<HashSet<String>>,
    draft: RwSignal<Option<FilterDraft>>,
    /// Le panneau d'ajout se ferme sans animation : le menu de la nouvelle puce prend sa place.
    pub(super) instant_exit: RwSignal<bool>,
    /// Numéro et texte de la dernière annonce : le numéro fait relire une phrase répétée.
    pub(super) announced: RwSignal<(usize, String)>,
}

/// Réglages transmis par [`super::Filters`].
pub(super) struct Config {
    pub fields: Signal<Vec<FilterField>>,
    pub query: MaybeProp<FilterQuery>,
    pub default_query: FilterQuery,
    pub on_change: Option<Callback<FilterChange>>,
    pub on_before: Option<Callback<FilterChange, bool>>,
    pub labels: Signal<FilterLabels>,
    pub operator_labels: Signal<FilterOperatorLabels>,
    pub editors: HashMap<String, FilterEditor>,
    pub size: Signal<FilterSize>,
    pub disabled: Signal<bool>,
    pub read_only: Signal<bool>,
    pub variant: Signal<FiltersVariant>,
    pub menu_class: MaybeProp<String>,
    pub field_picker_class: MaybeProp<String>,
    pub convert: Option<Callback<()>>,
    pub path_collapse: CascaderCollapse,
    pub max_path_segments: usize,
    pub reorderable: Signal<bool>,
    pub renders: Renders,
}

/// Le filtre qui entoure ce composant.
///
/// # Panics
/// Hors de [`super::Filters`].
pub fn use_filters() -> FiltersHandle {
    expect_context::<FiltersHandle>()
}

impl FiltersHandle {
    pub(super) fn new(config: Config) -> Self {
        let external = Signal::derive(move || config.query.get());
        let internal = RwSignal::new(config.default_query);
        let query = Memo::new(move |_| external.get().unwrap_or_else(|| internal.get()));
        let fields = config.fields;
        let handle = Self {
            external,
            internal,
            on_change: config.on_change,
            on_before: config.on_before,
            query,
            index: Memo::new(move |_| SharedIndex(Arc::new(fields.with(|fields| FilterIndex::new(fields))))),
            labels: config.labels,
            operator_labels: config.operator_labels,
            editors: StoredValue::new(config.editors),
            size: config.size,
            disabled: config.disabled,
            read_only: config.read_only,
            variant: config.variant,
            menu_class: config.menu_class,
            field_picker_class: config.field_picker_class,
            convert: config.convert,
            path_collapse: config.path_collapse,
            max_path_segments: config.max_path_segments,
            reorderable: config.reorderable,
            renders: StoredValue::new(config.renders),
            resolution: Resolution::new(),
            focus: RwSignal::new(FilterFocus::default()),
            touched: RwSignal::new(HashSet::new()),
            pending: RwSignal::new(HashSet::new()),
            draft: RwSignal::new(None),
            instant_exit: RwSignal::new(false),
            announced: RwSignal::new((0, String::new())),
        };
        // L'arrêt de tabulation ne reste pas sur un élément disparu, même quand l'appelant change la requête.
        Effect::new(move |_| {
            query.with(|query| {
                let gone =
                    handle.focus.with_untracked(|focus| focus.id.as_ref().is_some_and(|id| query.find(id).is_none()));
                if gone {
                    handle.focus.set(FilterFocus::default());
                }
            });
        });
        handle
    }

    // -------------------------------------------------------------- lecture

    pub fn query(self) -> FilterQuery {
        self.query.get()
    }

    pub fn query_untracked(self) -> FilterQuery {
        self.query.get_untracked()
    }

    pub fn index(self) -> SharedIndex {
        self.index.get()
    }

    pub(super) fn index_untracked(self) -> SharedIndex {
        self.index.get_untracked()
    }

    pub fn rule_count(self) -> usize {
        self.query.with(FilterQuery::count_rules)
    }

    /// Filtre en cours de création.
    pub fn draft(self) -> Option<FilterDraft> {
        self.draft.get()
    }

    /// Élément qui tient l'arrêt de tabulation.
    pub fn focus(self) -> FilterFocus {
        self.focus.get()
    }

    pub fn set_focus(self, id: &str, segment: Option<FilterSegment>, auto_open: bool) {
        let next = FilterFocus { id: Some(id.to_string()), segment, auto_open };
        if self.focus.try_with_untracked(|focus| *focus != next) == Some(true) {
            self.focus.set(next);
        }
    }

    /// Opérateurs d'un champ, avec les textes de ce filtre.
    pub fn operators(self, field: &FilterField) -> Vec<FilterOperator> {
        resolve_filter_operators(field, self.operator_labels.get())
    }

    /// Éditeur d'un champ pour un opérateur : celui du champ, sinon celui que veut le nombre de valeurs, sinon
    /// celui de la nature du champ. Aucun pour un opérateur sans valeur.
    pub fn editor(self, field: &FilterField, operator: Option<&FilterOperator>) -> Option<FilterEditor> {
        let named = |name: &str| self.editors.with_value(|editors| editors.get(name).cloned());
        match &field.editor {
            Some(FilterEditorRef::Custom(editor)) => return Some(editor.clone()),
            Some(FilterEditorRef::Named(name)) => {
                if let Some(editor) = named(name) {
                    return Some(editor);
                }
            }
            None => {}
        }
        match arity_of(operator) {
            FilterArity::None => return None,
            FilterArity::Range => return named("range"),
            FilterArity::Many if field.options.is_some() || field.load_options.is_some() => {
                return named("multiselect");
            }
            _ => {}
        }
        named(field.value_type.as_str()).or_else(|| named("text"))
    }

    /// Ce qui empêche d'exécuter la requête telle quelle.
    pub fn issues(self) -> Vec<FilterIssue> {
        let index = self.index();
        let labels = self.labels.get();
        let operator = |rule: &FilterRule| {
            let field = index.field(&rule.path)?;
            Some((field.clone(), self.operators(field)))
        };
        let arity = |rule: &FilterRule| {
            let (_, operators) = operator(rule)?;
            Some(arity_of(find_filter_operator(&operators, &rule.operator)))
        };
        let validate = |rule: &FilterRule| {
            let (field, operators) = operator(rule)?;
            let validate = field.validate.clone()?;
            validate(&FilterValidation {
                value: rule.value.clone(),
                values: rule.value.to_values(),
                operator: find_filter_operator(&operators, &rule.operator)?.clone(),
                rule: rule.clone(),
                field,
                labels,
            })
        };
        self.query.with(|query| query.issues(&arity, &validate))
    }

    // -------------------------------------------------------------- verrou

    /// Aucune modification n'est acceptée. `read_only` garde la navigation au clavier, `disabled` la retire.
    pub fn is_locked(self) -> bool {
        self.disabled.get() || self.read_only.get()
    }

    pub(super) fn is_locked_untracked(self) -> bool {
        self.disabled.get_untracked() || self.read_only.get_untracked()
    }

    /// Attributs d'une commande qui reste atteignable pendant la lecture seule.
    pub(super) fn read_only_attrs(self) -> [(&'static str, Signal<Option<String>>); 2] {
        let mark = move |value: &'static str| {
            Signal::derive(move || (self.read_only.get() && !self.disabled.get()).then(|| value.to_string()))
        };
        [("aria-disabled", mark("true")), ("data-readonly", mark(""))]
    }

    // -------------------------------------------------------------- modification

    /// Soumet une nouvelle requête ; rend `false` quand elle est refusée.
    fn emit(self, next: FilterQuery, reason: FilterChangeReason, rule: Option<FilterRule>) -> bool {
        if self.is_locked_untracked() {
            return false;
        }
        let field = rule.as_ref().and_then(|rule| self.index_untracked().field(&rule.path).cloned());
        let change = FilterChange { query: next, reason, rule, field };
        if self.on_before.is_some_and(|before| !before.run(change.clone())) {
            return false;
        }
        if self.external.with_untracked(Option::is_none) {
            self.internal.set(change.query.clone());
        }
        if let Some(on_change) = self.on_change {
            on_change.run(change);
        }
        true
    }

    /// Fait lire une phrase par la zone d'annonce de la barre.
    pub fn announce(self, message: String) {
        if !message.is_empty() {
            self.announced.update(|(seq, text)| {
                *seq += 1;
                *text = message;
            });
        }
    }

    fn texts(self) -> FilterLabels {
        self.labels.get_untracked()
    }

    fn announce_count(self, next: &FilterQuery) {
        self.announce((self.texts().count_announcement)(next.count_rules()));
    }

    /// Identifiant neuf pour une règle ou un groupe.
    pub fn next_id(self) -> String {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        format!("rustui-f{}", NEXT.fetch_add(1, Ordering::Relaxed))
    }

    /// Ajoute une règle à un groupe, la racine par défaut.
    pub fn add_rule(self, rule: FilterRule, parent: Option<&str>) {
        let Some(next) = self.query_untracked().with_node(rule.clone().into(), parent, None) else { return };
        if self.emit(next.clone(), FilterChangeReason::Add, Some(rule)) {
            self.announce_count(&next);
        }
    }

    /// Ajoute un groupe vide et rend son identifiant ; `None` en cas de refus.
    pub fn add_group(self, parent: Option<&str>, combinator: FilterCombinator) -> Option<String> {
        if self.is_locked_untracked() {
            return None;
        }
        let id = self.next_id();
        let group = FilterGroup::nested(id.clone(), combinator, Vec::<FilterNode>::new());
        let next = self.query_untracked().with_node(group.into(), parent, None)?;
        if !self.emit(next, FilterChangeReason::Add, None) {
            return None;
        }
        self.announce((self.texts().group_announcement)(true));
        Some(id)
    }

    /// Change le champ d'une règle, avec un nouvel opérateur et sans valeur.
    pub fn set_rule_field(self, id: &str, path: Vec<String>, operator: String) {
        self.update(id, |rule| {
            rule.path = path;
            rule.operator = operator;
            rule.value = FilterValue::Empty;
        });
        self.untouch(id);
    }

    /// Change l'opérateur d'une règle, et sa valeur en conséquence.
    pub fn set_rule_operator(self, id: &str, operator: String, value: FilterValue) {
        self.touch(id);
        self.update(id, |rule| {
            rule.operator = operator;
            rule.value = value;
        });
    }

    pub fn set_rule_value(self, id: &str, value: FilterValue) {
        self.touch(id);
        self.update(id, |rule| rule.value = value);
    }

    fn touch(self, id: &str) {
        if !self.is_locked_untracked() && self.touched.with_untracked(|touched| !touched.contains(id)) {
            self.touched.update(|touched| {
                touched.insert(id.to_string());
            });
        }
    }

    fn untouch(self, id: &str) {
        if !self.is_locked_untracked() && self.touched.with_untracked(|touched| touched.contains(id)) {
            self.touched.update(|touched| {
                touched.remove(id);
            });
        }
    }

    fn update(self, id: &str, update: impl FnOnce(&mut FilterRule)) {
        let Some(next) = self.query_untracked().with_rule(id, update) else { return };
        let rule = next.find_rule(id).cloned();
        self.emit(next, FilterChangeReason::Update, rule);
    }

    /// Retire une règle ou un groupe, et les groupes que ce retrait vide.
    pub fn remove(self, id: &str) {
        let current = self.query_untracked();
        let removed = current.find_rule(id).cloned();
        let Some(next) = current.without(id) else { return };
        let rule = removed.is_some();
        if !self.emit(next.clone(), FilterChangeReason::Remove, removed) {
            return;
        }
        if rule {
            self.announce_count(&next);
        } else {
            self.announce((self.texts().group_announcement)(false));
        }
    }

    pub fn duplicate(self, id: &str) {
        let current = self.query_untracked();
        let Some(next) = current.with_duplicate(id, &mut || self.next_id()) else { return };
        if self.emit(next.clone(), FilterChangeReason::Duplicate, current.find_rule(id).cloned()) {
            self.announce_count(&next);
        }
    }

    /// Inverse une règle : l'opérateur contraire s'il existe, sinon sa négation.
    pub fn negate(self, id: &str) {
        let current = self.query_untracked();
        let Some(rule) = current.find_rule(id) else { return };
        let index = self.index_untracked();
        let Some(field) = index.field(&rule.path) else { return };
        let operators = untrack(|| self.operators(field));
        let (operator, negated) =
            negate_filter_operator(find_filter_operator(&operators, &rule.operator), &operators, rule.negated);
        let next = current.with_rule(id, |rule| {
            rule.operator = operator.unwrap_or_else(|| rule.operator.clone());
            rule.negated = negated;
        });
        let Some(next) = next else { return };
        let rule = next.find_rule(id).cloned();
        self.emit(next, FilterChangeReason::Negate, rule);
    }

    /// Titre d'un groupe : ce que sa requête veut dire.
    pub(super) fn headline(labels: &FilterLabels, combinator: FilterCombinator) -> &'static str {
        match combinator {
            FilterCombinator::And => labels.group_all,
            FilterCombinator::Or => labels.group_any,
        }
    }

    /// Dit où un élément est arrivé ; `from` est son ancien groupe.
    fn announce_place(self, next: &FilterQuery, id: &str, from: Option<&str>) {
        let Some((node, parent, at)) = next.located(id) else { return };
        let labels = self.texts();
        let label = match &node {
            FilterNode::Rule(rule) => self.index_untracked().format_path(&rule.path, labels.path_separator),
            FilterNode::Group(group) => Self::headline(&labels, group.combinator).to_string(),
        };
        let (position, total) = (at + 1, parent.rules.len());
        self.announce(if from.is_some_and(|from| from != parent.id) {
            let destination =
                if parent.id == next.id { labels.filters_label } else { Self::headline(&labels, parent.combinator) };
            (labels.move_announcement)(&label, destination, position, total)
        } else {
            (labels.reorder_announcement)(&label, position, total)
        });
    }

    /// Déplace un élément dans son groupe.
    pub fn move_by(self, id: &str, delta: isize) {
        let Some(next) = self.query_untracked().with_moved(id, delta) else { return };
        if self.emit(next.clone(), FilterChangeReason::Reorder, next.find_rule(id).cloned()) {
            self.announce_place(&next, id, None);
        }
    }

    /// Déplace un élément vers un groupe.
    pub fn move_to(self, id: &str, parent: &str, index: usize) {
        let current = self.query_untracked();
        let from = current.find(id).and_then(|found| found.parent).map(|parent| parent.id.clone());
        let Some(next) = current.with_moved_to(id, parent, index) else { return };
        if self.emit(next.clone(), FilterChangeReason::Reorder, next.find_rule(id).cloned()) {
            self.announce_place(&next, id, from.as_deref());
        }
    }

    /// Copie un élément dans un groupe, à une place donnée.
    pub fn copy_to(self, id: &str, parent: &str, index: usize) {
        let current = self.query_untracked();
        if self.is_locked_untracked() {
            return;
        }
        let Some(next) = current.with_copy_to(id, parent, index, &mut || self.next_id()) else { return };
        if self.emit(next.clone(), FilterChangeReason::Duplicate, current.find_rule(id).cloned()) {
            self.announce_count(&next);
        }
    }

    /// Enferme un élément dans un nouveau groupe.
    pub fn wrap(self, id: &str, combinator: FilterCombinator) {
        let Some(next) = self.query_untracked().with_wrapped(id, &self.next_id(), combinator) else { return };
        if self.emit(next.clone(), FilterChangeReason::Add, next.find_rule(id).cloned()) {
            self.announce((self.texts().group_announcement)(true));
        }
    }

    /// Remplace un groupe par ce qu'il contient.
    pub fn unwrap_group(self, id: &str) {
        let Some(next) = self.query_untracked().with_unwrapped(id) else { return };
        if self.emit(next, FilterChangeReason::Remove, None) {
            self.announce((self.texts().group_announcement)(false));
        }
    }

    pub fn set_combinator(self, group: &str, combinator: FilterCombinator) {
        let Some(next) = self.query_untracked().with_combinator(group, combinator) else { return };
        if self.emit(next, FilterChangeReason::Combinator, None) {
            self.announce(Self::headline(&self.texts(), combinator).to_string());
        }
    }

    pub fn toggle_combinator(self, group: &str) {
        let Some(combinator) = self.query_untracked().find_group(group).map(|group| group.combinator) else { return };
        self.set_combinator(group, combinator.toggled());
    }

    /// Retire toutes les règles.
    pub fn clear(self) {
        let Some(next) = self.query_untracked().cleared() else { return };
        if self.emit(next, FilterChangeReason::Clear, None) {
            self.announce((self.texts().count_announcement)(0));
        }
    }

    // -------------------------------------------------------------- création

    pub fn open_create(self) {
        self.dispatch_draft(FilterDraftAction::OpenCreate { browse: Vec::new() });
    }

    /// Reprend une règle à une étape donnée.
    pub fn open_amend(self, id: &str, step: FilterDraftStep) {
        let Some(rule) = self.query_untracked().find_rule(id).cloned() else { return };
        self.dispatch_draft(FilterDraftAction::OpenAmend {
            rule_id: rule.id,
            step,
            path: rule.path,
            operator: Some(rule.operator),
            value: rule.value,
            browse: None,
        });
    }

    pub fn close_draft(self) {
        self.dispatch_draft(FilterDraftAction::Close);
    }

    /// Fait avancer le filtre en cours. Dès qu'il est prêt, il rejoint la requête et la création se ferme.
    pub fn dispatch_draft(self, action: FilterDraftAction) {
        if action != FilterDraftAction::Close && self.is_locked_untracked() {
            return;
        }
        if matches!(action, FilterDraftAction::OpenCreate { .. }) {
            self.instant_exit.set(false);
        }
        let draft = FilterDraft::reduce(self.draft.get_untracked(), action);
        let Some(ready) = draft.clone().filter(|draft| draft.ready && draft.is_committable()) else {
            self.draft.set(draft);
            return;
        };
        match ready.rule_id {
            Some(id) => {
                self.untouch(&id);
                self.update(&id, |rule| {
                    rule.path = ready.path;
                    rule.operator = ready.operator.unwrap_or_default();
                    rule.value = ready.value;
                });
            }
            None => {
                self.instant_exit.set(true);
                let id = self.next_id();
                // Sans opérateur : la puce demande sa condition et ouvre son menu.
                self.add_rule(FilterRule::new(id.clone(), ready.path, ""), None);
                if self.query_untracked().find(&id).is_some() {
                    self.set_focus(&id, Some(FilterSegment::Operator), true);
                }
            }
        }
        self.draft.set(None);
    }
}

/// Classes d'un bouton dont la taille suit celle de la barre.
pub(super) fn sized_button(
    variant: ButtonVariant,
    size: impl Fn() -> ButtonSize + Send + Sync + 'static,
) -> Signal<String> {
    Signal::derive(move || crate::components::button_variants(Some(variant), Some(size())))
}
