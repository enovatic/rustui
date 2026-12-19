//! En-tête d'une colonne : d'après `data-grid-column-header.tsx` (MIT, ReUI).

use super::sizing::{closest, scroll_viewport};
use super::{DataGridContext, use_data_grid};
use crate::cn;
use crate::components::button::{Button, button_as};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger,
    DropdownMenuTrigger,
};
use crate::components::generated::{ButtonSize, ButtonVariant};
use crate::icons::{Icon, IconData, lucide};
use crate::overlay::dom::{current_of, focus};
use crate::table::{GridColumn, PinSide, SortDirection};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, MouseEvent};

const BUTTON: &str = "text-secondary-foreground/80 hover:bg-secondary data-[state=open]:bg-secondary hover:text-foreground data-[state=open]:text-foreground px-2 font-normal h-6 style-vega:rounded-md style-nova:rounded-lg style-maia:rounded-full style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-full style-sera:rounded-none style-rhea:rounded-full";

/// Présentation d'un en-tête, selon ce que la colonne permet.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Menu,
    Button,
    Label,
}

/// Sections du menu d'une colonne.
#[derive(Clone, Copy, PartialEq)]
struct Sections {
    filter: bool,
    sort: bool,
    pin: bool,
    move_: bool,
    visibility: bool,
}

/// Titre d'une colonne, avec le tri et, selon la disposition du tableau, un menu pour l'épingler, la déplacer ou la masquer.
#[component]
pub fn DataGridColumnHeader(
    column: GridColumn,
    /// Sans titre, celui de la colonne est repris.
    #[prop(into, optional)]
    title: MaybeProp<String>,
    /// Placée avant le titre.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// Filtre placé en tête du menu.
    #[prop(into, optional)]
    filter: Option<ViewFn>,
    /// Ajoute au menu la liste des colonnes, si la disposition du tableau le permet.
    #[prop(optional)]
    visibility: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let grid = use_data_grid();
    let label = column.label();
    let title = Signal::derive(move || title.get().unwrap_or_else(|| label.clone()));
    let column = StoredValue::new(column);
    let has_filter = filter.is_some();
    let sections = move || {
        let layout = grid.layout();
        Sections {
            filter: has_filter,
            sort: column.with_value(GridColumn::can_sort),
            pin: layout.columns_pinnable && column.with_value(GridColumn::can_pin),
            move_: layout.columns_movable,
            visibility: layout.columns_visibility && visibility,
        }
    };
    let kind = Memo::new(move |_| {
        let sections = sections();
        if sections.filter || sections.pin || sections.move_ || sections.visibility {
            Kind::Menu
        } else if sections.sort || grid.layout().columns_resizable && column.with_value(GridColumn::can_resize) {
            Kind::Button
        } else {
            Kind::Label
        }
    });
    let button_class = Signal::derive(move || cn!(BUTTON, class.get().unwrap_or_default()));
    let icon = StoredValue::new(icon);
    let content = move || {
        view! { {icon.with_value(|icon| icon.as_ref().map(ViewFn::run))} {move || title.get()} }
    };
    let sort_icon = move || {
        column.with_value(GridColumn::can_sort).then(|| match column.with_value(GridColumn::sorted) {
            Some(SortDirection::Descending) => view! { <Icon icon=lucide::ARROW_DOWN_ICON class="size-3.25" /> },
            Some(SortDirection::Ascending) => view! { <Icon icon=lucide::ARROW_UP_ICON class="size-3.25" /> },
            None => view! { <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON class="mt-px size-3.25" /> },
        })
    };
    let filter = StoredValue::new(filter);
    move || match kind.get() {
        Kind::Menu => view! {
            <div class="-ms-2 flex h-full items-center justify-between gap-1.5">
                <DropdownMenu>
                    <DropdownMenuTrigger
                        render=button_as(ButtonVariant::Ghost, ButtonSize::Default).with_class(button_class)
                        disabled=grid.is_loading
                    >
                        {content()}
                        {sort_icon}
                    </DropdownMenuTrigger>
                    <DropdownMenuContent class="w-40">
                        {move || menu(grid, column, filter, sections())}
                    </DropdownMenuContent>
                </DropdownMenu>
                {unpin_button(grid, column, title)}
            </div>
        }
        .into_any(),
        Kind::Button => view! {
            <div class="-ms-2 flex h-full items-center">
                <Button
                    variant=ButtonVariant::Ghost
                    class=button_class
                    disabled=grid.is_loading
                    on:click=move |_| cycle_sorting(column)
                >
                    {content()}
                    {sort_icon}
                </Button>
            </div>
        }
        .into_any(),
        Kind::Label => {
            let class = move || {
                cn!(
                    "text-secondary-foreground/80 inline-flex h-full items-center gap-1.5 font-normal [&_svg]:opacity-60 text-[0.8125rem] leading-[calc(1.125/0.8125)] [&_svg]:size-3.5",
                    class.get().unwrap_or_default()
                )
            };
            view! { <div class=class>{content()}</div> }.into_any()
        }
    }
}

