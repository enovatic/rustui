//! Bloc de code : d'après `code-block.tsx` (MIT, Keenthemes Inc).

use super::code_block_style as style;
use crate::behavior::{Controlled, ElementSlot, auto_id, in_browser};
use crate::cn;
use crate::overlay::dom::{hold, listen_scroll};
use leptos::context::Provider;
use leptos::ev::{Event, KeyboardEvent, MouseEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, EventTarget, HtmlElement, ScrollIntoViewOptions, ScrollLogicalPosition};
use rustui_highlight::{
    CodeBlockDiffKind, CodeBlockDiffSpec, CodeBlockFontStyle, CodeBlockHighlightOptions, CodeBlockHighlighter,
    CodeBlockLevel, CodeBlockLevelSpec, CodeBlockLine, CodeBlockLineSpec, CodeBlockLineState, CodeBlockThemes,
    CodeBlockToken, CodeBlockTransformer, CodeBlockWordSpec, resolve_code_block_language, to_plain_lines,
};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};

/// Partie repliable. Les lignes sont celles de la source, la première portant le numéro 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodeBlockFoldRegion {
    /// Ligne qui porte la flèche et reste visible une fois la partie repliée.
    pub start: usize,
    /// Dernière ligne masquée.
    pub end: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockVariant {
    #[default]
    Default,
    /// Sans cadre ni fond, à placer dans une carte ou un cadre.
    Ghost,
}

/// Place des actions de ligne.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockLineActionsSide {
    /// Au bout de la ligne.
    #[default]
    End,
    /// Près du numéro.
    Gutter,
}

/// Ligne survolée ou parcourue au clavier, pour laquelle une action est affichée.
#[derive(Clone, Debug, PartialEq)]
pub struct CodeBlockActiveLine {
    /// Numéro affiché.
    pub line: usize,
    pub text: String,
    pub state: CodeBlockLineState,
}

pub(super) type LineActions = Arc<dyn Fn(CodeBlockActiveLine) -> AnyView + Send + Sync>;

type Lines = Arc<Vec<Arc<CodeBlockLine>>>;

/// État du bloc, partagé avec les éléments placés dedans.
#[derive(Clone, Copy)]
pub(super) struct Block {
    pub code: Memo<String>,
    pub language: MaybeProp<String>,
    pub resolved_language: Memo<Option<&'static str>>,
    pub lines: Memo<Lines>,
    /// Lignes affichées : celles d'une partie repliée n'y sont pas.
    shown: Memo<Lines>,
    pub show_line_numbers: Signal<bool>,
    start_line: Signal<usize>,
    pub wrap: Controlled<bool>,
    max_lines: MaybeProp<usize>,
    pub collapsible: Memo<bool>,
    expanded: Controlled<bool>,
    pub streaming: Signal<bool>,
    pub selectable: Signal<bool>,
    pub selected: Controlled<Vec<usize>>,
    /// Dernière ligne choisie seule, d'où part une sélection étendue.
    anchor: StoredValue<Option<usize>>,
    pub foldable: Signal<bool>,
    pub regions: Memo<Vec<CodeBlockFoldRegion>>,
    region_at: Memo<HashMap<usize, CodeBlockFoldRegion>>,
    pub folded: Controlled<Vec<usize>>,
    label: Signal<String>,
    complete_announcement: MaybeProp<String>,
    pub content_id: Signal<Option<String>>,
    /// Actions de ligne, avec le numéro de qui les a posées.
    pub actions: RwSignal<Option<(u32, LineActions, CodeBlockLineActionsSide)>>,
    pub has_header: RwSignal<bool>,
    pub has_content: RwSignal<bool>,
}

impl Block {
    pub fn is_expanded(self) -> bool {
        !self.collapsible.get() || self.expanded.get()
    }

    pub fn set_expanded(self, expanded: bool) {
        self.expanded.set(expanded);
    }

    pub fn toggle_line(self, line: usize, extend: bool) {
        if let Some(anchor) = self.anchor.get_value().filter(|_| extend) {
            return self.selected.set((anchor.min(line)..=anchor.max(line)).collect());
        }
        self.anchor.set_value(Some(line));
        self.selected.set(toggled(self.selected.get_untracked(), line));
    }

    pub fn toggle_fold(self, start: usize) {
        self.folded.set(toggled(self.folded.get_untracked(), start));
    }

