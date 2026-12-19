//! Lecture d'une règle, commune à la puce et à la ligne du constructeur. D'après `useFilterRuleDisplay` de ReUI (MIT).

use super::context::{FieldRef, FiltersHandle};
use super::operators::*;
use super::options::{field_key, resolve_missing, resolve_option};
use super::types::*;
use crate::As;
use crate::components::cascader::{Segment, collapse_path};
use crate::components::{Tooltip, TooltipContent, TooltipProvider, TooltipTrigger};
use crate::icons::{Icon, lucide};
use leptos::prelude::*;

/// Comment une règle se lit, calculé une fois pour les deux habillages.
#[derive(Clone, Copy)]
pub(super) struct RuleView {
    filters: FiltersHandle,
    pub rule: Memo<FilterRule>,
    pub field: Memo<Option<FieldRef>>,
    pub operators: Memo<Vec<FilterOperator>>,
    pub operator: Memo<Option<FilterOperator>>,
    pub path_text: Memo<String>,
    /// Le chemin affiché montre moins de noms qu'il n'en a.
    pub path_collapsed: Memo<bool>,
    pub operator_label: Memo<String>,
    /// La valeur en texte simple, pour un nom accessible.
    pub value_text: Memo<String>,
    /// La même, avec la liste derrière un nombre.
    pub value_full: Memo<String>,
    pub value_empty: Memo<bool>,
}

impl RuleView {
    pub fn new(filters: FiltersHandle, rule: Memo<FilterRule>) -> Self {
        let path = Memo::new(move |_| rule.with(|rule| rule.path.clone()));
        let value = Memo::new(move |_| rule.with(|rule| rule.value.clone()));
        let field = Memo::new(move |_| filters.index().field(&path.read()).cloned().map(FieldRef));
        let operators = Memo::new(move |_| {
            field.with(|field| field.as_ref().map(|field| filters.operators(&field.0)).unwrap_or_default())
        });
        let operator = Memo::new(move |_| {
            rule.with(|rule| operators.with(|operators| find_filter_operator(operators, &rule.operator).cloned()))
        });
        let path_text =
            Memo::new(move |_| filters.index().format_path(&path.read(), filters.labels.get().path_separator));
        let segments = filters.max_path_segments;
        let path_collapsed = Memo::new(move |_| {
            collapse_path(&filters.index().chain(&path.read()), segments, filters.path_collapse)
                .iter()
                .any(|segment| matches!(segment, Segment::Ellipsis(_)))
        });
        let operator_label = Memo::new(move |_| {
            let labels = filters.labels.get();
            rule.with(|rule| match operator.get() {
                Some(operator) if rule.negated => (labels.negated)(&operator.label),
                Some(operator) => operator.label,
                None if rule.operator.is_empty() => labels.select_condition.to_string(),
                None => rule.operator.clone(),
            })
        });
        resolve_missing(
            filters,
            Signal::derive(move || field.get().map(|field| field.0)),
            Signal::derive(move || value.with(FilterValue::to_strings)),
        );
        let display = move || Display::new(filters, rule, field, operator);
        Self {
            filters,
            rule,
            field,
            operators,
            operator,
            path_text,
            path_collapsed,
            operator_label,
            value_text: Memo::new(move |_| display().map(|display| display.text()).unwrap_or_default()),
            value_full: Memo::new(move |_| display().map(|display| display.full_text()).unwrap_or_default()),
            value_empty: Memo::new(move |_| value.with(FilterValue::is_blank)),
        }
    }

    pub fn id(self) -> String {
        self.rule.with_untracked(|rule| rule.id.clone())
    }

    /// Libellé du champ, sans son chemin.
    pub fn field_label(self) -> String {
        self.field.with(|field| field.as_ref().map(|field| field.0.label.clone()).unwrap_or_default())
    }

    /// Icône du champ.
    pub fn field_icon(self) -> Option<AnyView> {
        self.field.with(|field| field.as_ref().and_then(|field| field.0.icon.clone())).map(|icon| icon.run())
    }

    pub fn is_incomplete(self) -> bool {
        self.rule.with(|rule| !rule.is_complete())
    }

    /// La règle attend une valeur : sa condition est choisie et en prend une.
    pub fn takes_value(self) -> bool {
        !self.is_incomplete() && self.operator.with(|operator| arity_of(operator.as_ref()) != FilterArity::None)
    }

    /// La valeur telle que la lit le nom de la règle.
    pub fn value_name(self) -> String {
        let spoken = self.field.with(|field| field.as_ref().is_some_and(|field| field.0.value_text.is_some()));
        if self.value_empty.get() && !spoken {
            self.filters.labels.get().no_value.to_string()
        } else {
            self.value_text.get()
        }
    }

    /// « Champ condition valeur ».
    pub fn sentence(self) -> String {
        let mut text = format!("{} {}", self.path_text.get(), self.operator_label.get());
        if self.takes_value() {
            text = format!("{text} {}", self.value_name());
        }
        text.trim().to_string()
    }

