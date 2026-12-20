//! Lignes du constructeur : une règle, un groupe, et leurs cellules. D'après `filters-advanced.tsx` de ReUI (MIT).

use super::builder::{FilterFieldPicker, picker_class};
use super::chip::{ActionsMenu, FilterMoveToMenuItems, FilterRuleMenuItems, MenuRow};
use super::context::{FieldRef, FilterSegment, FiltersHandle, sized_button, use_filters};
use super::display::RuleView;
use super::dnd::RowDrag;
use super::labels::FilterLabels;
use super::last_known;
use super::operators::arity_of;
use super::surfaces::{OperatorSurface, TriggerView, ValueSurface, auto_opens};
use super::types::*;
use crate::behavior::ElementSlot;
use crate::components::{
    Button, ButtonVariant, DropdownMenuSeparator, Input, MenuItemVariant, Popover, PopoverContent, PopoverTrigger,
    Tooltip, TooltipContent, TooltipProvider, TooltipTrigger,
};
use crate::icons::{Icon, lucide};
use crate::overlay::Align;
use crate::{As, cn};
use leptos::ev;
use leptos::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

/// Marque une cellule, lue par le parcours au clavier.
pub(super) const CELL: &str = "data-filter-cell";
/// Marque une cellule où l'on tape : elle garde les flèches latérales, Début, Fin et Suppr.
pub(super) const CELL_INPUT: &str = "data-filter-cell-input";

const CELL_CLASS: &str = "w-full min-w-0 justify-between gap-1.5 font-normal [&>svg]:text-muted-foreground \
    @max-[7rem]/cell:gap-0 @max-[7rem]/cell:[&>svg]:hidden @max-[5rem]/cell:[&_span>svg]:hidden \
    style-sera:normal-case style-sera:tracking-normal";
const SERA_TEXT: &str = "style-sera:normal-case style-sera:tracking-normal";
const INVALID: &str = "data-invalid:ring-destructive/40 data-invalid:ring-1";

/// Colonne du lien, large de son plus long mot : « Where ».
const COMBINATOR: &str = "w-16 shrink-0 items-center justify-center me-1.5";
const COMBINATOR_TEXT: &str =
    "text-muted-foreground w-full truncate px-1 text-center text-sm style-sera:normal-case style-sera:tracking-normal";

const CELL_BOX: &str = "@container/cell flex min-w-0 shrink grow-0";
/// Largeurs de départ, réglables d'en haut : `class="[--filter-field-width:14rem]"`.
const FIELD_BOX: &str = "@container/cell flex min-w-0 shrink grow-0 basis-[var(--filter-field-width,11rem)]";
const OPERATOR_BOX: &str = "@container/cell flex min-w-0 shrink grow-0 basis-[var(--filter-operator-width,9rem)]";
/// Aussi haute que la ligne, pour qu'un champ de saisie y ait la hauteur des boutons voisins.
const VALUE_BOX: &str =
    "@container/cell flex min-w-0 shrink grow-0 basis-[var(--filter-value-width,12rem)] relative self-stretch";

const ACTION_BAND: &str = "text-muted-foreground flex shrink-0 items-center gap-0.5 pe-1";
const ACTION: &str = "hover:inset-ring hover:inset-ring-border data-popup-open:inset-ring \
    data-popup-open:inset-ring-border data-[state=open]:inset-ring data-[state=open]:inset-ring-border";

/// Écart entre deux lignes voisines ; `SEAM` de `dnd.rs` en est la moitié.
pub(super) const ROW_GAP: &str = "gap-3";
/// Conteneur dont une ligne mesure la largeur.
pub(super) const TRACK: &str = "@container/track";

/// Trait d'insertion, dessiné au milieu de l'écart entre deux lignes.
const DROP: &str = "relative rounded-md data-dragging:opacity-60 data-drop-edge:after:absolute \
    data-drop-edge:after:start-0 data-drop-edge:after:end-1 data-drop-edge:after:h-0.5 \
    data-drop-edge:after:rounded-full data-drop-edge:after:bg-primary data-drop-edge:after:z-10 \
    data-[drop-edge=before]:after:bottom-full data-[drop-edge=before]:after:mb-[5px] \
    data-[drop-edge=after]:after:top-full data-[drop-edge=after]:after:mt-[5px]";

/// Un liseré et non une bordure : les commandes de toutes les profondeurs restent alignées.
const GROUP_CARD: &str = "bg-muted/40 min-w-0 flex-1 rounded-md inset-ring inset-ring-border ps-2 pe-0 \
    data-invalid:inset-ring-destructive/50 data-drop-into:bg-muted/60 data-drop-into:outline-1 \
    data-drop-into:outline-solid data-drop-into:outline-border data-drop-into:-outline-offset-2";

