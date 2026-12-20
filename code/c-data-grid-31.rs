use leptos::ev::MouseEvent;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::tachys::html::node_ref::node_ref;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, HtmlInputElement, KeyboardEvent, KeyboardEventInit, MouseEventInit};
use rustui::icons::lucide;
use rustui::*;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

#[derive(Clone, PartialEq)]
struct Product {
    id: String,
    sku: String,
    name: String,
    team: Vec<String>,
    /// ISO day, empty without a date.
    restock: String,
    stock: i64,
    price: f64,
    status: String,
}

#[derive(Clone, Copy, PartialEq)]
struct Member {
    id: &'static str,
    name: &'static str,
    email: &'static str,
    avatar: &'static str,
    initials: &'static str,
}

const MEMBERS: [Member; 10] = [
    Member {
        id: "1",
        name: "Alex Johnson",
        email: "alex@example.com",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        initials: "AJ",
    },
    Member {
        id: "2",
        name: "Sarah Chen",
        email: "sarah@example.com",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        initials: "SC",
    },
    Member {
        id: "3",
        name: "Michael Rodriguez",
        email: "michael@example.com",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        initials: "MR",
    },
    Member {
        id: "4",
        name: "Emma Wilson",
        email: "emma@example.com",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        initials: "EW",
    },
    Member {
        id: "5",
        name: "David Kim",
        email: "david@example.com",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        initials: "DK",
    },
    Member {
        id: "6",
        name: "Aron Thompson",
        email: "lisa@example.com",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        initials: "LT",
    },
    Member {
        id: "7",
        name: "James Brown",
        email: "james@example.com",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        initials: "JB",
    },
    Member {
        id: "8",
        name: "Maria Garcia",
        email: "maria@example.com",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        initials: "MG",
    },
    Member {
        id: "9",
        name: "Nick Johnson",
        email: "nick@example.com",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        initials: "NJ",
    },
    Member {
        id: "10",
        name: "Liam Thompson",
        email: "liam@example.com",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        initials: "LT",
    },
];

const STATUSES: [(&str, &str); 2] = [("active", "Active"), ("archived", "Archived")];

fn products() -> Vec<Product> {
    let product = |id: &str, sku: &str, name: &str, team: &[&str], restock: &str, stock, price, status: &str| Product {
        id: id.into(),
        sku: sku.into(),
        name: name.into(),
        team: team.iter().map(ToString::to_string).collect(),
        restock: restock.into(),
        stock,
        price,
        status: status.into(),
    };
    vec![
        product("1", "AU-1042", "Studio Headphones", &["1", "2"], "2026-09-04", 42, 189.0, "active"),
        product("2", "AU-1077", "Desktop Speakers", &["3"], "2026-09-12", 18, 129.5, "active"),
        product("3", "DS-2011", "27in 4K Monitor", &["2", "4", "5"], "2026-10-01", 7, 449.99, "active"),
        product("4", "DS-2048", "Portable Display", &[], "", 25, 219.0, "archived"),
        product("5", "PE-3003", "Mechanical Keyboard", &["6"], "2026-09-18", 64, 139.0, "active"),
        product("6", "PE-3017", "Wireless Mouse", &["7", "8"], "2026-09-25", 120, 59.0, "active"),
        product("7", "PE-3050", "USB Microphone", &[], "", 33, 99.0, "archived"),
    ]
}

fn member(id: &str) -> Option<Member> {
    MEMBERS.into_iter().find(|member| member.id == id)
}

fn names<'a>(team: impl IntoIterator<Item = &'a str>) -> String {
    let names: Vec<_> = team.into_iter().filter_map(member).map(|member| member.name).collect();
    names.join(", ")
}

/// Reads a day however it was pasted.
fn parse_day(raw: &str) -> Option<Date> {
    let patterns = ["yyyy-MM-dd", "MMM d, yyyy", "MMMM d, yyyy", "M/d/yyyy", "d MMM yyyy"];
    patterns.into_iter().find_map(|pattern| Date::parse(raw, pattern))
}