    /// Numéro affiché par la première ligne moins un.
    fn offset(self) -> usize {
        self.start_line.get().saturating_sub(1)
    }

    fn line(self, number: usize) -> Option<Arc<CodeBlockLine>> {
        self.lines.with(|lines| {
            let guess = number.checked_sub(lines.first()?.number)?;
            let at = lines.get(guess).filter(|line| line.number == number);
            at.or_else(|| lines.iter().find(|line| line.number == number)).cloned()
        })
    }

    /// Choisit la ligne affichée sous le numéro `number`.
    fn toggle_shown(self, number: usize, extend: bool) {
        let source = (number + 1).saturating_sub(self.start_line.get_untracked());
        self.toggle_line(source, extend);
    }
}

fn toggled(mut values: Vec<usize>, value: usize) -> Vec<usize> {
    if values.contains(&value) {
        values.retain(|v| *v != value);
    } else {
        values.push(value);
        values.sort_unstable();
    }
    values
}

/// Parties repliables d'après le retrait des lignes, ce qui convient à tous les langages. Une tabulation vaut deux espaces.
fn fold_regions(lines: &[Arc<CodeBlockLine>]) -> Vec<CodeBlockFoldRegion> {
    struct Open {
        start: usize,
        indent: usize,
        last: usize,
    }
    let mut regions = Vec::new();
    let mut close = |open: Open| {
        if open.last > open.start {
            regions.push(CodeBlockFoldRegion { start: open.start, end: open.last });
        }
    };
    let mut stack: Vec<Open> = Vec::new();
    let mut previous: Option<(usize, usize)> = None;
    for line in lines.iter().filter(|line| !line.text.trim().is_empty()) {
        let blank = line.text.chars().take_while(|c| matches!(c, ' ' | '\t'));
        let indent = blank.map(|c| if c == '\t' { 2 } else { 1 }).sum();
        while let Some(open) = stack.pop_if(|open| indent <= open.indent) {
            close(open);
        }
        for open in &mut stack {
            open.last = line.number;
        }
        if let Some((start, outer)) = previous.filter(|(_, outer)| indent > *outer) {
            stack.push(Open { start, indent: outer, last: line.number });
        }
        previous = Some((line.number, indent));
    }
    while let Some(open) = stack.pop() {
        close(open);
    }
    regions.sort_by_key(|region| region.start);
    regions
}