// ------------------------------------------------------------------ partagé par les lignes

/// Ce que le panneau donne à ses lignes.
#[derive(Clone, Copy)]
pub(super) struct PanelContext {
    /// Défauts à montrer, par élément.
    pub issues: Memo<HashMap<String, FilterIssue>>,
    pub drag: RowDrag,
}

/// Place d'un élément dans son groupe. Le groupe et la profondeur ne changent jamais : un élément déplacé ailleurs
/// est une autre ligne.
#[derive(Clone, Copy)]
pub(super) struct Position {
    index: Memo<usize>,
    parent: StoredValue<String>,
    combinator: Memo<FilterCombinator>,
    depth: usize,
}

impl Position {
    /// Déplacer l'élément peut changer quelque chose : l'unique enfant de la racine n'a nulle part où aller.
    fn movable(self, filters: FiltersHandle) -> Memo<bool> {
        // Hors du panneau, rien ne suit le déplacement.
        let in_panel = use_context::<PanelContext>().is_some();
        Memo::new(move |_| {
            in_panel
                && filters.reorderable.get()
                && filters
                    .query
                    .with(|query| query.rules.len() > 1 || self.parent.with_value(|parent| *parent != query.id))
        })
    }

    /// Le lien ne se change que sur la deuxième ligne : la première n'en a pas, les suivantes le répètent.
    fn toggles(self) -> bool {
        self.index.get() == 1
    }
}

/// Ajoute une règle sur le premier champ que l'on peut filtrer, et ouvre son choix de champ.
pub(super) fn add_row(filters: FiltersHandle, parent: Option<&str>) {
    if filters.is_locked_untracked() {
        return;
    }
    let index = filters.index_untracked();
    let usable = |field: &FilterField| !field.disabled && !field.is_branch();
    let Some(entry) = index.all.iter().find(|entry| usable(&entry.field)) else { return };
    let id = filters.next_id();
    filters.add_rule(FilterRule::new(id.clone(), entry.path.clone(), ""), parent);
    // Un refus ne laisse rien à viser, et l'arrêt de tabulation se perdrait.
    if filters.query_untracked().find(&id).is_some() {
        filters.pending.update(|pending| _ = pending.insert(id.clone()));
        filters.set_focus(&id, Some(FilterSegment::Field), true);
    }
}

/// Les cellules d'une ligne : une seule, dans tout le constructeur, est un arrêt de tabulation.
#[derive(Clone, Copy)]
struct Cells {
    filters: FiltersHandle,
    id: StoredValue<String>,
    active: Memo<Option<FilterSegment>>,
    issue: Memo<Option<FilterIssue>>,
}

impl Cells {
    fn new(
        filters: FiltersHandle,
        id: &str,
        place: Position,
        columns: impl Fn() -> Vec<FilterSegment> + Send + Sync + 'static,
    ) -> Self {
        let (key, node) = (id.to_string(), id.to_string());
        // Hors du panneau, rien n'est signalé.
        let issues = use_context::<PanelContext>().map(|panel| panel.issues);
        Self {
            filters,
            id: StoredValue::new(id.to_string()),
            active: Memo::new(move |_| {
                let columns = columns();
                let first = columns.first().copied();
                filters.focus.with(|focus| match &focus.id {
                    Some(id) if *id == key => focus.segment.filter(|segment| columns.contains(segment)).or(first),
                    None if place.depth == 1 && place.index.get() == 0 => first,
                    _ => None,
                })
            }),
            issue: Memo::new(move |_| issues.and_then(|issues| issues.with(|issues| issues.get(&node).cloned()))),
        }
    }

    fn enter(self, column: FilterSegment) {
        self.id.with_value(|id| self.filters.set_focus(id, Some(column), false));
    }