/// The number at the start of a text, once currency signs and spaces are gone.
fn leading_number(raw: &str, decimals: bool) -> Option<f64> {
    let kept: String = raw.chars().filter(|c| c.is_ascii_digit() || *c == '-' || decimals && *c == '.').collect();
    let mut dots = 0;
    let end = kept.char_indices().find(|(at, c)| {
        dots += usize::from(*c == '.');
        *c == '-' && *at > 0 || dots > 1
    });
    kept[..end.map_or(kept.len(), |(at, _)| at)].parse().ok()
}

fn cells(count: usize) -> &'static str {
    if count == 1 { "cell" } else { "cells" }
}

impl Product {
    fn write(&mut self, column: &str, value: &CellValue) {
        let text = || value.to_string();
        match column {
            "name" => self.name = text(),
            "team" => self.team = value.items().iter().map(CellValue::to_string).collect(),
            "restock" => self.restock = text(),
            "stock" => self.stock = value.as_number().unwrap_or_default() as i64,
            "price" => self.price = value.as_number().unwrap_or_default(),
            "status" => self.status = text(),
            _ => {}
        }
    }
}

/// The single write path: editors, paste, fill, cut, Delete and the status list all land here.
#[derive(Clone, Copy)]
struct Store {
    products: RwSignal<Vec<Product>>,
    rows: RwSignal<HashMap<String, DataGridRowStatus>>,
    touched: RwSignal<HashSet<(String, String)>>,
    next_id: StoredValue<usize>,
}

impl Store {
    fn write(self, changes: Vec<(GridCell, CellValue)>) {
        if changes.is_empty() {
            return;
        }
        self.products.update(|products| {
            for (cell, value) in &changes {
                if let Some(product) = products.iter_mut().find(|product| product.id == cell.row) {
                    product.write(&cell.column, value);
                }
            }
        });
        self.rows.update(|rows| {
            for (cell, _) in &changes {
                rows.entry(cell.row.clone()).or_insert(DataGridRowStatus::Dirty);
            }
        });
        self.touched.update(|touched| touched.extend(changes.into_iter().map(|(cell, _)| (cell.row, cell.column))));
    }

    fn write_one(self, row: &str, column: &str, value: impl Into<CellValue>) {
        self.write(vec![(GridCell::new(row, column), value.into())]);
    }

    fn new_id(self) -> String {
        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        format!("p{id}")
    }

    fn insert(self, at: usize, product: Product) {
        self.rows.update(|rows| {
            rows.insert(product.id.clone(), DataGridRowStatus::New);
        });
        self.products.update(|products| products.insert(at, product));
    }
}

/// One live toast per subject: the newest replaces the previous before it stacks.
#[derive(Clone, Copy)]
struct Channel(ToastManager, StoredValue<Option<ToastKey>>);

impl Channel {
    fn say(self, kind: ToastKind, text: String) {
        if let Some(last) = self.1.get_value() {
            self.0.close(last);
        }
        self.1.set_value(Some(self.0.add(ToastMessage::new().kind(kind).description(text))));
    }
}

fn status_badge(status: &str) -> impl IntoView + use<> {
    if status == "active" {
        view! { <Badge variant=BadgeVariant::SuccessLight>"Active"</Badge> }
    } else {
        view! { <Badge variant=BadgeVariant::PrimaryLight>"Archived"</Badge> }
    }
}

