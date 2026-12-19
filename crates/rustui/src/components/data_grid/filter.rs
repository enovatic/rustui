//! Filtre d'une colonne par valeurs : d'après `data-grid-column-filter.tsx` (MIT, ReUI).

use super::use_data_grid;
use crate::cn;
use crate::components::badge::Badge;
use crate::components::button::button_as;
use crate::components::field::Input;
use crate::components::generated::{BadgeVariant, ButtonSize, ButtonVariant};
use crate::components::misc::{Orientation, Separator};
use crate::components::popover::{Popover, PopoverContent, PopoverTrigger};
use crate::icons::{Icon, IconData, lucide};
use crate::table::{CellValue, GridColumn};
use leptos::prelude::*;
use leptos::web_sys::KeyboardEvent;

/// Valeur proposée par [`DataGridColumnFilter`].
#[derive(Clone, Debug, PartialEq)]
pub struct DataGridFilterOption {
    pub label: String,
    pub value: String,
    pub icon: Option<IconData>,
}

impl DataGridFilterOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { label: label.into(), value: value.into(), icon: None }
    }

    pub fn with_icon(mut self, icon: IconData) -> Self {
        self.icon = Some(icon);
        self
    }
}

const CHOICE: &str = "style-vega:rounded-sm style-nova:rounded-md style-maia:rounded-xl style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-2xl style-sera:rounded-none style-rhea:rounded-xl relative flex cursor-pointer items-center gap-2 px-2 py-1.5 text-sm outline-hidden select-none hover:bg-accent hover:text-accent-foreground focus:bg-accent focus:text-accent-foreground";

/// Agit comme un bouton au clavier.
fn on_press(ev: &KeyboardEvent, action: impl FnOnce()) {
    if matches!(ev.key().as_str(), "Enter" | " ") {
        ev.prevent_default();
        action();
    }
}