    fn tabindex(self, column: FilterSegment) -> &'static str {
        if self.active.get() == Some(column) { "0" } else { "-1" }
    }

    fn cell(self, button: As, column: FilterSegment) -> As {
        button
            .attr(CELL, column.as_str())
            .attr("tabindex", Signal::derive(move || self.tabindex(column).to_string()))
            .on(ev::focusin, move |_| self.enter(column))
    }

    /// Bouton simple d'une ligne, atteignable pendant la lecture seule.
    fn plain(self, column: FilterSegment) -> As {
        self.cell(As::button().attrs(self.filters.read_only_attrs()), column)
    }

    /// Bouton d'une ligne qui ouvre une surface.
    fn opener(self, column: FilterSegment) -> As {
        let size = move || self.filters.size.get().button();
        self.cell(As::button().base(sized_button(ButtonVariant::Outline, size)), column)
    }

    /// Phrase du défaut de cette colonne.
    fn fault(self, column: FilterIssueColumn) -> Option<String> {
        let issue = self.issue.get().filter(|issue| issue.column == column)?;
        Some(issue.label(&self.filters.labels.get()))
    }

    /// Ce que porte une cellule en défaut : la marque, son annonce et sa phrase.
    fn fault_attrs(self, column: FilterIssueColumn) -> [(&'static str, Signal<Option<String>>); 3] {
        let when =
            move |value: &'static str| Signal::derive(move || self.fault(column).is_some().then(|| value.to_string()));
        [
            ("aria-invalid", when("true")),
            ("data-invalid", when("")),
            ("aria-description", Signal::derive(move || self.fault(column))),
        ]
    }
}

/// Le mot qui précède une ligne : « Where », le lien à cliquer, puis le lien répété.
#[component]
fn CombinatorCell(place: Position, cells: Cells, #[prop(optional)] class: &'static str) -> impl IntoView {
    let filters = use_filters();
    let word = move || {
        let labels = filters.labels.get();
        if place.combinator.get() == FilterCombinator::And { labels.and } else { labels.or }
    };
    let kind = Memo::new(move |_| place.index.get().min(2));
    move || match kind.get() {
        0 => view! { <span class=cn!(COMBINATOR_TEXT, class)>{move || filters.labels.get().where_word}</span> }
            .into_any(),
        1 => {
            let name = move || Some((filters.labels.get().combinator_label)(word()));
            let render = cells
                .plain(FilterSegment::Combinator)
                .attrs([("aria-label", Signal::derive(name)), ("title", Signal::derive(name))]);
            view! {
                <Button
                    variant=ButtonVariant::Outline
                    size=Signal::derive(move || filters.size.get().button())
                    class=cn!(
                        "group/combinator relative w-full min-w-0 justify-center px-1.5 font-normal",
                        SERA_TEXT,
                        class
                    )
                    disabled=filters.disabled
                    render=render
                    on:click=move |_| place.parent.with_value(|parent| filters.toggle_combinator(parent))
                >
                    <span class="truncate">{word}</span>
                    <span
                        aria-hidden="true"
                        class="pointer-events-none absolute end-1 opacity-0 transition-opacity group-hover/combinator:opacity-60 group-focus-visible/combinator:opacity-60 [&_svg]:size-3"
                    >
                        <Icon icon=lucide::REFRESH_CW_ICON />
                    </span>
                </Button>
            }
            .into_any()
        }
        _ => view! { <span class=cn!(COMBINATOR_TEXT, class)>{word}</span> }.into_any(),
    }
}

/// Signale le défaut d'une ligne. Hors de l'ordre de tabulation : la cellule porte déjà la phrase.
#[component]
fn IssueHint(#[prop(into)] message: Signal<Option<String>>, #[prop(optional)] class: &'static str) -> impl IntoView {
    const CLASS: &str = "text-destructive flex shrink-0 items-center justify-center [&_svg]:size-3.5";
    let faulty = Memo::new(move |_| message.with(Option::is_some));
    move || {
        faulty.get().then(|| {
            let mark = As::span()
                .slot("filter-row-issue")
                .attr("tabindex", "-1")
                .attr("aria-hidden", "true")
                .with_class(cn!(CLASS, class));
            view! {
                <TooltipProvider delay=200.0>
                    <Tooltip>
                        <TooltipTrigger render=mark>
                            <Icon icon=lucide::CIRCLE_ALERT_ICON />
                        </TooltipTrigger>
                        <TooltipContent>{move || message.get()}</TooltipContent>
                    </Tooltip>
                </TooltipProvider>
            }
        })
    }
}

/// La poignée : elle seule commence un déplacement, et annonce celui du clavier.
#[component]
fn RowHandle(cells: Cells) -> impl IntoView {
    let filters = use_filters();
    let drag = use_context::<PanelContext>().map(|panel| panel.drag);
    let text = move |pick: fn(&FilterLabels) -> &'static str| {
        Signal::derive(move || Some(pick(&filters.labels.get()).to_string()))
    };
    let render = cells
        .plain(FilterSegment::Drag)
        .attr("aria-keyshortcuts", "Alt+ArrowUp Alt+ArrowDown")
        .attrs([("aria-label", text(|l| l.reorder)), ("aria-description", text(|l| l.reorder_hint))])
        .on(ev::pointerdown, move |ev| {
            if let Some(drag) = drag {
                cells.id.with_value(|id| drag.press(&ev, id));
            }
        });
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=Signal::derive(move || filters.size.get().icon())
            class=cn!("focus-visible:text-foreground cursor-grab touch-none active:cursor-grabbing", ACTION)
            disabled=filters.disabled
            render=render
        >
            <Icon icon=lucide::GRIP_VERTICAL_ICON />
        </Button>
    }
}