/// Croissant, décroissant, puis aucun tri.
fn cycle_sorting(column: StoredValue<GridColumn>) {
    column.with_value(|column| {
        if !column.can_sort() {
            return;
        }
        match untrack(|| column.sorted()) {
            None => column.sort(false),
            Some(SortDirection::Ascending) => column.sort(true),
            Some(SortDirection::Descending) => column.clear_sorting(),
        }
    });
}

/// Épinglée au début, une colonne peut avoir sa poignée de redimensionnement sous le bouton : il s'en écarte.
fn unpin_button(grid: DataGridContext, column: StoredValue<GridColumn>, title: Signal<String>) -> impl IntoView {
    let spot = move || column.with_value(|column| grid.spot(column.id(), |spot| (spot.pinned, spot.last)));
    let pinned = Memo::new(move |_| {
        grid.layout().columns_pinnable
            && column.with_value(GridColumn::can_pin)
            && spot().is_some_and(|(pinned, _)| pinned.is_some())
    });
    let class = move || {
        let clears = grid.layout().columns_resizable
            && column.with_value(GridColumn::can_resize)
            && spot() == Some((Some(PinSide::Start), false));
        cn!("-me-1 flex min-w-7 shrink-[999]", if clears { "pe-4" } else { "" })
    };
    let label = move || (grid.i18n.get().unpin_column)(&title.get());
    let unpin = move |ev: MouseEvent| {
        let button = current_of(&ev);
        let cell = button.as_ref().and_then(|button| closest(button, "th"));
        let area = button.as_ref().and_then(scroll_viewport);
        column.with_value(|column| column.pin(None));
        // Le bouton disparaît avec l'épinglage : le focus passe au titre de la colonne.
        request_animation_frame(move || {
            let trigger = cell.filter(|cell| cell.is_connected()).and_then(|cell| {
                cell.query_selector("[data-slot=\"dropdown-menu-trigger\"]").ok()??.dyn_into::<HtmlElement>().ok()
            });
            if let Some(el) = trigger.or(area) {
                focus(&el, false);
            }
        });
    };
    let button = move || {
        view! {
            <span class=class>
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    class="style-vega:rounded-md style-nova:rounded-lg style-maia:rounded-full style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-full style-sera:rounded-none style-rhea:rounded-full size-7"
                    on:click=unpin
                    attr:aria-label=label
                    attr:title=label
                >
                    <Icon icon=lucide::PIN_OFF_ICON class="size-3.5! opacity-50!" />
                </Button>
            </span>
        }
    };
    move || pinned.get().then(button)
}

// ------------------------------------------------------------------ menu

fn check(on: impl Fn() -> bool + Send + Sync + 'static) -> impl IntoView {
    move || on().then(|| view! { <Icon icon=lucide::CHECK_ICON class="text-primary size-4 opacity-100!" /> })
}

fn menu(
    grid: DataGridContext,
    column: StoredValue<GridColumn>,
    filter: StoredValue<Option<ViewFn>>,
    sections: Sections,
) -> impl IntoView {
    let Sections { filter: has_filter, sort, pin, move_, visibility } = sections;
    view! {
        {has_filter
            .then(|| {
                view! {
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>
                            {filter.with_value(|filter| filter.as_ref().map(ViewFn::run))}
                        </DropdownMenuLabel>
                    </DropdownMenuGroup>
                }
            })}
        {(has_filter && sort).then(|| view! { <DropdownMenuSeparator /> })}
        {sort.then(|| view! { {sort_item(grid, column, false)} {sort_item(grid, column, true)} })}
        {(pin && (has_filter || sort)).then(|| view! { <DropdownMenuSeparator /> })}
        {pin.then(|| view! { {pin_item(grid, column, PinSide::Start)} {pin_item(grid, column, PinSide::End)} })}
        {(move_ && (has_filter || sort || pin)).then(|| view! { <DropdownMenuSeparator /> })}
        {move_.then(|| view! { {move_item(grid, column, PinSide::Start)} {move_item(grid, column, PinSide::End)} })}
        {(visibility && (has_filter || sort || pin || move_)).then(|| view! { <DropdownMenuSeparator /> })}
        {visibility.then(|| columns_item(grid))}
    }
}