/// Bloc de code coloré. `code` et `language` suffisent ; les enfants ajoutent un titre, des boutons, des actions de ligne.
///
/// Le serveur rend le texte sans couleur, la page le colore. Pour colorer côté serveur, passer `lines` :
/// `lines=highlight_code(code, &options)`.
#[component]
pub fn CodeBlock(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] code: MaybeProp<String>,
    /// Nom ou synonyme : `"rust"`, `"ts"`. Un langage inconnu laisse le texte sans couleur.
    #[prop(into, optional)]
    language: MaybeProp<String>,
    /// Lignes déjà prêtes, à la place de `code`.
    #[prop(into, optional)]
    lines: Option<Signal<Vec<CodeBlockLine>>>,
    #[prop(into, optional)] themes: Signal<CodeBlockThemes>,
    /// Faux : le texte reste sans couleur.
    #[prop(into, default = true.into())]
    highlight: Signal<bool>,
    #[prop(into, optional)] show_line_numbers: Signal<bool>,
    /// Numéro affiché par la première ligne. Les autres props désignent toujours les lignes de la source.
    #[prop(into, default = 1.into())]
    start_line: Signal<usize>,
    /// Retour à la ligne imposé. Sans cette prop, le bloc gère son état lui-même.
    #[prop(into, optional)]
    wrap: MaybeProp<bool>,
    #[prop(optional)] default_wrap: bool,
    #[prop(into, optional)] on_wrap_change: Option<Callback<bool>>,
    /// Au-delà de ce nombre de lignes, le bloc se réduit et `CodeBlockExpandButton` s'affiche.
    #[prop(into, optional)]
    max_lines: MaybeProp<usize>,
    #[prop(into, optional)] variant: Signal<CodeBlockVariant>,
    /// Nom annoncé par les lecteurs d'écran. Par défaut : `"rust code"`.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// Par exemple `CodeBlockLineSpec::from("2-4,7")`.
    #[prop(into, optional)]
    highlighted_lines: Signal<CodeBlockLineSpec>,
    #[prop(into, optional)] highlighted_words: Signal<Vec<CodeBlockWordSpec>>,
    /// Lignes qui restent nettes quand les autres s'estompent.
    #[prop(into, optional)]
    focused_lines: Signal<CodeBlockLineSpec>,
    #[prop(into, optional)] diff: Signal<CodeBlockDiffSpec>,
    #[prop(into, optional)] line_levels: Signal<CodeBlockLevelSpec>,
    /// Retouches appliquées à chaque ligne colorée.
    #[prop(optional)]
    transformers: Vec<CodeBlockTransformer>,
    /// Vrai tant que le code arrive : la vue suit la fin et un curseur clignote.
    #[prop(into, optional)]
    streaming: Signal<bool>,
    #[prop(into, optional)] selectable: Signal<bool>,
    /// Lignes choisies, imposées. Sans cette prop, le bloc gère la sélection lui-même.
    #[prop(into, optional)]
    selected_lines: Option<Signal<Vec<usize>>>,
    #[prop(optional)] default_selected_lines: Vec<usize>,
    #[prop(into, optional)] on_selected_lines_change: Option<Callback<Vec<usize>>>,
    /// Annonce faite aux lecteurs d'écran quand le code est complet.
    #[prop(into, optional)]
    complete_announcement: MaybeProp<String>,
    #[prop(into, optional)] expanded: MaybeProp<bool>,
    #[prop(optional)] default_expanded: bool,
    #[prop(into, optional)] on_expanded_change: Option<Callback<bool>>,
    /// Affiche une flèche devant chaque partie repliable.
    #[prop(into, optional)]
    foldable: Signal<bool>,
    /// Parties repliables, à la place de celles déduites du retrait des lignes.
    #[prop(into, optional)]
    fold_regions: Option<Signal<Vec<CodeBlockFoldRegion>>>,
    /// Première ligne de chaque partie repliée, imposée.
    #[prop(into, optional)]
    folded: Option<Signal<Vec<usize>>>,
    #[prop(optional)] default_folded: Vec<usize>,
    #[prop(into, optional)] on_folded_change: Option<Callback<Vec<usize>>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let code = Memo::new(move |_| code.get().unwrap_or_default());
    let resolved_language = Memo::new(move |_| language.with(|name| resolve_code_block_language(name.as_deref()?)));
    // La page affiche d'abord le même texte que le serveur.
    let is_mounted = RwSignal::new(false);
    Effect::new(move |_| is_mounted.set(true));
    let highlighter = in_browser().then(|| StoredValue::new_local(CodeBlockHighlighter::default()));
    let all = Memo::new(move |_| -> Lines {
        let ready = match (lines, highlighter) {
            (Some(lines), _) => lines.get(),
            (None, Some(highlighter))
                if is_mounted.get()
                    && highlight.get()
                    && resolved_language.get().is_some()
                    && !code.read().is_empty() =>
            {
                let options = CodeBlockHighlightOptions {
                    language: language.get(),
                    themes: themes.get(),
                    transformers: transformers.clone(),
                    start_line: start_line.get(),
                    highlighted_lines: highlighted_lines.get(),
                    highlighted_words: highlighted_words.get(),
                    focused_lines: focused_lines.get(),
                    diff: diff.get(),
                    line_levels: line_levels.get(),
                };
                highlighter.try_update_value(|h| h.highlight(&code.read(), &options)).unwrap_or_default()
            }
            _ => to_plain_lines(&code.read(), start_line.get()),
        };
        Arc::new(ready.into_iter().map(Arc::new).collect())
    });
    let regions = Memo::new(move |_| {
        if !foldable.get() {
            return Vec::new();
        }
        if let Some(regions) = fold_regions {
            return regions.get();
        }
        let offset = start_line.get().saturating_sub(1);
        let found = self::fold_regions(&all.read());
        found.into_iter().map(|r| CodeBlockFoldRegion { start: r.start - offset, end: r.end - offset }).collect()
    });
    let region_at: Memo<HashMap<usize, CodeBlockFoldRegion>> =
        Memo::new(move |_| regions.get().into_iter().map(|region| (region.start, region)).collect());
    let folded = Controlled::new(move || folded.map(|f| f.get()), default_folded, on_folded_change);
    let shown = Memo::new(move |_| {
        let folded = if foldable.get() { folded.get() } else { Vec::new() };
        if folded.is_empty() {
            return all.get();
        }
        let offset = start_line.get().saturating_sub(1);
        let region_at = region_at.read();
        let hidden: HashSet<usize> = folded
            .iter()
            .filter_map(|start| region_at.get(start))
            .flat_map(|region| region.start + 1 + offset..=region.end + offset)
            .collect();
        Arc::new(all.read().iter().filter(|line| !hidden.contains(&line.number)).cloned().collect())
    });
    let collapsible = Memo::new(move |_| max_lines.get().is_some_and(|max| all.read().len() > max));
    let label = move || {
        label.get().unwrap_or_else(|| language.get().map_or("Code".into(), |language| format!("{language} code")))
    };
    let block = Block {
        code,
        language,
        resolved_language,
        lines: all,
        shown,
        show_line_numbers,
        start_line,
        wrap: Controlled::new(move || wrap.get(), default_wrap, on_wrap_change),
        max_lines,
        collapsible,
        expanded: Controlled::new(move || expanded.get(), default_expanded, on_expanded_change),
        streaming,
        selectable,
        selected: Controlled::new(
            move || selected_lines.map(|s| s.get()),
            default_selected_lines,
            on_selected_lines_change,
        ),
        anchor: StoredValue::new(None),
        foldable,
        regions,
        region_at,
        folded,
        label: Signal::derive(label),
        complete_announcement,
        content_id: auto_id(MaybeProp::default()),
        actions: RwSignal::new(None),
        has_header: RwSignal::new(false),
        has_content: RwSignal::new(false),
    };
    let has_diff = Memo::new(move |_| all.read().iter().any(|line| line.state.diff.is_some()));
    let class = move || {
        let variant = match variant.get() {
            CodeBlockVariant::Default => style::ROOT_SURFACE,
            CodeBlockVariant::Ghost => style::ROOT_GHOST,
        };
        cn!(style::ROOT, variant, class.get().unwrap_or_default())
    };
    view! {
        <div
            data-slot="code-block"
            data-variant=move || match variant.get() {
                CodeBlockVariant::Default => "default",
                CodeBlockVariant::Ghost => "ghost",
            }
            data-streaming=move || yes(streaming.get())
            data-has-diff=move || yes(has_diff.get())
            data-foldable=move || yes(foldable.get())
            data-gutter-channel=move || yes(foldable.get())
            data-has-header=move || yes(block.has_header.get())
            class=class
        >
            <Provider value=block>
                {children.map(|c| c())}
                {move || (!block.has_content.get()).then(|| surface(block, true, MaybeProp::default()))}
            </Provider>
        </div>
    }
}