/// Bouton du menu d'une ligne.
fn kebab(cells: Cells, name: impl Fn() -> String + Send + Sync + 'static) -> As {
    let size = move || cells.filters.size.get().icon();
    let button = As::button()
        .base(sized_button(ButtonVariant::Ghost, size))
        .with_class(ACTION)
        .attr("aria-label", Signal::derive(name));
    cells.cell(button, FilterSegment::Menu)
}

// ------------------------------------------------------------------ valeur tapée dans la ligne

/// Un texte ou un nombre sans rendu particulier se tape dans la ligne ; toute autre valeur ouvre son éditeur.
fn typed_inline(field: &FilterField, operator: Option<&FilterOperator>, custom: bool) -> bool {
    let plain = field.editor.is_none()
        && !field.has_options()
        && field.render_value.is_none()
        && field.value_text.is_none()
        && !custom;
    plain
        && matches!(field.value_type, FilterValueType::Text | FilterValueType::Number)
        && arity_of(operator) == FilterArity::One
}

/// La valeur est retenue à Entrée ou en quittant le champ, et non à chaque lettre.
#[component]
fn InlineValue(view: RuleView, cells: Cells) -> impl IntoView {
    let filters = use_filters();
    let field = view.field.get_untracked()?.0;
    let id = StoredValue::new(view.id());
    let numeric = field.value_type == FilterValueType::Number;
    let input = ElementSlot::new();
    let committed = Memo::new(move |_| view.rule.with(|rule| rule.value.to_string()));
    let draft = RwSignal::new(committed.get_untracked());
    Effect::new(move |before: Option<()>| {
        let committed = committed.get();
        if before.is_some() {
            draft.set(committed);
        }
    });
    let auto = auto_opens(filters, &view.id(), FilterSegment::Value);
    Effect::new(move |_| {
        if !auto.get() {
            return;
        }
        if !filters.is_locked_untracked()
            && let Some(input) = input.input()
        {
            _ = input.focus();
            input.select();
        }
        cells.enter(FilterSegment::Value);
    });
    let commit = move || {
        // Le navigateur annonce aussi la perte du focus d'un champ qu'on vient de supprimer avec son panneau.
        let Some(text) = draft.try_get_untracked() else { return };
        if text == committed.get_untracked() {
            return;
        }
        let value = match text.trim() {
            _ if !numeric => FilterValue::Text(text),
            "" => FilterValue::Empty,
            number => match number.parse::<f64>() {
                Ok(number) if number.is_finite() => number.into(),
                // Ce n'est pas un nombre : la dernière valeur revient.
                _ => return draft.set(committed.get_untracked()),
            },
        };
        id.with_value(|id| filters.set_rule_value(id, value));
    };
    let on_key = move |ev: ev::KeyboardEvent| match ev.key().as_str() {
        "Enter" if !ev.is_composing() => {
            ev.prevent_default();
            commit();
        }
        "Escape" if draft.get_untracked() != committed.get_untracked() => {
            ev.prevent_default();
            ev.stop_propagation();
            draft.set(committed.get_untracked());
        }
        _ => {}
    };
    let fault = Signal::derive(move || cells.fault(FilterIssueColumn::Value));
    let read_only = move || filters.read_only.get() && !filters.disabled.get();
    let hint = field.placeholder.clone();
    Some(view! {
        <Input
            {..input.capture()}
            class=Signal::derive(move || cn!("h-full", if fault.get().is_some() { "pe-7" } else { "" }, INVALID))
            disabled=filters.disabled
            attr:aria-label=field.label.clone()
            attr:placeholder=move || hint.clone().unwrap_or_else(|| filters.labels.get().value_placeholder.to_string())
            attr:inputmode=numeric.then_some("decimal")
            attr:value=draft.get_untracked()
            prop:value=draft
            attr:readonly=move || filters.is_locked().then_some("")
            attr:aria-disabled=move || read_only().then_some("true")
            attr:data-readonly=move || read_only().then_some("")
            attr:data-filter-cell=FilterSegment::Value.as_str()
            attr:data-filter-cell-input=""
            attr:tabindex=move || cells.tabindex(FilterSegment::Value)
            attr:aria-invalid=move || fault.get().map(|_| "true")
            attr:data-invalid=move || fault.get().map(|_| "")
            attr:aria-description=move || fault.get()
            on:focusin=move |_| cells.enter(FilterSegment::Value)
            on:input=move |ev| draft.set(event_target_value(&ev))
            on:blur=move |_| commit()
            on:keydown=on_key
        />
        <IssueHint
            message=fault
            class="pointer-events-none absolute end-2 top-1/2 -translate-y-1/2 [&>*]:pointer-events-auto"
        />
    })
}

