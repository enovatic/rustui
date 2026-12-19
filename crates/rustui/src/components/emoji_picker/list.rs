//! Grille virtuelle : seules les lignes visibles sont dessinées.

use super::layout::{At, FALLBACK_HEIGHT, LayoutSection, OVERSCAN, VISIBLE_ROWS};
use super::parts::{glyph, is_touch_screen};
use super::{ActiveCell, Computed, Ctx, Emoji, EmojiPickerDataStatus, Layout, Move, Source, ctx};
use crate::behavior::{ElementSlot, flag};
use crate::cn;
use crate::components::button::Button;
use crate::components::generated::{
    ButtonSize, ButtonVariant, Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant,
    EmptyTitle, Skeleton,
};
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::overlay::dom::{active_element, focus, microtask, num, observe_size, prop};
use leptos::prelude::*;
use leptos::web_sys::{FocusEvent, HtmlElement, KeyboardEvent, MouseEvent, PointerEvent};

/// Titre de section de chaque style, à hauteur fixe : la grille place ses lignes sans rien mesurer.
const SECTION_HEADER_CLASS: &str = "sticky top-0 z-1 flex h-(--emoji-picker-header) items-center bg-(--emoji-picker-surface) px-(--emoji-picker-padding) pt-1 text-xs text-muted-foreground select-none style-vega:font-medium style-nova:font-medium style-maia:font-medium style-lyra:font-normal style-mira:font-medium style-luma:font-medium style-rhea:font-medium style-sera:font-semibold style-sera:uppercase style-sera:tracking-wider";

/// Une case est un bouton discret : désignée, seul son fond change, le dessin garde sa taille.
const CELL_CLASS: &str = "mx-auto flex size-(--emoji-picker-cell) cursor-default items-center justify-center text-(length:--emoji-picker-emoji) transition-colors duration-100 select-none data-active:bg-muted aria-disabled:opacity-40 data-selected:bg-primary/10 data-selected:inset-ring-1 data-selected:inset-ring-primary/30 dark:data-selected:bg-primary/20 forced-colors:data-active:outline-2 forced-colors:data-active:outline-solid style-vega:rounded-md style-nova:rounded-lg style-maia:rounded-4xl style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-4xl style-rhea:rounded-2xl style-sera:rounded-none";

/// La case du clavier a le contour de focus d'un bouton, jamais plus large que la marge, et passe au-dessus du titre fixe.
const CELL_FOCUS_CLASS: &str = "data-keyboard:z-2 data-keyboard:border data-keyboard:border-ring style-vega:data-keyboard:ring-[length:min(3px,var(--emoji-picker-gutter))] style-vega:data-keyboard:ring-ring/50 style-nova:data-keyboard:ring-[length:min(3px,var(--emoji-picker-gutter))] style-nova:data-keyboard:ring-ring/50 style-maia:data-keyboard:ring-[length:min(3px,var(--emoji-picker-gutter))] style-maia:data-keyboard:ring-ring/50 style-lyra:data-keyboard:ring-1 style-lyra:data-keyboard:ring-ring/50 style-mira:data-keyboard:ring-2 style-mira:data-keyboard:ring-ring/30 style-luma:data-keyboard:ring-[length:min(3px,var(--emoji-picker-gutter))] style-luma:data-keyboard:ring-ring/30 style-rhea:data-keyboard:ring-[length:min(3px,var(--emoji-picker-gutter))] style-rhea:data-keyboard:ring-ring/30 style-sera:data-keyboard:ring-2 style-sera:data-keyboard:ring-ring/30";

/// Pas de barre de défilement : un fondu à chaque bout où il reste des lignes le dit. Le clavier le coupe, il effacerait
/// aussi le contour de focus. `--emoji-picker-fade-size` règle sa hauteur.
const LIST_CLASS: &str = "relative h-(--emoji-picker-list-height) min-h-[calc(var(--emoji-picker-header)+var(--emoji-picker-cell)*2)] overflow-y-auto overscroll-contain outline-none [scrollbar-width:none] data-keyboard:[--emoji-picker-fade-size:0px] [&::-webkit-scrollbar]:hidden [mask-image:linear-gradient(to_bottom,#000_var(--emoji-picker-header),transparent_var(--emoji-picker-header),#000_calc(var(--emoji-picker-header)+var(--emoji-picker-fade-start,0px)),#000_calc(100%-var(--emoji-picker-fade-end,0px)),transparent)] data-overflow-start:[--emoji-picker-fade-start:var(--emoji-picker-fade-size,calc(var(--emoji-picker-cell)*2/3))] data-overflow-end:[--emoji-picker-fade-end:var(--emoji-picker-fade-size,calc(var(--emoji-picker-cell)*2/3))]";