/// Le code lui-même, à placer où l'on veut dans le bloc, par exemple dans une `ScrollArea`, qui le fait alors défiler.
/// Sans ce composant, le bloc affiche le code à la suite de ses enfants.
#[component]
pub fn CodeBlockContent(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let block = use_context::<Block>().expect("CodeBlockContent se place dans un CodeBlock");
    declare(block.has_content);
    surface(block, false, class)
}

/// Signale au bloc qu'un élément est présent, jusqu'à son retrait.
pub(super) fn declare(presence: RwSignal<bool>) {
    presence.set(true);
    // Le serveur abandonne un élément dès que son HTML est écrit, avant la suite du bloc.
    if in_browser() {
        on_cleanup(move || {
            presence.try_set(false);
        });
    }
}

/// `Some("true")` quand la condition est vraie.
pub(super) fn yes(on: bool) -> Option<&'static str> {
    on.then_some("true")
}

/// Vrai si la vue est arrivée à la fin, à quelques pixels près.
fn is_at_end(el: &Element) -> bool {
    el.scroll_height() - el.scroll_top() - el.client_height() < 24
}

fn overflows(el: &Element) -> bool {
    el.scroll_height() > el.client_height() + 1
}

/// Élément qui fait défiler le code : le bloc, un de ses parents, ou la page.
fn scroller_of(viewport: &HtmlElement) -> Element {
    if overflows(viewport) {
        return viewport.clone().into();
    }
    let body = document().body().map(Element::from);
    let mut parent = viewport.parent_element();
    while let Some(el) = parent.filter(|el| Some(el) != body.as_ref()) {
        let style = window().get_computed_style(&el).ok().flatten();
        let overflow = style.and_then(|style| style.get_property_value("overflow-y").ok()).unwrap_or_default();
        if matches!(overflow.as_str(), "auto" | "scroll" | "overlay") && overflows(&el) {
            return el;
        }
        parent = el.parent_element();
    }
    document().scrolling_element().filter(overflows).unwrap_or_else(|| viewport.clone().into())
}