/// Avatar chips that fit the cell and make it grow. Typing filters the members.
fn team_cell(row: Signal<DataRow<Product>>, store: Store) -> impl IntoView {
    let anchor = use_combobox_anchor();
    let id = StoredValue::new(row.with_untracked(|row| row.original().id.clone()));
    let team = Memo::new(move |_| row.with(|row| row.original().team.clone()));
    let change = move |team: Vec<String>| id.with_value(|id| store.write_one(id, "team", team));
    let chip = move |id: String| {
        let Member { name, avatar, initials, .. } = member(&id)?;
        // The press must not bubble: the chip strip opens the list.
        let remove = move |ev: MouseEvent| {
            ev.stop_propagation();
            change(team.get_untracked().into_iter().filter(|other| *other != id).collect());
        };
        Some(view! {
            <ComboboxChip show_remove=false class="rounded-none! border-0! bg-transparent! p-0!">
                <Badge variant=BadgeVariant::Outline>
                    <Avatar class="size-3.5">
                        <AvatarImage src=avatar alt=name />
                        <AvatarFallback class="text-[8px]">{initials}</AvatarFallback>
                    </Avatar>
                    {name.split(' ').next()}
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        class="size-3 hover:bg-transparent"
                        attr:aria-label=format!("Remove {name}")
                        on:click=remove
                    >
                        <Icon icon=lucide::XICON />
                    </Button>
                </Badge>
            </ComboboxChip>
        })
    };
    let none = Memo::new(move |_| team.with(Vec::is_empty));
    let input_class = Signal::derive(move || {
        // With chips, the field takes no room until it has the focus.
        let class = if none.get() {
            "h-6 min-w-16 border-0! bg-transparent! p-0! shadow-none! outline-hidden!"
        } else {
            "h-6 w-0 min-w-0 flex-none border-0! bg-transparent! p-0! shadow-none! outline-hidden! focus:min-w-16 focus:flex-1"
        };
        class.to_string()
    });
    let option = |member: Member| {
        view! {
            <ComboboxItem value=member.id>
                <Avatar class="size-5">
                    <AvatarImage src=member.avatar alt=member.name />
                    <AvatarFallback class="text-[9px]">{member.initials}</AvatarFallback>
                </Avatar>
                {member.name}
            </ComboboxItem>
        }
    };
    view! {
        <Combobox multiple=true items=MEMBERS.map(|member| (member.id, member.name)) values=team on_values_change=change>
            // The whole strip opens the list, so the grid cannot tell it is a control: the first click selects the
            // cell, the second opens the list.
            <ComboboxChips
                anchor=anchor
                attr:data-cell-control=""
                class="min-h-6! w-full rounded-none! border-0! bg-transparent! p-0! shadow-none! ring-0! outline-hidden!"
            >
                <ComboboxValue each=chip />
                <ComboboxChipsInput
                    attr:placeholder=move || if none.get() { "No assignment" } else { "" }
                    class=input_class
                />
            </ComboboxChips>
            <ComboboxContent anchor=anchor align=Align::Start side_offset=8.0 class="w-56">
                <ComboboxInput attr:placeholder="Search members" show_trigger=false class="m-1" />
                <ComboboxEmpty>"No members found."</ComboboxEmpty>
                <ComboboxList>{MEMBERS.map(option).collect_view()}</ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}

/// The formatted day, which opens a calendar.
fn date_cell(row: Signal<DataRow<Product>>, store: Store) -> impl IntoView {
    let id = StoredValue::new(row.with_untracked(|row| row.original().id.clone()));
    let date = Memo::new(move |_| row.with(|row| row.original().restock.parse::<Date>().ok()));
    let open = RwSignal::new(false);
    let offsets = RwSignal::new((9.0, -12.0));
    // The calendar sits exactly on the corner of the cell, whose padding holds the trigger.
    let measure = move |ev: MouseEvent| {
        let trigger = ev.current_target().and_then(|target| target.dyn_into::<Element>().ok());
        let cell = trigger.as_ref().and_then(|trigger| trigger.closest("td").ok().flatten());
        if let Some((trigger, cell)) = trigger.zip(cell).filter(|_| !open.get_untracked()) {
            let (trigger, cell) = (trigger.get_bounding_client_rect(), cell.get_bounding_client_rect());
            offsets.set(((cell.bottom() - trigger.bottom()).round(), (cell.left() - trigger.left()).round()));
        }
    };
    let choose = move |day: Option<Date>| {
        let day = day.map(|day| day.format("yyyy-MM-dd")).unwrap_or_default();
        id.with_value(|id| store.write_one(id, "restock", day));
        open.set(false);
    };
    view! {
        <Popover open=open on_open_change=move |next| open.set(next)>
            <PopoverTrigger class="flex min-h-6 w-full cursor-pointer items-center text-start" on:click:capture=measure>
                {move || match date.get() {
                    Some(date) => date.format("MMM d, yyyy").into_any(),
                    None => view! { <span class="text-muted-foreground text-xs">"Pick date"</span> }.into_any(),
                }}
            </PopoverTrigger>
            <PopoverContent
                align=Align::Start
                side=Side::Bottom
                side_offset=Signal::derive(move || offsets.get().0)
                align_offset=Signal::derive(move || offsets.get().1)
                class="w-auto p-0"
            >
                <Calendar
                    selected=CalendarSelection::single(date, choose)
                    default_month=date.get_untracked()
                />
            </PopoverContent>
        </Popover>
    }
}

/// A list that reads as a plain value: its arrow only shows in the active cell.
fn status_cell(row: Signal<DataRow<Product>>, store: Store) -> impl IntoView {
    let id = StoredValue::new(row.with_untracked(|row| row.original().id.clone()));
    let status = Memo::new(move |_| row.with(|row| row.original().status.clone()));
    let change = move |status: String| id.with_value(|id| store.write_one(id, "status", status));
    view! {
        <Select value=status on_value_change=change>
            <SelectTrigger
                size=SelectSize::Sm
                class="h-6 w-full border-0 bg-transparent px-1 shadow-none [&_svg]:opacity-0 [&_svg]:transition-opacity in-data-[cell-focused]:[&_svg]:opacity-100"
                attr:aria-label="Status"
            >
                <SelectValue view=move |_: Values| status_badge(&status.get()) />
            </SelectTrigger>
            <SelectContent align_item_with_trigger=false align=Align::Start side_offset=8.0>
                {STATUSES
                    .map(|(value, _)| view! { <SelectItem value=value>{status_badge(value)}</SelectItem> })
                    .collect_view()}
            </SelectContent>
        </Select>
    }
}

fn columns(store: Store) -> Vec<DataColumn<Product>> {
    let title =
        |title: &'static str| move |column: GridColumn| view! { <DataGridColumnHeader title=title column=column /> };
    let find_member = |needle: &str| {
        let needle = needle.trim().to_lowercase();
        let is_it = |member: &Member| member.name.to_lowercase() == needle || member.email.to_lowercase() == needle;
        MEMBERS.into_iter().find(is_it).map(|member| member.id)
    };
    vec![
        // Without `cell_edit`, the column can be copied but refuses a paste.
        DataColumn::new("sku", |product: &Product| product.sku.clone())
            .header("SKU")
            .sortable(false)
            .size(90.0)
            .cell_class("text-muted-foreground font-mono text-xs"),
        DataColumn::new("name", |product: &Product| product.name.clone())
            .header_view(title("Product"))
            .header_title("Product")
            .cell_class("font-medium")
            .cell_edit(CellEdit::text_area())
            .size(180.0),
        DataColumn::new("team", |product: &Product| product.team.clone())
            .header_view(title("Team"))
            .header_title("Team")
            .sortable(false)
            .cell_live(move |row| team_cell(row, store))
            // The clipboard carries names.
            .cell_edit(
                CellEdit::new()
                    .parse(move |raw, _| Some(raw.split(',').filter_map(find_member).collect::<Vec<_>>()))
                    .format(|team, _| names(team.items().iter().filter_map(CellValue::as_text)))
                    .clear_value(Vec::<String>::new()),
            )
            .size(230.0)
            .min_size(200.0)
            .auto_size(),
        DataColumn::new("restock", |product: &Product| product.restock.clone())
            .header_view(title("Restock"))
            .header_title("Restock")
            .cell_live(move |row| date_cell(row, store))
            // The clipboard carries a readable day.
            .cell_edit(
                CellEdit::new()
                    .parse(|raw, _| match raw.trim() {
                        "" => Some(String::new()),
                        raw => parse_day(raw).map(|day| day.format("yyyy-MM-dd")),
                    })
                    .format(|day, _| {
                        let day = day.as_text().and_then(|day| day.parse::<Date>().ok());
                        day.map(|day| day.format("MMM d, yyyy")).unwrap_or_default()
                    })
                    .clear_value(""),
            )
            .size(140.0),
        DataColumn::new("stock", |product: &Product| product.stock as f64)
            .header_view(title("Stock"))
            .header_title("Stock")
            .header_class("justify-end")
            .cell_class("text-end tabular-nums")
            .cell_edit(
                CellEdit::text()
                    .parse(|raw, _| leading_number(raw, false).map(|stock| stock.max(0.0)))
                    .clear_value(0.0),
            )
            .size(70.0),
        DataColumn::new("price", |product: &Product| product.price)
            .header_view(title("Price"))
            .header_title("Price")
            .header_class("justify-end")
            .cell_class("text-end tabular-nums")
            .cell(|row| format!("{:.2}", row.original().price))
            .cell_edit(
                CellEdit::text()
                    .parse(|raw, _| leading_number(raw, true))
                    .format(|price, _| price.as_number().map(|price| format!("{price:.2}")).unwrap_or_default())
                    .clear_value(0.0),
            )
            .size(80.0),
        DataColumn::new("status", |product: &Product| product.status.clone())
            .header_view(title("Status"))
            .header_title("Status")
            .cell_live(move |row| status_cell(row, store))
            .cell_edit(
                CellEdit::new()
                    .parse(|raw, _| {
                        let raw = raw.trim().to_lowercase();
                        STATUSES.iter().find(|(value, label)| *value == raw || label.to_lowercase() == raw).map(|s| s.0)
                    })
                    .format(|status, _| {
                        let known = STATUSES.iter().find(|(value, _)| status.as_text() == Some(*value));
                        known.map_or_else(|| status.to_string(), |(_, label)| label.to_string())
                    }),
            )
            .size(130.0),
    ]
}

/// Focuses and opens the control of the active cell, as a click would. Typing a letter must not do it.
fn open_control(request: DataGridCellEditRequest, card: NodeRef<Div>) {
    // Ordered: the field of the team comes after its remove buttons in the page, and must win.
    const CONTROLS: [&str; 4] =
        ["[data-slot=\"select-trigger\"]", "[data-slot=\"popover-trigger\"]", "input", "button"];
    if request.initial_text.is_some() {
        return;
    }
    let Some(card) = card.get_untracked() else { return };
    let find = |control| card.query_selector(&format!("td[data-cell-focused] {control}")).ok().flatten();
    let control = CONTROLS.into_iter().find_map(find).and_then(|control| control.dyn_into::<HtmlElement>().ok());
    let Some(control) = control else { return };
    let _ = control.focus();
    control.click();
    // The team list opens from its field with the down arrow, not with a click made by code.
    if control.is_instance_of::<HtmlInputElement>() {
        let init = KeyboardEventInit::new();
        init.set_bubbles(true);
        init.set_cancelable(true);
        init.set_key("ArrowDown");
        if let Ok(down) = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init) {
            let _ = control.dispatch_event(&down);
        }
    }
}

