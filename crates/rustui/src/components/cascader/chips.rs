//! Étiquettes d'une sélection multiple, à la place du bouton.
//! D'après `CascaderChips` et `CascaderChip` de ReUI (MIT).

use super::tree::{self, Segment};
use super::{CascaderChangeReason, CascaderCheckedStrategy, CascaderCollapse, CascaderNode, use_ctx};
use crate::icons::{Icon, lucide};
use crate::overlay::combobox::{ChipRemoval, chip, chips};
use crate::overlay::dom::Slot;
use crate::overlay::parts::{fixed, mark, merged};
use crate::{As, cn};
use leptos::prelude::*;
use std::sync::Arc;

const CHIPS_CLASS: &str = "flex flex-wrap items-center border bg-clip-padding style-vega:dark:bg-input/30 style-vega:border-input style-vega:focus-within:border-ring style-vega:focus-within:ring-ring/50 style-vega:has-aria-invalid:ring-destructive/20 style-vega:dark:has-aria-invalid:ring-destructive/40 style-vega:has-aria-invalid:border-destructive style-vega:dark:has-aria-invalid:border-destructive/50 style-vega:min-h-9 style-vega:gap-1.5 style-vega:rounded-md style-vega:bg-transparent style-vega:px-2.5 style-vega:py-1.5 style-vega:text-sm style-vega:shadow-xs style-vega:transition-[color,box-shadow] style-vega:focus-within:ring-3 style-vega:has-aria-invalid:ring-3 style-vega:has-data-[slot=combobox-chip]:px-1.5 style-nova:dark:bg-input/30 style-nova:border-input style-nova:focus-within:border-ring style-nova:focus-within:ring-ring/50 style-nova:has-aria-invalid:ring-destructive/20 style-nova:dark:has-aria-invalid:ring-destructive/40 style-nova:has-aria-invalid:border-destructive style-nova:dark:has-aria-invalid:border-destructive/50 style-nova:bg-transparent style-nova:px-2.5 style-nova:text-sm style-nova:focus-within:ring-3 style-nova:has-aria-invalid:ring-3 style-nova:min-h-8 style-nova:gap-1 style-nova:rounded-lg style-nova:py-1 style-nova:transition-colors style-nova:has-data-[slot=combobox-chip]:px-1 style-maia:border-input style-maia:focus-within:border-ring style-maia:focus-within:ring-ring/50 style-maia:has-aria-invalid:ring-destructive/20 style-maia:dark:has-aria-invalid:ring-destructive/40 style-maia:has-aria-invalid:border-destructive style-maia:dark:has-aria-invalid:border-destructive/50 style-maia:min-h-9 style-maia:gap-1.5 style-maia:px-2.5 style-maia:py-1.5 style-maia:text-sm style-maia:has-data-[slot=combobox-chip]:px-1.5 style-maia:transition-colors style-maia:bg-input/30 style-maia:rounded-4xl style-maia:focus-within:ring-[3px] style-maia:has-aria-invalid:ring-[3px] style-lyra:dark:bg-input/30 style-lyra:border-input style-lyra:focus-within:border-ring style-lyra:focus-within:ring-ring/50 style-lyra:has-aria-invalid:ring-destructive/20 style-lyra:dark:has-aria-invalid:ring-destructive/40 style-lyra:has-aria-invalid:border-destructive style-lyra:dark:has-aria-invalid:border-destructive/50 style-lyra:bg-transparent style-lyra:px-2.5 style-lyra:min-h-8 style-lyra:gap-1 style-lyra:py-1 style-lyra:transition-colors style-lyra:has-data-[slot=combobox-chip]:px-1 style-lyra:rounded-none style-lyra:text-xs style-lyra:focus-within:ring-1 style-lyra:has-aria-invalid:ring-1 style-mira:dark:bg-input/30 style-mira:border-input style-mira:focus-within:border-ring style-mira:has-aria-invalid:ring-destructive/20 style-mira:dark:has-aria-invalid:ring-destructive/40 style-mira:has-aria-invalid:border-destructive style-mira:dark:has-aria-invalid:border-destructive/50 style-mira:rounded-md style-mira:gap-1 style-mira:transition-colors style-mira:has-data-[slot=combobox-chip]:px-1 style-mira:bg-input/20 style-mira:focus-within:ring-ring/30 style-mira:min-h-7 style-mira:px-2 style-mira:py-0.5 style-mira:text-xs/relaxed style-mira:focus-within:ring-2 style-mira:has-aria-invalid:ring-2 style-luma:focus-within:border-ring style-luma:has-aria-invalid:ring-destructive/20 style-luma:dark:has-aria-invalid:ring-destructive/40 style-luma:has-aria-invalid:border-destructive style-luma:dark:has-aria-invalid:border-destructive/50 style-luma:min-h-9 style-luma:gap-1.5 style-luma:py-1.5 style-luma:text-sm style-luma:focus-within:ring-3 style-luma:has-aria-invalid:ring-3 style-luma:has-data-[slot=combobox-chip]:px-1.5 style-luma:focus-within:ring-ring/30 style-luma:bg-input/50 style-luma:border-transparent style-luma:rounded-3xl style-luma:px-3 style-luma:transition-[color,box-shadow,background-color] style-rhea:focus-within:border-ring style-rhea:has-aria-invalid:ring-destructive/20 style-rhea:dark:has-aria-invalid:ring-destructive/40 style-rhea:has-aria-invalid:border-destructive style-rhea:dark:has-aria-invalid:border-destructive/50 style-rhea:px-2.5 style-rhea:text-sm style-rhea:transition-[color,box-shadow] style-rhea:focus-within:ring-3 style-rhea:has-aria-invalid:ring-3 style-rhea:min-h-8 style-rhea:gap-1 style-rhea:py-1 style-rhea:has-data-[slot=combobox-chip]:px-1 style-rhea:focus-within:ring-ring/30 style-rhea:bg-input/50 style-rhea:border-transparent style-rhea:rounded-2xl style-rhea:duration-200 style-sera:gap-1.5 style-sera:bg-transparent style-sera:py-1.5 style-sera:text-sm style-sera:rounded-none style-sera:border-transparent style-sera:border-b-input style-sera:focus-within:border-b-ring style-sera:has-aria-invalid:border-b-destructive style-sera:dark:has-aria-invalid:border-b-destructive/50 style-sera:min-h-10 style-sera:px-0 style-sera:transition-[color,border-color] style-sera:has-data-[slot=combobox-chip]:px-0";
const CHIP_CLASS: &str = "text-foreground flex w-fit items-center justify-center gap-1 font-medium whitespace-nowrap style-vega:bg-muted style-vega:h-[calc(--spacing(5.5))] style-vega:rounded-sm style-vega:px-1.5 style-vega:text-xs style-vega:has-data-[slot=combobox-chip-remove]:pr-0 style-nova:bg-muted style-nova:rounded-sm style-nova:px-1.5 style-nova:text-xs style-nova:has-data-[slot=combobox-chip-remove]:pr-0 style-nova:h-[calc(--spacing(5.25))] style-maia:h-[calc(--spacing(5.5))] style-maia:text-xs style-maia:has-data-[slot=combobox-chip-remove]:pr-0 style-maia:bg-muted-foreground/10 style-maia:rounded-4xl style-maia:px-2 style-lyra:bg-muted style-lyra:px-1.5 style-lyra:text-xs style-lyra:has-data-[slot=combobox-chip-remove]:pr-0 style-lyra:h-[calc(--spacing(5.25))] style-lyra:rounded-none style-mira:px-1.5 style-mira:has-data-[slot=combobox-chip-remove]:pr-0 style-mira:bg-muted-foreground/10 style-mira:h-[calc(--spacing(4.75))] style-mira:rounded-[calc(var(--radius-sm)-2px)] style-mira:text-xs/relaxed style-luma:h-[calc(--spacing(5.5))] style-luma:text-xs style-luma:has-data-[slot=combobox-chip-remove]:pr-0 style-luma:px-2 style-luma:bg-input style-luma:rounded-3xl style-luma:dark:bg-input/60 style-rhea:px-1.5 style-rhea:text-xs style-rhea:h-[calc(--spacing(5.25))] style-rhea:bg-input style-rhea:dark:bg-input/60 style-rhea:rounded-2xl style-rhea:has-data-[slot=combobox-chip-remove]:pr-0.5 style-sera:bg-muted style-sera:h-[calc(--spacing(5.5))] style-sera:text-xs style-sera:has-data-[slot=combobox-chip-remove]:pr-0 style-sera:px-2 style-sera:rounded-none";
const CHIP_REMOVE_CLASS: &str = "opacity-50 hover:opacity-100 style-vega:-ml-1 style-nova:-ml-1 style-maia:-ml-1 style-lyra:-ml-1 style-mira:-ml-1 style-luma:-ml-1 style-rhea:-ml-0.5 style-rhea:size-4.5 style-rhea:aria-disabled:pointer-events-none style-sera:-ml-1";

