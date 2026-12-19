//! Pages du tableau : d'après `data-grid-pagination.tsx` (MIT, ReUI).

use super::use_data_grid;
use crate::cn;
use crate::components::button::Button;
use crate::components::generated::{ButtonSize, ButtonVariant, Skeleton};
use crate::components::select::{Select, SelectContent, SelectItem, SelectSize, SelectTrigger, SelectValue};
use crate::icons::{Icon, lucide};
use crate::overlay::Align;
use leptos::prelude::*;

/// Bouton de la suite des pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Item {
    Page(usize),
    /// Saute à la page indiquée, par-dessus celles qui sont cachées avant ou après.
    Before(usize),
    After(usize),
}

/// Première page, pages autour de la page courante et dernière page. `limit` est le nombre de pages du milieu.
fn items(page: usize, count: usize, limit: usize) -> Vec<Item> {
    let sides = limit.saturating_sub(3) / 2;
    let shown = sides * 2 + 3;
    if count <= shown + 2 {
        return (0..count).map(Item::Page).collect();
    }
    let mut items = Vec::with_capacity(shown + 2);
    if page <= sides + 2 {
        items.extend((0..shown).map(Item::Page));
        items.extend([Item::After(shown), Item::Page(count - 1)]);
    } else if page >= count - sides - 3 {
        items.extend([Item::Page(0), Item::Before(count - shown - 1)]);
        items.extend((count - shown..count).map(Item::Page));
    } else {
        items.extend([Item::Page(0), Item::Before(page - sides - 1)]);
        items.extend((page - sides..=page + sides).map(Item::Page));
        items.extend([Item::After(page + sides + 1), Item::Page(count - 1)]);
    }
    items
}