    /// Les noms du chemin, séparés par des chevrons.
    pub fn path_label(self) -> AnyView {
        let filters = self.filters;
        let chain = self.rule.with(|rule| filters.index().chain(&rule.path));
        if chain.is_empty() {
            return self.path_text.get().into_any();
        }
        let segments = collapse_path(&chain, filters.max_path_segments, filters.path_collapse);
        let names = segments.into_iter().enumerate().map(|(at, segment)| {
            let separator = (at > 0).then(|| view! { <PathSeparator /> });
            let name = match segment {
                Segment::Node(field) => view! { <span>{field.label.clone()}</span> }.into_any(),
                Segment::Ellipsis(_) => view! { <PathEllipsis full=self.path_text /> }.into_any(),
            };
            view! {
                {separator}
                {name}
            }
        });
        names.collect_view().into_any()
    }

    /// La valeur affichée : le rendu du filtre, celui du champ, sinon son texte et son icône.
    pub fn value_label(self) -> AnyView {
        let Some(display) = Display::new(self.filters, self.rule, self.field, self.operator) else {
            return ().into_any();
        };
        let custom = self.filters.renders.with_value(|renders| renders.value.clone());
        if let Some(render) = custom.or_else(|| display.context.field.render_value.clone()) {
            return render(&display.context);
        }
        let text = display.text();
        let single = (display.names.len() == 1).then(|| display.context.options.first()?.icon.clone());
        match single.flatten() {
            Some(icon) => view! {
                <span class="flex items-center gap-1.5">
                    {icon.run()}
                    {text}
                </span>
            }
            .into_any(),
            None => text.into_any(),
        }
    }
}

/// Valeur d'une règle, avec ce qu'il faut pour l'écrire.
struct Display {
    context: FilterValueDisplay,
    /// Libellé de chaque valeur, ou la valeur elle-même tant que son option est inconnue.
    names: Vec<String>,
}

impl Display {
    fn new(
        filters: FiltersHandle,
        rule: Memo<FilterRule>,
        field: Memo<Option<FieldRef>>,
        operator: Memo<Option<FilterOperator>>,
    ) -> Option<Self> {
        let field = field.get()?.0;
        let rule = rule.get();
        let key = field_key(filters, &field);
        filters.resolution.track();
        let values = rule.value.to_values();
        let found = values.iter().map(|value| {
            let value = value.to_string();
            let option = resolve_option(filters.resolution, &field, &key, &value);
            (option.as_ref().map_or(value, |option| option.label.clone()), option)
        });
        let (names, options): (Vec<_>, Vec<_>) = found.unzip();
        let context = FilterValueDisplay {
            values,
            field,
            operator: operator.get().unwrap_or_else(|| FilterOperator::new(&rule.operator, &rule.operator)),
            value: rule.value,
            options: options.into_iter().flatten().collect(),
            labels: filters.labels.get(),
        };
        Some(Self { context, names })
    }

    fn text(&self) -> String {
        let FilterValueDisplay { value, field, operator, labels, .. } = &self.context;
        if let Some(text) = &field.value_text {
            return text(&self.context);
        }
        if value.is_blank() {
            let typed = field.placeholder.as_deref().unwrap_or(labels.value_placeholder);
            return if field.has_options() { labels.select_placeholder } else { typed }.to_string();
        }
        match value {
            FilterValue::List(bounds) if operator.arity == FilterArity::Range => {
                let bound = |at: usize| bounds.get(at).map(ToString::to_string).unwrap_or_default();
                (labels.value_range)(&bound(0), &bound(1))
            }
            FilterValue::List(values) if values.len() > 1 => (labels.value_count)(values.len()),
            FilterValue::Bool(value) => if *value { "True" } else { "False" }.to_string(),
            _ => self.names.first().cloned().unwrap_or_default(),
        }
    }

    fn full_text(&self) -> String {
        let FilterValueDisplay { value, field, operator, labels, .. } = &self.context;
        let counted = field.value_text.is_none()
            && operator.arity != FilterArity::Range
            && matches!(value, FilterValue::List(values) if values.len() > 1);
        if counted { (labels.value_detail)(&self.text(), &self.names) } else { self.text() }
    }
}

#[component]
fn PathSeparator() -> impl IntoView {
    view! {
        <Icon
            icon=lucide::CHEVRON_RIGHT_ICON
            attr:data-slot="filter-path-separator"
            class="text-muted-foreground mx-[3px] inline-block size-3 shrink-0 self-center align-[calc(0.3635em_-_0.375rem)]"
        />
    }
}

/// Noms cachés d'un chemin raccourci ; l'infobulle donne le chemin entier, que le nom accessible porte déjà.
#[component]
fn PathEllipsis(full: Memo<String>) -> impl IntoView {
    let dots = As::span()
        .slot("filter-path-ellipsis")
        .attr("aria-hidden", "true")
        .with_class("text-muted-foreground shrink-0 self-center");
    view! {
        <TooltipProvider>
            <Tooltip>
                <TooltipTrigger render=dots>"..."</TooltipTrigger>
                <TooltipContent>{move || full.get()}</TooltipContent>
            </Tooltip>
        </TooltipProvider>
    }
}