// ------------------------------------------------------------------ ligne d'une règle

/// Le champ d'une règle, et le panneau qui en change.
#[component]
fn FieldCell(view: RuleView, cells: Cells, pending: Memo<bool>) -> impl IntoView {
    let filters = use_filters();
    let open = RwSignal::new(false);
    let path = RwSignal::new(Vec::<String>::new());
    let query = RwSignal::new(String::new());
    // Le panneau s'ouvre à côté du champ actuel, et oublie la dernière visite.
    let show = move || {
        path.set(view.rule.with_untracked(|rule| rule.path[..rule.path.len().saturating_sub(1)].to_vec()));
        query.set(String::new());
        open.set(true);
    };
    let auto = auto_opens(filters, &view.id(), FilterSegment::Field);
    Effect::new(move |_| {
        if auto.get() && !open.get_untracked() {
            if !filters.is_locked_untracked() {
                show();
            }
            cells.enter(FilterSegment::Field);
        }
    });
    let select = move |(path, operator): (Vec<String>, Option<String>)| {
        let id = view.id();
        let building = pending.get_untracked();
        open.set(false);
        let next = if building { FilterSegment::Operator } else { FilterSegment::Field };
        filters.set_focus(&id, Some(next), building);
        if building {
            filters.pending.update(|pending| _ = pending.remove(&id));
        }
        if view.rule.with_untracked(|rule| rule.path != path) {
            // À la création, la condition reste à choisir : son menu s'ouvre sans réponse toute faite.
            let operator = operator.filter(|_| !building).unwrap_or_default();
            filters.set_rule_field(&id, path, operator);
        }
    };
    let title = move || (!view.path_collapsed.get()).then(|| view.path_text.get());
    let trigger = cells
        .opener(FilterSegment::Field)
        .with_class(CELL_CLASS)
        .attr("aria-label", view.path_text)
        .attrs([("title", Signal::derive(title))]);
    view! {
        <Popover
            open=open
            on_open_change=move |next: bool| {
                if !next {
                    open.set(false);
                } else if !filters.is_locked_untracked() {
                    show();
                }
            }
        >
            <PopoverTrigger render=trigger.attrs(filters.read_only_attrs()) disabled=filters.disabled>
                <span class="flex min-w-0 items-center gap-1.5 truncate">
                    {move || view.field_icon()}
                    <span class="truncate">{move || view.path_label()}</span>
                </span>
                <Icon icon=lucide::CHEVRON_DOWN_ICON />
            </PopoverTrigger>
            <PopoverContent align=Align::Start class=Signal::derive(move || picker_class(filters, "", ""))>
                <FilterFieldPicker
                    path=path
                    on_path_change=move |next| path.set(next)
                    query=query
                    on_query_change=move |next| query.set(next)
                    on_select=select
                />
            </PopoverContent>
        </Popover>
    }
}

#[component]
fn OperatorCell(view: RuleView, cells: Cells) -> impl IntoView {
    let trigger = cells
        .opener(FilterSegment::Operator)
        .with_class(cn!(CELL_CLASS, INVALID, "text-muted-foreground"))
        .attr("title", view.operator_label)
        .attrs(cells.fault_attrs(FilterIssueColumn::Operator));
    view! {
        <OperatorSurface view=view trigger=trigger>
            <span class="truncate">{move || view.operator_label.get()}</span>
            <Icon icon=lucide::CHEVRON_DOWN_ICON />
        </OperatorSurface>
    }
}

/// La valeur, dans un bouton qui ouvre son éditeur.
#[component]
fn ValueCell(view: RuleView, cells: Cells) -> impl IntoView {
    let filters = use_filters();
    let trigger: TriggerView = Arc::new(move || {
        let spoken = move || if filters.is_locked() { view.value_full.get() } else { view.value_text.get() };
        let muted = move || if view.value_empty.get() { "text-muted-foreground" } else { "" };
        cells
            .opener(FilterSegment::Value)
            .with_class(Signal::derive(move || cn!(CELL_CLASS, INVALID, "h-full", muted())))
            .attr("aria-label", Signal::derive(spoken))
            .attr("title", view.value_full)
            .attrs(cells.fault_attrs(FilterIssueColumn::Value))
    });
    let fault = Signal::derive(move || cells.fault(FilterIssueColumn::Value));
    view! {
        <ValueSurface view=view trigger=trigger>
            <span class="min-w-0 flex-1 truncate text-start">{move || view.value_label()}</span>
            <IssueHint message=fault />
        </ValueSurface>
    }
}