/// Garde la fin du code en vue pendant qu'il arrive, tant que le lecteur n'est pas remonté.
fn follow_stream(block: Block, viewport: ElementSlot, follows: StoredValue<bool>) {
    let count = Memo::new(move |_| block.shown.read().len());
    Effect::new(move |_| {
        count.track();
        let Some(viewport) = viewport.get().filter(|_| block.streaming.get()) else { return };
        let scroller = scroller_of(&viewport);
        if scroller == *viewport {
            return;
        }
        let is_page = document().scrolling_element().is_some_and(|page| page == scroller);
        let target: EventTarget = if is_page { window().into() } else { scroller.clone().into() };
        hold(listen_scroll(&target, "scroll", true, move |_: Event| follows.set_value(is_at_end(&scroller))));
    });
    Effect::new(move |_| {
        block.shown.track();
        if block.streaming.get() {
            // Les nouvelles lignes sont dans la page avant la prochaine image.
            request_animation_frame(move || {
                if let Some(viewport) = viewport.get().filter(|_| follows.try_get_value() == Some(true)) {
                    let scroller = scroller_of(&viewport);
                    scroller.set_scroll_top(scroller.scroll_height());
                }
            });
        }
    });
}

/// Zone du code. `scrolls` : elle défile elle-même, sinon c'est ce qui l'entoure.
fn surface(block: Block, scrolls: bool, class: MaybeProp<String>) -> impl IntoView {
    let viewport = ElementSlot::new();
    let active = RwSignal::new(None::<usize>);
    let follows = StoredValue::new(true);
    follow_stream(block, viewport, follows);

    let announcement = RwSignal::new(None::<String>);
    Effect::new(move |was_streaming: Option<bool>| {
        let is_streaming = block.streaming.get();
        if was_streaming == Some(true) && !is_streaming {
            let count = block.shown.with_untracked(|lines| lines.len());
            let default = || format!("Code generation complete, {count} lines.");
            announcement.set(block.complete_announcement.get_untracked().or_else(|| Some(default())));
        }
        is_streaming
    });

    // Un seul écouteur pour toutes les lignes. La marge n'appartient à aucune : y passer garde la ligne active.
    let track = move |target: Option<EventTarget>| {
        if !block.selectable.get_untracked() && block.actions.with_untracked(Option::is_none) {
            return;
        }
        let row = target
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|target| target.closest("[data-code-line]").ok().flatten());
        if let Some(number) = row.and_then(|row| row.get_attribute("data-code-line")?.parse().ok())
            && active.get_untracked() != Some(number)
        {
            active.set(Some(number));
        }
    };
    let on_keydown = move |ev: KeyboardEvent| {
        if !block.selectable.get_untracked() {
            return;
        }
        let key = ev.key();
        let current = active.get_untracked();
        if key == "Escape" {
            return active.set(None);
        }
        if matches!(key.as_str(), "Enter" | " ")
            && let Some(current) = current
        {
            ev.prevent_default();
            return block.toggle_shown(current, ev.shift_key());
        }
        let is_arrow = matches!(key.as_str(), "ArrowDown" | "ArrowUp");
        if !is_arrow && !matches!(key.as_str(), "Home" | "End") {
            return;
        }
        ev.prevent_default();
        // D'une ligne affichée à l'autre : celles d'une partie repliée sont passées.
        let next = block.shown.with_untracked(|lines| {
            let last = lines.len().checked_sub(1)?;
            let at = lines.iter().position(|line| Some(line.number) == current);
            let next = match key.as_str() {
                "Home" => 0,
                "End" => last,
                "ArrowDown" => at.map_or(0, |at| last.min(at + 1)),
                _ => at.map_or(last, |at| at.saturating_sub(1)),
            };
            Some(lines[next].number)
        });
        let Some(next) = next else { return };
        active.set(Some(next));
        if let Some(row) =
            viewport.get().and_then(|el| el.query_selector(&format!("[data-code-line=\"{next}\"]")).ok()?)
        {
            let options = ScrollIntoViewOptions::new();
            options.set_block(ScrollLogicalPosition::Nearest);
            row.scroll_into_view_with_scroll_into_view_options(&options);
        }
        if is_arrow && ev.shift_key() {
            block.toggle_shown(next, true);
        }
    };

    let caps = move || block.max_lines.get().filter(|_| scrolls && !block.is_expanded());
    let viewport_class = move || {
        cn!(
            "focus-visible:ring-ring/50 relative min-w-0 rounded-[inherit] outline-none focus-visible:ring-[3px]",
            if scrolls { "[scrollbar-width:thin] overflow-auto" } else { "" },
            if caps().is_some() { "max-h-(--cb-max-height)" } else { "" },
            class.get().unwrap_or_default()
        )
    };
    let max_height = move || {
        let lines = caps()?;
        Some(format!("--cb-max-height:calc({lines} * var(--code-block-line-height) + 2 * var(--code-block-padding))"))
    };
    let pre_class = move || {
        cn!(
            style::PRE,
            if block.wrap.get() { "w-full max-w-full min-w-0 break-words whitespace-pre-wrap" } else { "" },
            if block.show_line_numbers.get() { "pl-(--code-block-gutter-width)" } else { "" },
            if block.collapsible.get() && block.is_expanded() { "pb-(--code-block-expand-clearance)" } else { "" }
        )
    };
    // La marge suit le plus grand numéro du document, pas des lignes affichées : replier ne décale rien.
    let digits = Memo::new(move |_| {
        let last = block.lines.with(|lines| lines.last().map(|line| line.number));
        let gutter = block.shown.with(|lines| {
            lines.iter().filter_map(|line| line.gutter.as_deref()).map(|label| label.chars().count()).max()
        });
        last.unwrap_or_else(|| block.start_line.get()).to_string().len().max(gutter.unwrap_or(0)).max(2)
    });
    let pre_style = move || {
        let fold = if block.foldable.get() { "var(--code-block-fold-width) + " } else { "" };
        format!(
            "--code-block-gutter-width:calc({}ch + {fold}var(--code-block-gutter-gap) + var(--code-block-padding));counter-reset:cb-line {}",
            digits.get(),
            block.offset()
        )
    };
    let numbers =
        Memo::new(move |_| block.shown.with(|lines| lines.iter().map(|line| line.number).collect::<Vec<_>>()));
    let focus_mode = Memo::new(move |_| block.lines.with(|lines| lines.iter().any(|line| line.state.focused)));
    let rows =
        Rows { block, active, focus_mode, last: Memo::new(move |_| numbers.with(|numbers| numbers.last().copied())) };
    let active_id = move || {
        let number = active.get().filter(|_| block.selectable.get())?;
        Some(format!("{}-L{number}", block.content_id.get()?))
    };
    view! {
        <div
            data-slot="code-block-content"
            class=cn!("relative min-w-0 rounded-[inherit]", if scrolls { "flex-1 overflow-hidden" } else { "" })
        >
            <span role="status" aria-live="polite" class="sr-only">
                {move || announcement.get()}
            </span>
            <div
                data-slot="code-block-viewport"
                id=move || block.content_id.get()
                role="region"
                aria-label=move || block.label.get()
                aria-busy=move || yes(block.streaming.get())
                aria-activedescendant=active_id
                tabindex="0"
                class=viewport_class
                style=max_height
                on:keydown=on_keydown
                on:scroll=move |_| {
                    if let Some(viewport) = viewport.get() {
                        follows.set_value(is_at_end(&viewport));
                    }
                }
                {..viewport.capture()}
            >
                <pre
                    dir="ltr"
                    data-code-line-numbers=move || yes(block.show_line_numbers.get())
                    data-wrap=move || yes(block.wrap.get())
                    role=move || block.selectable.get().then_some("listbox")
                    data-selectable=move || yes(block.selectable.get())
                    aria-multiselectable=move || yes(block.selectable.get())
                    aria-label=move || block.selectable.get().then(|| format!("{} lines", block.label.get()))
                    class=pre_class
                    style=pre_style
                    on:pointerover=move |ev| track(ev.target())
                    on:pointerleave=move |_| active.set(None)
                    on:focusin=move |ev| track(ev.target())
                >
                    <code
                        data-slot="code-block-code"
                        role=move || block.selectable.get().then_some("presentation")
                    >
                        <For each=move || numbers.get() key=|number| *number children=move |number| rows.row(number) />
                    </code>
                </pre>
            </div>
        </div>
    }
}