/// Bouton qui filtre une colonne parmi des valeurs connues, avec le nombre de lignes de chacune.
/// La colonne reçoit une liste de textes : elle la compare à ses lignes avec `filter_with`.
#[component]
pub fn DataGridColumnFilter(
    column: GridColumn,
    #[prop(into, optional)] title: MaybeProp<String>,
    #[prop(into)] options: Signal<Vec<DataGridFilterOption>>,
) -> impl IntoView {
    let grid = use_data_grid();
    let column = StoredValue::new(column);
    let selected = Memo::new(move |_| match column.with_value(GridColumn::filter_value) {
        Some(CellValue::List(items)) => items.iter().map(ToString::to_string).collect::<Vec<_>>(),
        _ => Vec::new(),
    });
    let select = move |values: Vec<String>| {
        let value = match values.is_empty() {
            true => CellValue::Empty,
            false => CellValue::List(values.into_iter().map(CellValue::from).collect()),
        };
        column.with_value(|column| column.set_filter(value));
    };
    let search = RwSignal::new(String::new());
    let found = Memo::new(move |_| {
        let text = search.get().to_lowercase();
        let mut options = options.get();
        options.retain(|option| option.label.to_lowercase().contains(&text));
        options
    });
    let counts = Memo::new(move |_| {
        let counts = column.with_value(GridColumn::value_counts);
        counts.into_iter().map(|(value, count)| (value.to_string(), count)).collect::<Vec<_>>()
    });

    let summary = move || {
        let chosen = selected.get();
        let badge =
            |text: String| view! { <Badge variant=BadgeVariant::Secondary class="px-1 font-normal">{text}</Badge> };
        (!chosen.is_empty()).then(|| {
            let names = if chosen.len() > 2 {
                badge((grid.i18n.get().filter_selected_count)(chosen.len())).into_any()
            } else {
                let options = options.get().into_iter().filter(|option| chosen.contains(&option.value));
                options.map(|option| badge(option.label)).collect_view().into_any()
            };
            view! {
                <Separator orientation=Orientation::Vertical class="mx-2 h-4" />
                <Badge variant=BadgeVariant::Secondary class="px-1 font-normal lg:hidden">
                    {chosen.len()}
                </Badge>
                <div class="hidden gap-x-1 lg:flex">{names}</div>
            }
        })
    };
    let choice = move |option: DataGridFilterOption| {
        let value = StoredValue::new(option.value);
        let on = Memo::new(move |_| value.with_value(|value| selected.with(|selected| selected.contains(value))));
        let count = move || {
            value.with_value(|value| counts.with(|all| all.iter().find(|(of, _)| of == value).map(|(_, count)| *count)))
        };
        let toggle = move || {
            let mut values = selected.get_untracked();
            match values.iter().position(|chosen| *chosen == value.get_value()) {
                Some(at) => drop(values.remove(at)),
                None => values.push(value.get_value()),
            }
            select(values);
        };
        let mark = move || {
            cn!(
                "border-primary style-vega:rounded-sm style-nova:rounded-sm style-maia:rounded-md style-lyra:rounded-none style-mira:rounded-sm style-luma:rounded-md style-sera:rounded-none style-rhea:rounded-md flex h-4 w-4 items-center justify-center border",
                if on.get() { "bg-primary text-primary-foreground" } else { "opacity-50 [&_svg]:invisible" }
            )
        };
        let icon = option.icon.map(|icon| view! { <Icon icon=icon class="text-muted-foreground h-4 w-4" /> });
        view! {
            <div
                role="button"
                tabindex="0"
                aria-pressed=move || if on.get() { "true" } else { "false" }
                on:click=move |_| toggle()
                on:keydown=move |ev| on_press(&ev, toggle)
                class=CHOICE
            >
                <div class=mark>
                    <Icon icon=lucide::CHECK_ICON class="h-4 w-4" />
                </div>
                {icon}
                <span>{option.label}</span>
                {move || {
                    count()
                        .map(|count| {
                            view! {
                                <span class="ms-auto flex h-4 w-4 items-center justify-center font-mono text-xs">
                                    {count}
                                </span>
                            }
                        })
                }}
            </div>
        }
    };
    let clear = move || select(Vec::new());
    let list = move || {
        if found.with(Vec::is_empty) {
            let text = move || grid.i18n.get().filter_no_results;
            view! { <div class="text-muted-foreground py-6 text-center text-sm">{text}</div> }.into_any()
        } else {
            view! {
                <div class="p-1">
                    <For each=move || found.get() key=|option| option.value.clone() children=choice />
                </div>
            }
            .into_any()
        }
    };
    let any = Memo::new(move |_| !selected.with(Vec::is_empty));
    let none_found = Memo::new(move |_| found.with(Vec::is_empty));
    let footer = move || {
        view! {
            <div class="bg-border -mx-1 my-1 h-px"></div>
            <div class="p-1">
                <div
                    role="button"
                    tabindex="0"
                    on:click=move |_| clear()
                    on:keydown=move |ev| on_press(&ev, clear)
                    class="hover:bg-accent hover:text-accent-foreground focus:bg-accent focus:text-accent-foreground style-vega:rounded-sm style-nova:rounded-md style-maia:rounded-xl style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-2xl style-sera:rounded-none style-rhea:rounded-xl relative flex cursor-pointer items-center justify-center px-2 py-1.5 text-sm outline-hidden select-none"
                >
                    {move || grid.i18n.get().filter_clear}
                </div>
            </div>
        }
    };
    let placeholder = Signal::derive(move || title.get().unwrap_or_default());
    view! {
        <Popover>
            <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                <Icon icon=lucide::CIRCLE_PLUS_ICON class="size-4" />
                {move || title.get()}
                {summary}
            </PopoverTrigger>
            <PopoverContent class="w-[200px] p-0" align=crate::overlay::Align::Start>
                <div class="p-2">
                    <Input
                        class="h-8"
                        attr:placeholder=move || placeholder.get()
                        prop:value=move || search.get()
                        on:input=move |ev| search.set(event_target_value(&ev))
                    />
                </div>
                <div class="max-h-[300px] overflow-y-auto">
                    {move || {
                        none_found.track();
                        list()
                    }} {move || any.get().then(footer)}
                </div>
            </PopoverContent>
        </Popover>
    }
}