/// Ce que montre la cellule de la valeur.
#[derive(Clone, Copy, PartialEq)]
enum ValueKind {
    None,
    Typed,
    Opened,
}

#[component]
fn RuleRow(view: RuleView, place: Position) -> impl IntoView {
    let filters = use_filters();
    let id = view.id();
    let movable = place.movable(filters);
    // Le champ reste à choisir : la ligne n'a encore ni condition ni valeur.
    let pending = {
        let id = id.clone();
        Memo::new(move |_| filters.pending.with(|pending| pending.contains(&id)))
    };
    let takes_value = Memo::new(move |_| view.takes_value());
    let cells = Cells::new(filters, &id, place, move || {
        use FilterSegment::*;
        let full = !pending.get();
        let columns = [
            (Combinator, place.toggles()),
            (Field, true),
            (Operator, full),
            (Value, full && takes_value.get()),
            (Drag, movable.get()),
            (Menu, true),
        ];
        columns.into_iter().filter(|(_, drawn)| *drawn).map(|(column, _)| column).collect()
    });
    let custom = filters.renders.with_value(|renders| renders.value.is_some());
    let kind = Memo::new(move |_| match view.field.get() {
        Some(FieldRef(field)) if takes_value.get() => {
            let typed = view.operator.with(|operator| typed_inline(&field, operator.as_ref(), custom));
            if typed { ValueKind::Typed } else { ValueKind::Opened }
        }
        _ => ValueKind::None,
    });
    let name = move || {
        let sentence = format!("{} {}", view.path_text.get(), view.operator_label.get());
        (filters.labels.get().row_label)(&sentence, place.depth)
    };
    let value = move || match kind.get() {
        ValueKind::None => ().into_any(),
        ValueKind::Typed => view! { <InlineValue view=view cells=cells /> }.into_any(),
        ValueKind::Opened => view! { <ValueCell view=view cells=cells /> }.into_any(),
    };
    let menu = kebab(cells, move || (filters.labels.get().chip_menu)(&view.field_label()));
    view! {
        <div
            role="group"
            aria-label=name
            data-slot="filter-row"
            data-node-id=id.clone()
            data-parent-id=place.parent.get_value()
            data-index=move || place.index.get().to_string()
            data-depth=place.depth.to_string()
            class=cn!("group/row flex min-w-0 items-center gap-1.5", DROP)
        >
            <div class=cn!(COMBINATOR, CELL_BOX)>
                <CombinatorCell place=place cells=cells />
            </div>
            <div class="flex min-w-0 flex-1 items-center gap-1.5">
                <div class=FIELD_BOX>
                    <FieldCell view=view cells=cells pending=pending />
                </div>
                {move || {
                    (!pending.get())
                        .then(|| {
                            view! {
                                <div class=OPERATOR_BOX>
                                    <OperatorCell view=view cells=cells />
                                </div>
                                // Gardée même sans valeur : les commandes de la ligne ne glissent pas dans sa colonne.
                                <div class=VALUE_BOX>{value}</div>
                            }
                        })
                }}
            </div>
            <div class=ACTION_BAND>
                {move || movable.get().then(|| view! { <RowHandle cells=cells /> })}
                <ActionsMenu trigger=menu icon=lucide::ELLIPSIS_VERTICAL_ICON>
                    <FilterRuleMenuItems rule_id=view.id() allow_grouping=true />
                </ActionsMenu>
            </div>
        </div>
    }
}

/// Place d'une règle dans la requête, pour un [`FilterAdvancedRow`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FilterRowPosition {
    /// Rang de la règle dans son groupe, à partir de 0.
    pub index: usize,
    /// Groupe qui la contient. À la racine, l'identifiant de la requête.
    pub parent_id: String,
    pub combinator: FilterCombinator,
    /// 1 à la racine, 2 dans un premier groupe, et ainsi de suite.
    pub depth: usize,
}