/// Messages at the top of the screen: new ones slide in from above, older ones peek below.
fn toaster(toasts: ToastManager) -> impl IntoView {
    let one = move |key: ToastKey| {
        let icon = move || {
            let icon = match toasts.kind(key)? {
                ToastKind::Info => lucide::INFO_ICON,
                ToastKind::Error => lucide::CIRCLE_ALERT_ICON,
                _ => return None,
            };
            Some(view! {
                <span class="shrink-0 [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4">
                    <Icon icon=icon />
                </span>
            })
        };
        view! {
            <ToastRoot
                toast=key
                class="top-0 bottom-auto origin-top [--offset-y:calc(var(--toast-offset-y)+calc(var(--toast-index)*var(--gap))+var(--toast-swipe-movement-y))] [transform:translateX(var(--toast-swipe-movement-x))_translateY(calc(var(--toast-swipe-movement-y)+(var(--toast-index)*var(--peek))+(var(--shrink)*var(--height))))_scale(var(--scale))] data-starting-style:[transform:translateY(-150%)] [&[data-ending-style]:not([data-limited]):not([data-swipe-direction])]:[transform:translateY(-150%)]"
            >
                <ToastContent>
                    {icon}
                    <div class="flex min-w-0 flex-1 flex-col gap-1">
                        <ToastTitle />
                        <ToastDescription />
                    </div>
                    <ToastClose />
                </ToastContent>
            </ToastRoot>
        }
    };
    view! {
        <ToastProvider manager=toasts>
            <ToastPortal>
                <ToastViewport class="top-4 bottom-auto sm:left-4 sm:mx-auto sm:w-auto">
                    <For each=move || toasts.keys() key=|key| *key children=one />
                </ToastViewport>
            </ToastPortal>
        </ToastProvider>
    }
}