/// Ce que partagent les lignes d'une même zone.
#[derive(Clone, Copy)]
struct Rows {
    block: Block,
    active: RwSignal<Option<usize>>,
    focus_mode: Memo<bool>,
    last: Memo<Option<usize>>,
}

/// Centre un élément plus petit que la ligne, sans en changer la hauteur.
const CENTER: &str = "translate-y-[calc((var(--code-block-line-height)-var(--code-block-fold-width))/2)]";

static LINE: LazyLock<String> = LazyLock::new(|| cn!(style::LINE));
static SELECTABLE_LINE: LazyLock<String> = LazyLock::new(|| cn!(style::LINE, "cursor-pointer"));

impl Rows {
    fn row(self, number: usize) -> impl IntoView + use<> {
        let Self { block, active, focus_mode, last } = self;
        let is_active = Memo::new(move |_| active.get() == Some(number));
        // Une ligne retirée garde son dernier contenu jusqu'à sa sortie de la page.
        let line = Memo::new(move |previous: Option<&Arc<CodeBlockLine>>| {
            block.line(number).or_else(|| previous.cloned()).unwrap_or_default()
        });
        let state = Memo::new(move |_| line.with(|line| line.state));
        let source = Memo::new(move |_| (number + 1).saturating_sub(block.start_line.get()));
        let region = Memo::new(move |_| block.region_at.with(|all| all.get(&source.get()).copied()));
        let is_folded = Memo::new(move |_| block.folded.get().contains(&source.get()));
        let is_selected = Memo::new(move |_| block.selected.get().contains(&source.get()));
        let has_caret = move || block.streaming.get() && last.get() == Some(number);
        let selectable = block.selectable;
        let when_selectable = move |value: &'static str| selectable.get().then_some(value);

        let on_mousedown = move |ev: MouseEvent| {
            // Le navigateur étendrait aussi la sélection de texte.
            if selectable.get_untracked() && ev.shift_key() {
                ev.prevent_default();
            }
        };
        let on_click = move |ev: MouseEvent| {
            if selectable.get_untracked() {
                block.toggle_shown(number, ev.shift_key());
            }
        };
        let toggle_fold = move |ev: MouseEvent| {
            ev.stop_propagation();
            block.toggle_fold(source.get_untracked());
        };
        let toggle = move || {
            region.get().map(|region| {
                let label = move || {
                    let verb = if is_folded.get() { "Unfold" } else { "Fold" };
                    let offset = block.offset();
                    format!("{verb} lines {} to {}", region.start + offset, region.end + offset)
                };
                view! {
                    <button
                        type="button"
                        tabindex=move || when_selectable("-1")
                        data-slot="code-block-fold-toggle"
                        data-state=move || if is_folded.get() { "folded" } else { "unfolded" }
                        aria-expanded=move || if is_folded.get() { "false" } else { "true" }
                        aria-label=label
                        class=move || {
                            cn!(
                                "text-muted-foreground hover:bg-muted hover:text-foreground focus-visible:ring-ring/50 sticky z-20 inline-flex size-(--code-block-fold-width) shrink-0",
                                CENTER,
                                "cursor-pointer items-center justify-center rounded-[4px] align-top outline-none focus-visible:ring-2 -ml-[calc(var(--code-block-fold-width)+0.25rem)] mr-[0.25rem] left-[calc(var(--code-block-gutter-width)-var(--code-block-fold-width)-0.25rem)]",
                                if is_folded.get() { "text-muted-foreground/60" } else { "" }
                            )
                        }
                        on:click=toggle_fold
                    >
                        <svg
                            aria-hidden="true"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2.5"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            class="size-3"
                        >
                            <path d=move || if is_folded.get() { "m9 18 6-6-6-6" } else { "m6 9 6 6 6-6" } />
                        </svg>
                    </button>
                }
            })
        };
        let actions = move || {
            let (_, render, side) = is_active.get().then(|| block.actions.get()).flatten()?;
            // La flèche de pliage occupe déjà la marge.
            let in_gutter = side == CodeBlockLineActionsSide::Gutter && region.get().is_none();
            let class = cn!(
                "text-foreground z-20 items-center gap-1 font-sans whitespace-normal select-none",
                if in_gutter {
                    "absolute top-1/2 left-0 flex -translate-x-1/2 -translate-y-1/2 items-center justify-center"
                } else {
                    "absolute end-2 top-0 flex h-(--code-block-line-height)"
                }
            );
            let content = move || {
                let line = line.get();
                render(CodeBlockActiveLine { line: number, text: line.text.clone(), state: line.state })
            };
            Some(view! {
                <span
                    data-slot="code-block-line-actions"
                    data-side=if in_gutter { "gutter" } else { "end" }
                    contenteditable="false"
                    class=class
                    on:click=|ev| ev.stop_propagation()
                >
                    {content}
                </span>
            })
        };
        let marker = move || {
            let hidden = region.get().filter(|_| is_folded.get()).map(|region| region.end - region.start)?;
            Some(view! {
                <button
                    type="button"
                    tabindex=move || when_selectable("-1")
                    data-slot="code-block-fold-marker"
                    aria-label=format!("Unfold {hidden} hidden lines")
                    class=cn!(
                        "bg-muted/80 text-muted-foreground hover:bg-muted ml-2 inline-flex h-(--code-block-fold-width)",
                        CENTER,
                        "cursor-pointer items-center rounded-sm px-1.5 align-top text-[0.8em] leading-none select-none"
                    )
                    on:click=toggle_fold
                >
                    {format!("... {hidden} lines")}
                </button>
            })
        };
        let caret = move || {
            has_caret().then(|| {
                view! {
                    <span
                        data-slot="code-block-caret"
                        aria-hidden="true"
                        class="ml-0.5 inline-block h-[0.12em] w-[0.55em] translate-y-[0.02em] animate-pulse rounded-[1px] bg-(--code-block-caret-color) motion-reduce:animate-none"
                    />
                }
            })
        };
        // Une ligne vide sans élément disparaîtrait du texte copié.
        let tokens = move || {
            let line = line.read();
            let empty = line.tokens.is_empty().then(|| view! { <br /> });
            (empty, line.tokens.iter().map(token).collect_view())
        };
        view! {
            <span
                data-slot="code-block-line"
                data-code-line=number
                data-gutter=move || line.read().gutter.clone()
                id=move || block.content_id.get().map(|id| format!("{id}-L{number}"))
                data-active=move || yes(is_active.get())
                data-highlighted=move || yes(state.get().highlighted)
                data-diff=move || {
                    state
                        .get()
                        .diff
                        .map(|kind| match kind {
                            CodeBlockDiffKind::Add => "add",
                            CodeBlockDiffKind::Remove => "remove",
                        })
                }
                data-focused=move || yes(state.get().focused)
                data-blurred=move || yes(focus_mode.get() && !state.get().focused)
                data-level=move || {
                    state
                        .get()
                        .level
                        .map(|level| match level {
                            CodeBlockLevel::Error => "error",
                            CodeBlockLevel::Warning => "warning",
                            CodeBlockLevel::Info => "info",
                        })
                }
                data-selected=move || yes(is_selected.get())
                role=move || when_selectable("option")
                aria-selected=move || when_selectable(if is_selected.get() { "true" } else { "false" })
                tabindex=move || when_selectable("-1")
                class=move || if selectable.get() { SELECTABLE_LINE.as_str() } else { LINE.as_str() }
                style=format!("counter-reset:cb-line {}", number.saturating_sub(1))
                on:mousedown=on_mousedown
                on:click=on_click
            >
                {toggle}
                {actions}
                <span data-slot="code-block-line-content">{tokens} {marker} {caret}</span>
            </span>
        }
    }
}

fn token(token: &CodeBlockToken) -> impl IntoView + use<> {
    let mut style = String::new();
    if let Some(color) = &token.color {
        style += &format!("--cb-c:{color};");
    }
    if let Some(color) = &token.color_dark {
        style += &format!("--cb-cd:{color};");
    }
    style += match token.font_style {
        Some(CodeBlockFontStyle::Italic) => "font-style:italic;",
        Some(CodeBlockFontStyle::Bold) => "font-weight:700;",
        Some(CodeBlockFontStyle::Underline) => "text-decoration:underline;",
        None => "",
    };
    style.pop();
    let is_marked = !style.is_empty() || token.word;
    view! {
        <span
            data-slot=is_marked.then_some("code-block-token")
            data-word=yes(token.word)
            class=token.word.then_some("bg-primary/10 ring-primary/20 rounded-sm px-0.5 py-px ring-1 ring-inset")
            style=(!style.is_empty()).then_some(style)
        >
            {token.content.clone()}
        </span>
    }
}