/// Une règle du constructeur avancé, en ligne : son champ, sa condition, sa valeur et son menu.
/// [`FiltersAdvancedPanel`](super::FiltersAdvancedPanel) les pose lui-même ; ce composant sert à composer une autre
/// présentation, dans un [`Filters`](super::Filters). Il reste vide si le champ de la règle n'existe pas.
#[component]
pub fn FilterAdvancedRow(
    #[prop(into)] rule: Signal<FilterRule>,
    /// À donner par la page : une ligne qui lirait toute la requête serait recalculée à chaque changement.
    #[prop(into)]
    position: Signal<FilterRowPosition>,
) -> impl IntoView {
    let view = RuleView::new(use_filters(), Memo::new(move |_| rule.get()));
    let known = Memo::new(move |_| view.field.with(Option::is_some));
    let index = Memo::new(move |_| position.with(|position| position.index));
    let combinator = Memo::new(move |_| position.with(|position| position.combinator));
    let fixed = Memo::new(move |_| position.with(|position| (position.parent_id.clone(), position.depth)));
    move || {
        let (parent, depth) = fixed.get();
        let place = Position { index, parent: StoredValue::new(parent), combinator, depth };
        known.get().then(|| view! { <RuleRow view=view place=place /> })
    }
}

/// Règle dont le champ n'existe plus : sa ligne dit son chemin et permet de la retirer.
#[component]
fn UnknownRow(view: RuleView, place: Position) -> impl IntoView {
    let filters = use_filters();
    let id = view.id();
    let path = move || view.rule.with(|rule| rule.path.join(filters.labels.get().path_separator));
    let render = As::button().attr(CELL, "remove").attrs(filters.read_only_attrs());
    view! {
        <div
            role="group"
            aria-label=move || (filters.labels.get().row_label)(&path(), place.depth)
            data-slot="filter-row"
            data-node-id=id.clone()
            data-parent-id=place.parent.get_value()
            data-index=move || place.index.get().to_string()
            data-depth=place.depth.to_string()
            data-unknown=""
            class=cn!("flex min-w-0 items-center gap-1.5", DROP)
        >
            <span class="text-muted-foreground min-w-0 flex-1 truncate text-sm">{path}</span>
            <div class=ACTION_BAND>
                <Button
                    variant=ButtonVariant::Ghost
                    size=Signal::derive(move || filters.size.get().icon())
                    class=ACTION
                    disabled=filters.disabled
                    render=render
                    attr:aria-label=move || filters.labels.get().remove
                    on:click=move |_| filters.remove(&view.id())
                >
                    <Icon icon=lucide::XICON />
                </Button>
            </div>
        </div>
    }
}

// ------------------------------------------------------------------ groupe

#[component]
fn GroupMenuItems(id: StoredValue<String>) -> impl IntoView {
    let filters = use_filters();
    let locked = Signal::derive(move || filters.is_locked());
    let label =
        move |pick: fn(&FilterLabels) -> &'static str| Signal::derive(move || pick(&filters.labels.get()).to_string());
    view! {
        <MenuRow
            icon=lucide::COPY_ICON
            label=label(|l| l.duplicate)
            disabled=locked
            on_select=move || id.with_value(|id| filters.duplicate(id))
        />
        <MenuRow
            icon=lucide::UNGROUP_ICON
            label=label(|l| l.ungroup)
            disabled=locked
            on_select=move || id.with_value(|id| filters.unwrap_group(id))
        />
        <FilterMoveToMenuItems node_id=id.get_value() />
        <DropdownMenuSeparator />
        <MenuRow
            icon=lucide::TRASH2_ICON
            label=label(|l| l.remove_group)
            disabled=locked
            variant=MenuItemVariant::Destructive
            on_select=move || id.with_value(|id| filters.remove(id))
        />
    }
}