/// Élément près duquel le panneau s'ouvre, à la place du bouton.
#[derive(Clone, Copy)]
pub struct CascaderAnchor(pub(super) Slot);

/// Crée l'ancre à poser sur [`CascaderChips`] et à donner à [`super::CascaderContent`].
pub fn use_cascader_anchor() -> CascaderAnchor {
    CascaderAnchor(Slot::new())
}

/// Contenu du cadre à la place des étiquettes, d'après les éléments choisis, dans l'ordre du choix.
pub type CascaderChipsView = Arc<dyn Fn(Vec<CascaderNode>) -> AnyView + Send + Sync>;

/// Choix multiples affichés un par un, avec un bouton pour retirer chacun. Remplace [`super::CascaderTrigger`].
///
/// Le chemin précède un libellé quand deux éléments choisis portent le même.
///
/// ```ignore
/// let anchor = use_cascader_anchor();
/// <Cascader multiple=true items=items>
///     <CascaderChips anchor=anchor placeholder="Choisir des colonnes" />
///     <CascaderContent anchor=anchor>…</CascaderContent>
/// </Cascader>
/// ```
#[component]
pub fn CascaderChips(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Fait de ce cadre l'ancre du panneau.
    #[prop(optional)]
    anchor: Option<CascaderAnchor>,
    /// Texte affiché tant que rien n'est choisi.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
    /// Façon de résumer une sélection en cascade. Les valeurs choisies restent toutes retenues : seul l'affichage
    /// change. Retirer une étiquette qui en résume d'autres les retire toutes.
    #[prop(into, optional)]
    strategy: Signal<CascaderCheckedStrategy>,
    /// Contenu du cadre à la place des étiquettes. Garder l'ordre reçu : une étiquette est retirée d'après son rang.
    #[prop(into, optional)]
    view: Option<CascaderChipsView>,
) -> impl IntoView {
    let ctx = use_ctx();
    let invalid = ctx.invalid;
    let render = As::div()
        .slot("cascader-chips")
        .attrs([
            ("aria-label", fixed(ctx.labels.chips_label)),
            ("aria-invalid", Signal::derive(move || invalid.get().then(|| "true".to_string()))),
            ("data-invalid", mark(move || invalid.get())),
        ])
        .class(merged(CHIPS_CLASS, class));
    let remove_closure = move |value: &str| {
        let selectable = |node: &CascaderNode| ctx.is_selectable(node);
        let chosen = untrack(|| ctx.selected());
        let next = untrack(|| tree::apply_cascade(&ctx.idx(), &chosen, value, false, &selectable));
        ctx.set_selection(next, Some(CascaderChangeReason::Deselect));
    };
    let shown = Memo::new(move |_| tree::checked_values(&ctx.idx(), &ctx.selected(), strategy.get()));
    let nodes = move || shown.get().iter().map(|value| ctx.resolve(value)).collect::<Vec<_>>();
    let ambiguous = Memo::new(move |_| tree::ambiguous_labels(&nodes()));
    let content = move || {
        if let Some(view) = &view {
            return view(nodes().iter().map(|node| (**node).clone()).collect());
        }
        if shown.read().is_empty() {
            return view! {
                <span data-slot="cascader-chips-placeholder" class="text-muted-foreground truncate">
                    {move || placeholder.get()}
                </span>
            }
            .into_any();
        }
        view! {
            <For each=move || shown.get() key=|value| value.clone() let(value)>
                {
                    let node = (*ctx.resolve(&value)).clone();
                    let show_path = Signal::derive({
                        let value = value.clone();
                        move || ambiguous.read().contains(&value)
                    });
                    move || {
                        let value = value.clone();
                        let on_remove = (strategy.get() != CascaderCheckedStrategy::All)
                            .then(|| Callback::new(move |()| remove_closure(&value)));
                        view! { <CascaderChip node=node.clone() show_path=show_path on_remove=on_remove /> }
                    }
                }
            </For>
        }
        .into_any()
    };
    chips(ctx.combobox, render, anchor.map(|CascaderAnchor(slot)| slot), Box::new(move || content.into_any()))
}