/// Choix du nombre de lignes, lignes affichées et boutons de page.
#[component]
pub fn DataGridPagination(
    /// Nombres de lignes proposés.
    #[prop(into, default = vec![5, 10, 25, 50, 100])]
    sizes: Vec<usize>,
    /// Remplace le choix du nombre de lignes pendant le chargement.
    #[prop(into, optional)]
    sizes_skeleton: Option<ViewFn>,
    /// Nombre de boutons entre la première et la dernière page, 3 au minimum.
    #[prop(default = 5)]
    more_limit: usize,
    /// Texte des lignes affichées. `{from}`, `{to}` et `{count}` y sont remplacés.
    #[prop(into, optional)]
    info: MaybeProp<String>,
    /// Remplace les lignes affichées et les boutons pendant le chargement.
    #[prop(into, optional)]
    info_skeleton: Option<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] rows_per_page_label: MaybeProp<String>,
    #[prop(into, optional)] previous_page_label: MaybeProp<String>,
    #[prop(into, optional)] next_page_label: MaybeProp<String>,
    /// Texte du bouton qui saute des pages.
    #[prop(into, optional)]
    ellipsis_text: MaybeProp<String>,
) -> impl IntoView {
    let grid = use_data_grid();
    let table = grid.table;
    let i18n = grid.i18n;
    let rows_label =
        Signal::derive(move || rows_per_page_label.get().unwrap_or_else(|| i18n.get().rows_per_page.to_string()));
    let previous_label = move || previous_page_label.get().unwrap_or_else(|| i18n.get().previous_page.to_string());
    let next_label = move || next_page_label.get().unwrap_or_else(|| i18n.get().next_page.to_string());
    let ellipsis = move || ellipsis_text.get().unwrap_or_else(|| i18n.get().pagination_ellipsis.to_string());

    let page = Memo::new(move |_| table.pagination().get().page);
    let size = Memo::new(move |_| table.pagination().get().size);
    let size_text = Signal::derive(move || size.get().to_string());
    let text = move || {
        let count = grid.record_count.get();
        let from = if count == 0 { 0 } else { page.get() * size.get() + 1 };
        let to = ((page.get() + 1) * size.get()).min(count);
        match info.get() {
            Some(text) => [("{from}", from), ("{to}", to), ("{count}", count)]
                .iter()
                .fold(text, |text, (name, value)| text.replace(name, &value.to_string())),
            None => (i18n.get().pagination_info)(from, to, count),
        }
    };
    let pages = Memo::new(move |_| items(page.get(), table.page_count(), more_limit));
    let several = Memo::new(move |_| table.page_count() > 1);
    let no_previous = Signal::derive(move || !table.has_previous_page());
    let no_next = Signal::derive(move || !table.has_next_page());

    let sizes = StoredValue::new(sizes);
    let chooser = move || {
        let sizes = move || {
            let option = |size: usize| {
                let size = size.to_string();
                view! { <SelectItem value=size.clone()>{size.clone()}</SelectItem> }
            };
            sizes.get_value().into_iter().map(option).collect_view()
        };
        view! {
            <div class="text-muted-foreground text-sm">{move || rows_label.get()}</div>
            <Select
                value=size_text
                on_value_change=move |size: String| {
                    if let Ok(size) = size.parse() {
                        table.set_page_size(size);
                    }
                }
            >
                <SelectTrigger class="w-fit min-w-16" size=SelectSize::Sm attr:aria-label=move || rows_label.get()>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align=Align::Start align_item_with_trigger=false class="min-w-(--anchor-width)">
                    {sizes}
                </SelectContent>
            </Select>
        }
        .into_any()
    };
    let button = move |item: Item| match item {
        Item::Page(index) => {
            let is_current = Memo::new(move |_| page.get() == index);
            let class = Signal::derive(move || {
                cn!(
                    "style-vega:min-w-8 style-nova:min-w-7 style-maia:min-w-8 style-lyra:min-w-7 style-mira:min-w-6 style-luma:min-w-8 style-sera:min-w-9 style-rhea:min-w-7 px-1.5 text-sm text-muted-foreground",
                    if is_current.get() { "bg-accent text-accent-foreground" } else { "" }
                )
            });
            let open = move |_| {
                if !is_current.get_untracked() {
                    table.set_page(index);
                }
            };
            view! {
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Ghost
                    class=class
                    on:click=open
                    attr:aria-label=move || (i18n.get().go_to_page)(index + 1)
                    attr:aria-current=move || is_current.get().then_some("page")
                >
                    {index + 1}
                </Button>
            }
            .into_any()
        }
        Item::Before(target) | Item::After(target) => view! {
            <Button
                size=ButtonSize::IconSm
                variant=ButtonVariant::Ghost
                class="p-0 text-sm"
                on:click=move |_| table.set_page(target)
                attr:aria-label=move || (i18n.get().go_to_page)(target + 1)
            >
                {ellipsis}
            </Button>
        }
        .into_any(),
    };
    let arrows = move || {
        view! {
            <div class="order-1 flex flex-wrap items-center justify-center gap-1 sm:flex-nowrap">
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    class="p-0 text-sm rtl:transform rtl:rotate-180"
                    disabled=no_previous
                    on:click=move |_| table.set_page(page.get_untracked().saturating_sub(1))
                >
                    <span class="sr-only">{previous_label}</span>
                    <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                </Button>
                <For each=move || pages.get() key=|item| *item children=button />
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    class="p-0 text-sm rtl:transform rtl:rotate-180"
                    disabled=no_next
                    on:click=move |_| table.set_page(page.get_untracked() + 1)
                >
                    <span class="sr-only">{next_label}</span>
                    <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                </Button>
            </div>
        }
    };
    let chooser_skeleton = StoredValue::new(sizes_skeleton);
    let info_skeleton = StoredValue::new(info_skeleton);
    view! {
        <div
            data-slot="data-grid-pagination"
            class=move || {
                cn!(
                    "flex grow flex-col flex-wrap items-center justify-between gap-2.5 py-2.5 sm:flex-row sm:py-0",
                    class.get().unwrap_or_default()
                )
            }
        >
            <div class="order-2 flex flex-wrap items-center gap-x-2.5 pb-2.5 sm:order-1 sm:pb-0">
                {move || match (grid.is_loading.get(), chooser_skeleton.get_value()) {
                    (false, _) => chooser(),
                    (true, Some(skeleton)) => skeleton.run(),
                    (true, None) => view! { <Skeleton class="h-8 w-44" /> }.into_any(),
                }}
            </div>
            <div class="order-1 flex flex-col items-center justify-center gap-2.5 pt-2.5 sm:order-2 sm:flex-row sm:justify-end sm:pt-0">
                {move || match (grid.is_loading.get(), info_skeleton.get_value()) {
                    (false, _) => {
                        view! {
                            <div class="text-muted-foreground order-2 text-sm text-nowrap sm:order-1">{text}</div>
                            {move || several.get().then(arrows)}
                        }
                            .into_any()
                    }
                    (true, Some(skeleton)) => skeleton.run(),
                    (true, None) => view! { <Skeleton class="h-8 w-60" /> }.into_any(),
                }}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{Item, items};

    fn text(page: usize, count: usize, limit: usize) -> String {
        let one = |item: &Item| match item {
            Item::Page(page) => (page + 1).to_string(),
            Item::Before(target) => format!("<{}", target + 1),
            Item::After(target) => format!(">{}", target + 1),
        };
        items(page, count, limit).iter().map(one).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn every_page_shows_when_they_fit() {
        assert_eq!(text(0, 7, 5), "1 2 3 4 5 6 7");
        assert_eq!(text(0, 0, 5), "");
    }

    #[test]
    fn hidden_pages_are_jumped_over() {
        assert_eq!(text(0, 20, 5), "1 2 3 4 5 >6 20");
        assert_eq!(text(3, 20, 5), "1 2 3 4 5 >6 20");
        assert_eq!(text(4, 20, 5), "1 <3 4 5 6 >7 20");
        assert_eq!(text(16, 20, 5), "1 <15 16 17 18 19 20");
        assert_eq!(text(19, 20, 5), "1 <15 16 17 18 19 20");
    }
}