/// Hauteur défilée, avec sa partie décimale sur un écran agrandi.
fn scroll_top(list: &HtmlElement) -> f64 {
    prop(list, "scrollTop").as_f64().unwrap_or_default()
}

#[derive(Clone, Copy)]
struct Grid {
    ctx: Ctx,
    /// Première et dernière ligne dessinées.
    range: RwSignal<(usize, usize)>,
    /// Où la grille s'est elle-même défilée : tout autre défilement vient de la personne.
    scrolled_to: StoredValue<Option<f64>>,
    /// Un appui sur le fond de la grille lui donne le focus sans désigner de case.
    pointer_down: StoredValue<bool>,
    /// Le repère du clavier se voit, et coupe les fondus.
    keyboard: Memo<bool>,
}

impl Grid {
    fn scroll(self, list: &HtmlElement, top: f64) {
        let _ = js_sys::Reflect::set(list, &"scrollTop".into(), &top.into());
        self.scrolled_to.set_value(Some(scroll_top(list)));
    }

    fn view_height(list: &HtmlElement) -> f64 {
        match list.client_height() {
            0 => FALLBACK_HEIGHT,
            height => f64::from(height),
        }
    }

    /// Relit les lignes à dessiner, les fondus et la section en haut de la grille.
    fn update(self) {
        let Some(list) = self.ctx.list.peek() else { return };
        let (layout, size) = (self.ctx.layout.get_untracked(), self.ctx.size.get_untracked());
        let (height, top) = (Self::view_height(&list), scroll_top(&list));
        let last = layout.rows.len().saturating_sub(1);
        let range = (layout.row_at(top).saturating_sub(OVERSCAN), (layout.row_at(top + height) + OVERSCAN).min(last));
        if self.range.get_untracked() != range {
            self.range.set(range);
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        self.ctx.page_rows.set_value(((height - size.header) / size.cell).floor().max(1.0) as usize);
        let bottom = top + f64::from(list.client_height());
        let _ = list.toggle_attribute_with_force("data-overflow-start", top > 1.0);
        let _ = list.toggle_attribute_with_force("data-overflow-end", bottom < f64::from(list.scroll_height()) - 1.0);
        let section = layout.section_at(top + 1.0).map(|section| section.id.clone());
        if self.ctx.active_section.with_untracked(|current| *current != section) {
            self.ctx.active_section.set(section);
        }
    }

    /// Garde la case du clavier visible, sous le titre fixe et au-dessus du bord.
    fn follow(self, list: &HtmlElement, at: At) {
        let (layout, size) = (self.ctx.layout.get_untracked(), self.ctx.size.get_untracked());
        let Some(row) = layout.rows.get(at.0) else { return };
        let (above, height) = (row.top - size.header, Self::view_height(list));
        let below = row.top + size.cell + size.gutter;
        if above < scroll_top(list) {
            self.scroll(list, above);
        } else if below > scroll_top(list) + height {
            self.scroll(list, below - height);
        }
        self.update();
    }

    /// Suit ce qui change la grille : la recherche, les sections, un onglet, le clavier et la taille.
    fn watch(self) {
        let ctx = self.ctx;
        Effect::new(move |_| {
            ctx.query.track();
            if let Some(list) = ctx.list.get() {
                self.scroll(&list, 0.0);
                self.update();
            }
        });
        Effect::new(move |_| {
            ctx.layout.track();
            self.update();
            // Les lignes peuvent n'être posées qu'après cet effet : la hauteur à faire défiler se relit ensuite.
            microtask(move || {
                if !self.range.is_disposed() {
                    self.update();
                }
            });
        });
        Effect::new(move |_| {
            let (Some(list), Some(target), layout) = (ctx.list.get(), ctx.jump.get(), ctx.layout.get()) else { return };
            let Some(top) = layout.sections.iter().find(|section| section.id == target).map(|section| section.top)
            else {
                return;
            };
            ctx.jump.set(None);
            // Après la pose des lignes : avant, la grille d'une recherche est trop courte pour défiler jusque-là.
            microtask(move || {
                if !self.range.is_disposed() {
                    self.scroll(&list, top);
                    self.update();
                }
            });
        });
        Effect::new(move |_| {
            let by_keyboard = ctx.active.with(|cell| cell.as_ref().is_some_and(|cell| cell.source == Source::Keyboard));
            ctx.layout.track();
            let (Some(list), Some(at), true) = (ctx.list.get(), ctx.position.get(), by_keyboard) else { return };
            self.follow(&list, at);
        });
        Effect::new(move |_| {
            let (auto, size) = (ctx.auto_columns.get(), ctx.size.get());
            let Some(list) = ctx.list.get() else { return };
            let measured = list.clone();
            let measure = move || {
                let width = f64::from(measured.client_width());
                if auto && width > 0.0 {
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    let columns = ((width - size.gutter * 2.0) / size.cell).floor().max(1.0) as usize;
                    if ctx.measured.get_untracked() != Some(columns) {
                        ctx.measured.set(Some(columns));
                    }
                }
                self.update();
            };
            measure();
            observe_size(&list, measure);
        });
    }

    /// Lignes à dessiner d'une section. Celle de la case désignée l'est toujours : la recherche y renvoie par son
    /// identifiant.
    fn rows_of(self, section: &LayoutSection, columns: usize) -> Vec<usize> {
        let (start, end) = self.range.get();
        let own = section.first_row..section.first_row + section.len.div_ceil(columns);
        let active = self.ctx.position.get().map(|(row, _)| row);
        own.filter(|row| (start..=end).contains(row) || active == Some(*row)).collect()
    }

    /// Un appui garde le focus dans la recherche, pour que la frappe continue. Sur un écran tactile, il va à la grille : la
    /// recherche ferait monter le clavier.
    fn press_cell(self, ev: &PointerEvent) {
        ev.prevent_default();
        let (search, list) = (self.ctx.search.peek(), self.ctx.list.peek());
        let focused = active_element();
        if focused.is_some() && (focused == search || focused == list) {
            return;
        }
        let target = if ev.pointer_type() == "touch" { list.clone() } else { search.or_else(|| list.clone()) };
        if target == list {
            self.pointer_down.set_value(true);
        }
        if let Some(target) = target {
            focus(&target, true);
        }
    }

    fn cell(self, section: &LayoutSection, at: At, rank: usize, emoji: Emoji) -> impl IntoView + use<> {
        let ctx = self.ctx;
        let active = Memo::new(move |_| ctx.position.get() == Some(at));
        let selected = {
            let emoji = emoji.clone();
            Memo::new(move |_| ctx.is_selected(&emoji))
        };
        let refused = move || ctx.full.get() && !selected.get();
        let name = {
            let label = emoji.label.clone();
            move || (ctx.labels().format_label)(&label)
        };
        let cell = ActiveCell { section: section.id.clone(), id: emoji.id.clone(), source: Source::Pointer };
        let hover = move |_| {
            let pointed =
                ctx.active.with_untracked(|own| own.as_ref().is_some_and(|own| own.source == Source::Pointer));
            if !(active.get_untracked() && pointed) {
                ctx.set_active(Some(cell.clone()));
            }
        };
        let choose = {
            let emoji = emoji.clone();
            move |ev: MouseEvent| {
                if !untrack(refused) {
                    ctx.pick(&emoji, ev.shift_key());
                }
            }
        };
        view! {
            <div
                id=move || ctx.option_id(at)
                role="option"
                aria-label=name
                aria-selected=move || {
                    let on = if ctx.value_mode.get() { selected.get() } else { active.get() };
                    if on { "true" } else { "false" }
                }
                aria-disabled=move || refused().then_some("true")
                aria-posinset=(rank + 1).to_string()
                aria-setsize=section.len.to_string()
                data-slot="emoji-picker-emoji"
                data-active=move || flag(active.get())
                data-keyboard=move || flag(active.get() && self.keyboard.get())
                data-selected=move || (selected.get() && ctx.value_mode.get()).then_some("true")
                class=cn!(CELL_CLASS, CELL_FOCUS_CLASS)
                on:pointerdown=move |ev| self.press_cell(&ev)
                on:pointermove=hover
                on:click=choose
            >
                {move || glyph(ctx, Some(emoji.clone()), ctx.toned(&emoji), "")}
            </div>
        }
    }

    fn section(self, layout: Computed<Layout>, index: usize) -> impl IntoView {
        let ctx = self.ctx;
        let columns = ctx.columns.get_untracked();
        let header = move || ctx.list_id.get().map(|list| format!("{list}-{index}"));
        let own = layout.clone();
        let rows = Memo::new(move |_| self.rows_of(&own.sections[index], columns));
        let section = &layout.sections[index];
        let (id, label) = (section.id.clone(), section.label.clone());
        let place = format!("top:{}px;height:{}px", num(section.top), num(section.height));
        let row = move |at: usize| {
            let (section, row) = (&layout.sections[index], &layout.rows[at]);
            let first = (at - section.first_row) * columns;
            let cells = row.cells.iter().enumerate();
            let cells = cells.map(|(col, emoji)| self.cell(section, (at, col), first + col, emoji.clone()));
            view! {
                <div
                    role="presentation"
                    class="absolute inset-x-(--emoji-picker-gutter) grid grid-cols-[repeat(var(--emoji-picker-columns),minmax(0,1fr))]"
                    style=format!("top:{}px", num(row.top - section.top))
                >
                    {cells.collect_view()}
                </div>
            }
        };
        view! {
            <div
                role="group"
                aria-labelledby=header
                data-slot="emoji-picker-section"
                data-section=id
                class="absolute inset-x-0"
                style=place
            >
                <div id=header data-slot="emoji-picker-section-header" class=SECTION_HEADER_CLASS>
                    {label}
                </div>
                <For each=move || rows.get() key=|row| *row children=row />
            </div>
        }
    }

    /// Les sections qui ont une ligne à dessiner, dans un bloc de la hauteur de toute la grille.
    fn sections(self) -> impl IntoView {
        let ctx = self.ctx;
        let shown = Memo::new(move |_| {
            let (layout, columns) = (ctx.layout.get(), ctx.columns.get());
            let seen = |index: &usize| !self.rows_of(&layout.sections[*index], columns).is_empty();
            let seen: Vec<usize> = (0..layout.sections.len()).filter(seen).collect();
            (layout, seen)
        });
        let each = move || {
            let (layout, seen) = shown.get();
            seen.into_iter().map(|index| (layout.clone(), index)).collect::<Vec<_>>()
        };
        view! {
            <div class="relative" style=move || format!("height:{}px", num(ctx.layout.read().height))>
                <For
                    each=each
                    key=|(layout, index)| (std::sync::Arc::as_ptr(&layout.0).addr(), *index)
                    children=move |(layout, index)| self.section(layout, index)
                />
            </div>
        }
    }
}

fn waiting(ctx: Ctx) -> impl IntoView {
    let places = move || 0..ctx.columns.get() * 5;
    view! {
        <div role="status" aria-label=move || ctx.labels().loading class="flex flex-col">
            <div class="flex h-(--emoji-picker-header) items-center px-(--emoji-picker-padding) pt-1">
                <Skeleton class="h-3 w-24" />
            </div>
            <div class="grid grid-cols-[repeat(var(--emoji-picker-columns),minmax(0,1fr))] px-(--emoji-picker-gutter)">
                <For each=places key=|place| *place let:_place>
                    <div class="flex size-(--emoji-picker-cell) items-center justify-center">
                        <Skeleton class="size-(--emoji-picker-emoji) rounded-full" />
                    </div>
                </For>
            </div>
        </div>
    }
}

fn failed(ctx: Ctx) -> impl IntoView {
    view! {
        <Empty class="h-full">
            <EmptyHeader>
                <EmptyTitle>{move || ctx.labels().error}</EmptyTitle>
            </EmptyHeader>
            <EmptyContent>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on:click=move |_| ctx.loading.retry()>
                    {move || ctx.labels().retry}
                </Button>
            </EmptyContent>
        </Empty>
    }
}

fn nothing_found(ctx: Ctx) -> impl IntoView {
    view! {
        <Empty data_slot="emoji-picker-empty" class="h-full">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon>
                    <Icon icon=lucide::SEARCH_ICON />
                </EmptyMedia>
                <EmptyTitle>{move || ctx.labels().empty}</EmptyTitle>
                <EmptyDescription>{move || ctx.labels().empty_hint}</EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}

/// La grille d'emojis. Les titres restent en vue pendant que leurs lignes défilent. Elle montre aussi l'attente, l'échec et
/// l'absence de résultat.
///
/// Les attributs `attr:` et `on:` vont à la liste.
#[component]
pub fn EmojiPickerList(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let ctx = ctx();
    let status = ctx.loading.status;
    let ready = Memo::new(move |_| status.get() == EmojiPickerDataStatus::Ready);
    let empty = Memo::new(move |_| ready.get() && ctx.layout.read().rows.is_empty());
    let grid = Grid {
        ctx,
        range: RwSignal::new((0, VISIBLE_ROWS + OVERSCAN)),
        scrolled_to: StoredValue::new(None),
        pointer_down: StoredValue::new(false),
        keyboard: Memo::new(move |_| {
            let by_keyboard = ctx.active.with(|cell| cell.as_ref().is_some_and(|cell| cell.source == Source::Keyboard));
            ctx.focused.get() && by_keyboard && ctx.position.get().is_some()
        }),
    };
    Effect::new(move |_| ctx.wanted.set(true));

    let on_scroll = move |_| {
        let Some(list) = ctx.list.peek() else { return };
        let own = grid.scrolled_to.get_value().is_some_and(|mark| (scroll_top(&list) - mark).abs() <= 1.0);
        if !own {
            ctx.release_keyboard();
        }
        grid.update();
    };
    let on_focus = move |ev: FocusEvent| {
        ctx.focused.set(true);
        if ev.target() != ev.current_target() {
            return;
        }
        let from_pointer = grid.pointer_down.get_value() || is_touch_screen();
        grid.pointer_down.set_value(false);
        let held = ctx.active.with_untracked(|cell| cell.as_ref().is_some_and(|cell| cell.source == Source::Keyboard));
        // Tab entre par le premier emoji visible ; un repère déjà posé au clavier reste où il est.
        if !from_pointer && !held {
            ctx.moved(Move::Visible);
        }
    };
    let on_key = move |ev: KeyboardEvent| {
        if ev.default_prevented() || ev.target() != ev.current_target() {
            return;
        }
        // Une lettre tapée dans la grille continue la recherche.
        let key = ev.key();
        let typed = (key.chars().count() == 1 && key != " ") || key == "Backspace";
        let plain = !ev.is_composing() && !ev.alt_key() && !ev.ctrl_key() && !ev.meta_key();
        match ctx.search.peek().filter(|_| typed && plain) {
            Some(search) => drop(search.focus()),
            None => ctx.navigate(&ev, false),
        }
    };
    let announced = move || {
        let announcement = ctx.announcement.get();
        if !announcement.is_empty() || !ctx.searching.get() || !ready.get() {
            return (!announcement.is_empty()).then_some(announcement);
        }
        Some((ctx.labels().format_result_count)(ctx.layout.read().count()))
    };
    let target = ElementSlot::new();
    let view = forward_attrs(target, move |attrs| {
        view! {
            <div
                {..ctx.list.capture()}
                {..target.capture()}
                {..attrs}
                id=move || ctx.list_id.get()
                role="listbox"
                aria-label=move || ctx.labels().list
                aria-multiselectable=ctx.multiple.then_some("true")
                aria-busy=move || (!ready.get()).then_some("true")
                aria-activedescendant=move || ctx.position.get().and_then(|at| ctx.option_id(at))
                tabindex=move || if ctx.disabled.get() || !ready.get() || empty.get() { "-1" } else { "0" }
                data-slot="emoji-picker-list"
                data-keyboard=move || flag(grid.keyboard.get())
                class=move || cn!(LIST_CLASS, class.get().unwrap_or_default())
                on:scroll=on_scroll
                on:pointerdown=move |ev| {
                    if !ev.default_prevented() {
                        grid.pointer_down.set_value(true);
                    }
                }
                on:focusin=on_focus
                on:focusout=move |_| {
                    grid.pointer_down.set_value(false);
                    ctx.focused.set(false);
                }
                on:keydown=on_key
            >
                {move || ready.get().then(|| grid.sections())}
                {move || {
                    let waits = matches!(status.get(), EmojiPickerDataStatus::Idle | EmojiPickerDataStatus::Loading);
                    waits.then(|| waiting(ctx))
                }}
                {move || (status.get() == EmojiPickerDataStatus::Error).then(|| failed(ctx))}
                {move || empty.get().then(|| nothing_found(ctx))}
            </div>
            <div role="status" aria-live="polite" class="sr-only">
                {announced}
            </div>
        }
        .into_any()
    });
    grid.watch();
    view
}