/// Une étiquette et son bouton de retrait.
#[component]
pub fn CascaderChip(
    #[prop(into, optional)] class: MaybeProp<String>,
    node: CascaderNode,
    /// Précède le libellé de celui de ses ancêtres.
    #[prop(into, optional)]
    show_path: Signal<bool>,
    /// Segments du chemin au-delà desquels il est raccourci, l'élément compris.
    #[prop(default = 2)]
    max_segments: usize,
    #[prop(default = true)] show_remove: bool,
    /// Remplace le retrait d'après le rang, au clic comme avec Retour arrière et Suppr.
    #[prop(into, default = None)]
    on_remove: Option<Callback<()>>,
    /// Remplace le libellé.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let ctx = use_ctx();
    let class = Signal::derive(move || {
        cn!(
            CHIP_CLASS,
            "has-disabled:pointer-events-none has-disabled:cursor-not-allowed has-disabled:opacity-50",
            class.get().unwrap_or_default()
        )
    });
    let label = Memo::new(move |_| {
        let chain = if show_path.get() { tree::path(&ctx.idx(), &node.value) } else { Vec::new() };
        if chain.is_empty() {
            return node.label.clone();
        }
        let segments = ctx.segments(&chain, max_segments, CascaderCollapse::Start);
        let name = |segment: &Segment| match segment {
            Segment::Node(node) => node.label.clone(),
            Segment::Ellipsis(_) => "…".to_string(),
        };
        segments.iter().map(name).collect::<Vec<_>>().join(&format!(" {} ", ctx.labels.path_separator))
    });
    let take = Callback::new(move |value: String| ctx.commit(&ctx.resolve(&value), None));
    let removal = ChipRemoval { instead: on_remove, take: Some(take) };
    let (chip, render) = chip(ctx.combobox, As::div().slot("cascader-chip").class(class), removal);
    let inner = move || {
        let content = match children {
            Some(children) => children(),
            None => view! { <span class="truncate">{move || label.get()}</span> }.into_any(),
        };
        let remove = show_remove.then(|| {
            let look = As::button()
                .slot("cascader-chip-remove")
                .attr("type", "button")
                .attrs([("aria-label", Signal::derive(move || Some((ctx.labels.remove_chip)(&label.read()))))])
                .class(Signal::stored(CHIP_REMOVE_CLASS.to_string()));
            let icon = || view! { <Icon icon=lucide::XICON class="pointer-events-none" /> }.into_any();
            chip.remove_button(look).view(Some(Box::new(icon)))
        });
        view! { {content} {remove} }.into_any()
    };
    render.view(Some(Box::new(inner)))
}