fn sort_item(grid: DataGridContext, column: StoredValue<GridColumn>, desc: bool) -> impl IntoView {
    let wanted = if desc { SortDirection::Descending } else { SortDirection::Ascending };
    let icon = if desc { lucide::ARROW_DOWN_ICON } else { lucide::ARROW_UP_ICON };
    let on = move || column.with_value(GridColumn::sorted) == Some(wanted);
    let label = move || if desc { grid.i18n.get().sort_descending } else { grid.i18n.get().sort_ascending };
    let choose = move |_| {
        let on = untrack(on);
        column.with_value(|column| if on { column.clear_sorting() } else { column.sort(desc) });
    };
    view! {
        <DropdownMenuItem on:click=choose>
            <Icon icon=icon class="size-3.5!" />
            <span class="grow">{label}</span>
            {check(on)}
        </DropdownMenuItem>
    }
}

fn pin_item(grid: DataGridContext, column: StoredValue<GridColumn>, side: PinSide) -> impl IntoView {
    let start = side == PinSide::Start;
    let icon = if start { lucide::ARROW_LEFT_TO_LINE_ICON } else { lucide::ARROW_RIGHT_TO_LINE_ICON };
    let on = move || column.with_value(GridColumn::pinned) == Some(side);
    let label = move || if start { grid.i18n.get().pin_column_start } else { grid.i18n.get().pin_column_end };
    let choose = move |_| {
        let on = untrack(on);
        column.with_value(|column| column.pin((!on).then_some(side)));
    };
    view! {
        <DropdownMenuItem on:click=choose>
            <Icon icon=icon class="size-3.5!" />
            <span class="grow">{label}</span>
            {check(on)}
        </DropdownMenuItem>
    }
}

/// Colonne affichée juste avant ou juste après, dans le même groupe épinglé ou libre.
fn neighbour(grid: DataGridContext, column: &GridColumn, side: PinSide) -> Option<String> {
    grid.plan.with(|plan| {
        let at = plan.0.iter().position(|spot| spot.column.id() == column.id())?;
        let next = match side {
            PinSide::Start => plan.0.get(at.checked_sub(1)?)?,
            PinSide::End => plan.0.get(at + 1)?,
        };
        (next.pinned == plan.0[at].pinned).then(|| next.column.id().to_string())
    })
}

/// Replace la colonne à côté de sa voisine. Les colonnes masquées ou épinglées gardent leur place.
fn move_beside(column: &GridColumn, neighbour: &str, side: PinSide) {
    let table = column.table();
    let order = untrack(|| table.ordered_columns());
    let mut order: Vec<String> =
        order.iter().map(|column| column.id().to_string()).filter(|id| id != column.id()).collect();
    let Some(at) = order.iter().position(|id| id == neighbour) else { return };
    order.insert(if side == PinSide::Start { at } else { at + 1 }, column.id().to_string());
    table.column_order().set(order);
}

fn move_item(grid: DataGridContext, column: StoredValue<GridColumn>, side: PinSide) -> impl IntoView {
    let start = side == PinSide::Start;
    let icon: IconData = if start { lucide::ARROW_LEFT_ICON } else { lucide::ARROW_RIGHT_ICON };
    let label = move || if start { grid.i18n.get().move_column_start } else { grid.i18n.get().move_column_end };
    let disabled = Signal::derive(move || {
        column.with_value(|column| column.pinned().is_some() || neighbour(grid, column, side).is_none())
    });
    let choose = move |_| {
        column.with_value(|column| {
            if let Some(next) = untrack(|| neighbour(grid, column, side)).filter(|_| !disabled.get_untracked()) {
                move_beside(column, &next, side);
            }
        });
    };
    view! {
        <DropdownMenuItem disabled=disabled on:click=choose>
            <Icon icon=icon class="size-3.5!" />
            <span>{label}</span>
        </DropdownMenuItem>
    }
}

fn columns_item(grid: DataGridContext) -> impl IntoView {
    view! {
        <DropdownMenuSub>
            <DropdownMenuSubTrigger>
                <Icon icon=lucide::SETTINGS2_ICON class="size-3.5!" />
                <span>{move || grid.i18n.get().columns_menu}</span>
            </DropdownMenuSubTrigger>
            <DropdownMenuSubContent>{column_choices(grid)}</DropdownMenuSubContent>
        </DropdownMenuSub>
    }
}

/// Une case par colonne qui peut être masquée.
pub(super) fn column_choices(grid: DataGridContext) -> impl IntoView {
    let choice = |column: GridColumn| {
        let label = column.label();
        // Un identifiant prend une majuscule ; un nom choisi reste tel quel.
        let class = if label == column.id() { "capitalize" } else { "" };
        let shown = {
            let column = column.clone();
            Signal::derive(move || column.is_visible())
        };
        view! {
            <DropdownMenuCheckboxItem class=class checked=shown on_checked_change=move |on| column.set_visible(on)>
                {label}
            </DropdownMenuCheckboxItem>
        }
    };
    move || grid.table.columns().into_iter().filter(GridColumn::can_hide).map(choice).collect_view()
}