/// Un groupe : un cadre en retrait, ses conditions, et de quoi en ajouter une.
#[component]
fn GroupRow(id: String, place: Position) -> impl IntoView {
    let filters = use_filters();
    let movable = place.movable(filters);
    let cells = Cells::new(filters, &id, place, move || {
        use FilterSegment::*;
        let columns = [(Combinator, place.toggles()), (Add, true), (Drag, movable.get()), (Menu, true)];
        columns.into_iter().filter(|(_, drawn)| *drawn).map(|(column, _)| column).collect()
    });
    let key = id.clone();
    let shape = Memo::new(move |before: Option<&(FilterCombinator, usize)>| {
        let group =
            filters.query.with(|query| query.find_group(&key).map(|group| (group.combinator, group.rules.len())));
        group.or(before.copied()).unwrap_or_default()
    });
    let combinator = Memo::new(move |_| shape.get().0);
    let count = Memo::new(move |_| shape.get().1);
    let empty = Memo::new(move |_| count.get() == 0);
    let name = move || {
        let labels = filters.labels.get();
        (labels.group_label)(FiltersHandle::headline(&labels, combinator.get()), place.depth)
    };
    let text = move |pick: fn(&FilterLabels) -> &'static str| {
        Signal::derive(move || Some(pick(&filters.labels.get()).to_string()))
    };
    let add = cells
        .plain(FilterSegment::Add)
        .attrs([("aria-label", text(|l| l.add_to_group))])
        .attrs(cells.fault_attrs(FilterIssueColumn::Group));
    let menu = kebab(cells, move || filters.labels.get().group_menu.to_string());
    let (node, inner, target) = (StoredValue::new(id.clone()), id.clone(), id.clone());
    let rules = move || {
        if !empty.get() {
            return view! { <Nodes group=inner.clone() combinator=combinator depth=place.depth + 1 /> }.into_any();
        }
        view! {
            <p
                class="text-foreground/70 rounded-md border border-dashed px-2 py-3 text-center text-xs data-drop-into:border-primary/60 data-drop-into:bg-primary/5 data-drop-into:text-primary"
                data-slot="filter-group-empty"
                data-drop-parent=target.clone()
                data-drop-index="0"
            >
                {move || filters.labels.get().group_placeholder}
            </p>
        }
        .into_any()
    };
    view! {
        <div
            role="group"
            aria-label=name
            data-slot="filter-row"
            data-node-id=id.clone()
            data-parent-id=place.parent.get_value()
            data-index=move || place.index.get().to_string()
            data-depth=place.depth.to_string()
            class=cn!("flex flex-wrap items-center gap-1.5", DROP)
        >
            // Dans un panneau étroit, le lien prend sa propre ligne au-dessus du cadre.
            <div class=cn!(COMBINATOR, CELL_BOX, "@max-[26rem]/track:w-full")>
                <CombinatorCell place=place cells=cells class="@max-[26rem]/track:w-16" />
            </div>
            <div
                data-slot="filter-group"
                data-invalid=move || cells.issue.with(Option::is_some).then_some("")
                class=GROUP_CARD
            >
                // Le haut du cadre pose en tête de liste, son pied à la fin.
                <div
                    data-slot="filter-group-header"
                    class="flex h-2 items-center"
                    data-drop-parent=id.clone()
                    data-drop-index="0"
                />
                <div class=cn!(TRACK, "flex flex-col", ROW_GAP)>{rules}</div>
                <div
                    data-slot="filter-group-footer"
                    class="text-muted-foreground flex flex-nowrap items-center gap-2 pt-2 pb-2"
                    data-drop-parent=id.clone()
                    data-drop-index=move || count.get().to_string()
                >
                    <Button
                        variant=ButtonVariant::Outline
                        size=Signal::derive(move || filters.size.get().button())
                        class=cn!("min-w-0 shrink font-normal overflow-hidden", INVALID)
                        disabled=filters.disabled
                        render=add
                        on:click=move |_| node.with_value(|id| add_row(filters, Some(id)))
                    >
                        <Icon icon=lucide::PLUS_ICON />
                        {move || filters.labels.get().add_condition}
                    </Button>
                    <div class=cn!("ms-auto", ACTION_BAND)>
                        {move || movable.get().then(|| view! { <RowHandle cells=cells /> })}
                        <ActionsMenu trigger=menu icon=lucide::ELLIPSIS_VERTICAL_ICON>
                            <GroupMenuItems id=node />
                        </ActionsMenu>
                    </div>
                </div>
            </div>
        </div>
    }
}

/// Les éléments d'un groupe, la racine comprise.
#[component]
pub(super) fn Nodes(group: String, combinator: Memo<FilterCombinator>, depth: usize) -> impl IntoView {
    let filters = use_filters();
    let parent = StoredValue::new(group);
    let ids = Memo::new(move |before: Option<&Vec<String>>| {
        let found = filters.query.with(|query| {
            let group = parent.with_value(|id| query.find_group(id))?;
            Some(group.rules.iter().map(|node| node.id().to_string()).collect::<Vec<_>>())
        });
        found.or_else(|| before.cloned()).unwrap_or_default()
    });
    let node = move |id: String| {
        let key = id.clone();
        let index = Memo::new(move |before: Option<&usize>| {
            ids.with(|ids| ids.iter().position(|other| *other == key)).or(before.copied()).unwrap_or_default()
        });
        let place = Position { index, parent, combinator, depth };
        if filters.query.with_untracked(|query| query.find_group(&id).is_some()) {
            return view! { <GroupRow id=id place=place /> }.into_any();
        }
        let view = RuleView::new(filters, last_known(filters, id));
        let known = Memo::new(move |_| view.field.with(Option::is_some));
        (move || {
            if known.get() {
                view! { <RuleRow view=view place=place /> }.into_any()
            } else {
                view! { <UnknownRow view=view place=place /> }.into_any()
            }
        })
        .into_any()
    };
    view! { <For each=move || ids.get() key=String::clone children=node /> }
}