/// Says how many cells are selected, in one message that follows the gesture.
fn announce_selection(selection: RwSignal<DataGridCellSnapshot>, toasts: ToastManager) {
    let shown = StoredValue::new(None::<(ToastKey, f64)>);
    Effect::new(move |_| {
        let DataGridCellSnapshot { active, visible_count, .. } = selection.get();
        let Some(active) = active.filter(|_| visible_count >= 2) else { return };
        let (rows, columns) = (active.bottom - active.top + 1, active.right - active.left + 1);
        let text = format!("Selected {rows} x {columns} ({visible_count} cells)");
        let message = ToastMessage::new().description(text);
        let now = js_sys::Date::now();
        // Still open: it is updated. Otherwise it must have timed out.
        let key = match shown.get_value().filter(|(_, at)| now - at < 1400.0) {
            Some((key, _)) => {
                toasts.update(key, message);
                key
            }
            None => toasts.add(message.timeout(Duration::from_millis(1500))),
        };
        shown.set_value(Some((key, now)));
    });
}

#[component]
pub fn CDataGrid31() -> impl IntoView {
    // Lookups stay in this grid: an active cell keeps its mark when the focus leaves the page.
    let card = NodeRef::<Div>::new();
    let api = DataGridCellSelectionApi::new();
    let toasts = ToastManager::new();
    let copies = Channel(toasts, StoredValue::new(None));
    let refusals = Channel(toasts, StoredValue::new(None));
    let clipboard = use_clipboard(Duration::from_secs(2));
    let store = Store {
        products: RwSignal::new(products()),
        rows: RwSignal::new(HashMap::new()),
        touched: RwSignal::new(HashSet::new()),
        next_id: StoredValue::new(products().len() + 1),
    };
    let selection = RwSignal::new(DataGridCellSnapshot::default());
    announce_selection(selection, toasts);
    // Every edit replaces the rows: without `keep_page`, it would go back to the first page.
    let table =
        DataTable::builder(columns(store), store.products).row_id(|product| product.id.clone()).keep_page().build();
    let count = Memo::new(move |_| store.products.with(Vec::len));

    let write = move |change: DataGridCellsChange| {
        let DataGridCellsChange { changes, rejected, .. } = change;
        store.write(
            changes.into_iter().map(|change| (GridCell::new(change.row.id(), change.column), change.value)).collect(),
        );
        if !rejected.is_empty() {
            let values = if rejected.len() == 1 { "value" } else { "values" };
            refusals.say(ToastKind::Error, format!("{} {values} could not be applied", rejected.len()));
        }
    };
    let find =
        move |id: &str| store.products.with(|products| products.iter().find(|product| product.id == id).cloned());

    // A new row lands at the end. The grid goes to its page and waits for it, so that typing works at once.
    let add_row = move |_| {
        let id = store.new_id();
        let at = count.get_untracked();
        let product = Product {
            id: id.clone(),
            sku: format!("PR-{:0>4}", &id[1..]),
            name: String::new(),
            team: Vec::new(),
            restock: String::new(),
            stock: 0,
            price: 0.0,
            status: "active".into(),
        };
        store.insert(at, product);
        table.set_page(at / table.pagination().get_untracked().size);
        api.focus_cell(GridCell::new(id, "name"));
    };
    let duplicate_row = move |row: &str| {
        let at = store.products.with_untracked(|products| products.iter().position(|product| product.id == row));
        let Some((at, source)) = at.zip(untrack(|| find(row))) else { return };
        let id = store.new_id();
        store.insert(at + 1, Product { id: id.clone(), name: format!("{} copy", source.name), ..source });
        api.focus_cell(GridCell::new(id, "name"));
    };
    let copy_row = move |row: &str| {
        let Some(product) = untrack(|| find(row)) else { return };
        let Product { name, team, restock, stock, price, status, .. } = product;
        let team = names(team.iter().map(String::as_str));
        clipboard.copy(format!("{name}\t{team}\t{restock}\t{stock}\t{price:.2}\t{status}"));
        copies.say(ToastKind::Info, "Row copied to clipboard".into());
    };
    let delete_row = move |row: &str| {
        store.products.update(|products| products.retain(|product| product.id != row));
        // The row may have been the only one of the last page.
        let last = table.page_count().saturating_sub(1);
        table.set_page(table.pagination().get_untracked().page.min(last));
    };
    let copy_selection = move |_| {
        let Some(copy) = api.selected_cells() else { return };
        let count = copy.cells.iter().map(Vec::len).sum();
        clipboard.copy(copy.text);
        copies.say(ToastKind::Info, format!("Copied {count} {} to clipboard", cells(count)));
    };
    let clear_selection = move |_| {
        if let Some(change) = api.cleared_cells() {
            write(change);
        }
    };

    // One menu for the whole grid: the press tells which cell it is about.
    let pressed = RwSignal::new(None::<(String, Option<String>)>);
    let pressed_row = move || pressed.get_untracked().map(|(row, _)| row);
    let retargeted = StoredValue::new(false);
    let press = move |ev: MouseEvent| {
        if retargeted.get_value() {
            return;
        }
        let Some(target) = ev.target().and_then(|target| target.dyn_into::<Element>().ok()) else { return };
        let closest = |selector| target.closest(selector).ok().flatten();
        // No menu over headers and empty space.
        let Some(row) = closest("tr[data-row-id]") else { return ev.stop_propagation() };
        let cell = closest("td[data-col-id]");
        let id = row.get_attribute("data-row-id").unwrap_or_default();
        let column = cell.as_ref().and_then(|cell| cell.get_attribute("data-col-id"));
        pressed.set(Some((id.clone(), column.clone())));
        let _ = row.set_attribute("data-context-open", "");
        // As in a spreadsheet, the press selects its cell unless it lands inside a selection.
        if let Some(column) = column
            && !cell.is_some_and(|cell| cell.has_attribute("data-cell-selected"))
        {
            table.focus_cell(GridCell::new(id, column));
        }
        // A control would keep the press for itself: it is sent again to the menu.
        const CONTROLS: &str =
            "button, a, input, select, textarea, [contenteditable], [role=\"combobox\"], [role=\"checkbox\"]";
        if closest(CONTROLS).is_some() {
            ev.prevent_default();
            ev.stop_propagation();
            let init = MouseEventInit::new();
            init.set_bubbles(true);
            init.set_cancelable(true);
            init.set_client_x(ev.client_x());
            init.set_client_y(ev.client_y());
            let again = MouseEvent::new_with_mouse_event_init_dict("contextmenu", &init);
            if let Some((again, trigger)) = again.ok().zip(ev.current_target()) {
                // Once this listener has returned: it cannot run inside itself.
                queue_microtask(move || {
                    retargeted.set_value(true);
                    let _ = trigger.dispatch_event(&again);
                    retargeted.set_value(false);
                });
            }
        }
    };
    let menu_toggled = move |open: bool| {
        if open {
            return;
        }
        let marked = card.get_untracked().and_then(|card| card.query_selector("[data-context-open]").ok().flatten());
        if let Some(row) = marked {
            let _ = row.remove_attribute("data-context-open");
        }
    };
    let edit_pressed = move |_| {
        if let Some((row, Some(column))) = pressed.get_untracked() {
            api.edit_cell(GridCell::new(row, column));
        }
    };
    let deleting = RwSignal::new(None::<String>);
    let deleting_text = move || {
        let name = deleting.get().and_then(|id| find(&id)).map(|product| product.name).filter(|name| !name.is_empty());
        name.map_or_else(
            || "The row is removed from the grid.".into(),
            |name| format!("\"{name}\" is removed from the grid."),
        )
    };
    let confirm_delete = move |_| {
        if let Some(row) = deleting.get_untracked() {
            delete_row(&row);
        }
        deleting.set(None);
    };

    let layout = DataGridLayout {
        dense: true,
        cell_selection: true,
        cell_fill_handle: Some(DataGridFillHandle::Square),
        cell_border: true,
        columns_resizable: true,
        columns_pinnable: true,
        ..Default::default()
    };
    let classes = DataGridClasses {
        edge_cell: "first:ps-4 last:pe-4 [&:has(+[data-slot=data-grid-table-fill-body-cell]:last-child)]:pe-4 [&:has(+[data-slot=data-grid-table-fill-head-cell]:last-child)]:pe-4".into(),
        // The row the open menu is about.
        body_row: "data-[context-open]:bg-muted/50 data-[context-open]:[&>td[data-pinned]]:bg-[color-mix(in_oklab,var(--muted)_50%,var(--data-grid-surface,var(--card)))]".into(),
        ..Default::default()
    };
    view! {
        <DataGrid
            table=table
            record_count=count
            layout=layout
            classes=classes
            on_cells_change=write
            on_cell_edit_request=move |request| open_control(request, card)
            on_cell_selection_change=move |snapshot| selection.set(snapshot)
            on_cells_copy=move |copy: DataGridCellsCopy| {
                let count = copy.cells.iter().map(Vec::len).sum();
                let done = if copy.cut { "Cut" } else { "Copied" };
                copies.say(ToastKind::Info, format!("{done} {count} {} to clipboard", cells(count)));
            }
            row_status=move |row: GridRow| store.rows.with(|rows| rows.get(row.id()).copied())
            cell_status=move |(row, column): (GridRow, String)| {
                let cell = (row.id().to_string(), column);
                store.touched.with(|touched| touched.contains(&cell).then_some(DataGridCellStatus::Dirty))
            }
        >
            <Card class="w-full gap-3 py-3.5" {..node_ref::<Div, _>(card)}>
                <CardHeader class="items-center px-3.5">
                    <CardTitle>"Products"</CardTitle>
                    <CardAction>
                        <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on:click=add_row>
                            "Add row"
                        </Button>
                    </CardAction>
                </CardHeader>
                <ContextMenu on_open_change=menu_toggled>
                    <ContextMenuTrigger on:contextmenu:capture=press>
                        <DataGridContainer class="border-y">
                            <DataGridScrollArea>
                                <DataGridTable />
                            </DataGridScrollArea>
                            <DataGridCellSelection api=api />
                        </DataGridContainer>
                    </ContextMenuTrigger>
                    <ContextMenuContent class="w-44">
                        <ContextMenuGroup>
                            <ContextMenuLabel>"Cell"</ContextMenuLabel>
                            <ContextMenuItem on:click=edit_pressed>"Edit cell"</ContextMenuItem>
                            <ContextMenuItem on:click=copy_selection>"Copy"</ContextMenuItem>
                            <ContextMenuItem on:click=clear_selection>"Clear"</ContextMenuItem>
                        </ContextMenuGroup>
                        <ContextMenuSeparator />
                        <ContextMenuGroup>
                            <ContextMenuLabel>"Row"</ContextMenuLabel>
                            <ContextMenuItem on:click=move |_| {
                                if let Some(row) = pressed_row() {
                                    duplicate_row(&row);
                                }
                            }>"Duplicate"</ContextMenuItem>
                            <ContextMenuItem on:click=move |_| {
                                if let Some(row) = pressed_row() {
                                    copy_row(&row);
                                }
                            }>"Copy row"</ContextMenuItem>
                            <ContextMenuItem
                                class="text-destructive"
                                on:click=move |_| deleting.set(pressed_row())
                            >
                                "Delete row"
                            </ContextMenuItem>
                        </ContextMenuGroup>
                    </ContextMenuContent>
                </ContextMenu>
                <CardFooter class="border-none bg-transparent! px-3.5 py-0">
                    <DataGridPagination />
                </CardFooter>
            </Card>
            <AlertDialog
                open=Signal::derive(move || deleting.with(Option::is_some))
                on_open_change=move |open: bool| {
                    if !open {
                        deleting.set(None);
                    }
                }
            >
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>"Delete this row?"</AlertDialogTitle>
                        <AlertDialogDescription>
                            {deleting_text} " " "This cannot be undone."
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                        <AlertDialogAction variant=ButtonVariant::Destructive on:click=confirm_delete>
                            "Delete"
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
            {toaster(toasts)}
        </DataGrid>
    }
}
