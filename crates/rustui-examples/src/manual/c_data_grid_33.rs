use leptos::prelude::*;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct Order {
    id: &'static str,
    reference: &'static str,
    customer: &'static str,
    avatar: &'static str,
    initials: &'static str,
    city: &'static str,
    shipped: bool,
    total: f64,
}

const ORDERS: [Order; 7] = [
    Order {
        id: "1",
        reference: "ORD-4417",
        customer: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        initials: "AJ",
        city: "Berlin",
        shipped: true,
        total: 249.9,
    },
    Order {
        id: "2",
        reference: "ORD-4418",
        customer: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        initials: "SC",
        city: "Osaka",
        shipped: false,
        total: 89.0,
    },
    Order {
        id: "3",
        reference: "ORD-4421",
        customer: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        initials: "MR",
        city: "Madrid",
        shipped: true,
        total: 1290.5,
    },
    Order {
        id: "4",
        reference: "ORD-4425",
        customer: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        initials: "EW",
        city: "Hamburg",
        shipped: false,
        total: 45.25,
    },
    Order {
        id: "5",
        reference: "ORD-4430",
        customer: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        initials: "DK",
        city: "Seoul",
        shipped: true,
        total: 615.0,
    },
    Order {
        id: "6",
        reference: "ORD-4433",
        customer: "Maria Garcia",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        initials: "MG",
        city: "Lisbon",
        shipped: false,
        total: 132.75,
    },
    Order {
        id: "7",
        reference: "ORD-4440",
        customer: "James Brown",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        initials: "JB",
        city: "Toronto",
        shipped: true,
        total: 78.4,
    },
];

/// One entry per language: the texts of the grid itself, and those of its content, which the grid never translates.
struct Language {
    code: &'static str,
    label: &'static str,
    locale: &'static str,
    currency: &'static str,
    reference: &'static str,
    customer: &'static str,
    city: &'static str,
    status: &'static str,
    total: &'static str,
    shipped: &'static str,
    processing: &'static str,
    grid: DataGridI18n,
}

static LANGUAGES: [Language; 3] = [
    Language {
        code: "en",
        label: "EN",
        locale: "en-US",
        currency: "USD",
        reference: "Order",
        customer: "Customer",
        city: "City",
        status: "Status",
        total: "Total",
        shipped: "Shipped",
        processing: "Processing",
        grid: DEFAULT_DATA_GRID_I18N,
    },
    Language {
        code: "de",
        label: "DE",
        locale: "de-DE",
        currency: "EUR",
        reference: "Bestellung",
        customer: "Kunde",
        city: "Stadt",
        status: "Status",
        total: "Summe",
        shipped: "Versandt",
        processing: "In Bearbeitung",
        grid: DataGridI18n {
            sort_ascending: "Aufsteigend",
            sort_descending: "Absteigend",
            pin_column_start: "Links anheften",
            pin_column_end: "Rechts anheften",
            move_column_start: "Nach links verschieben",
            move_column_end: "Nach rechts verschieben",
            columns_menu: "Spalten",
            toggle_columns: "Spalten ein- und ausblenden",
            select_all: "Alle auswählen",
            select_row: "Zeile auswählen",
            rows_per_page: "Zeilen pro Seite",
            pagination_info: |from, to, count| format!("{from}-{to} von {count}"),
            previous_page: "Vorherige Seite",
            next_page: "Nächste Seite",
            go_to_page: |page| format!("Seite {page}"),
            empty: "Keine Daten vorhanden",
            // The other texts stay in English.
            ..DEFAULT_DATA_GRID_I18N
        },
    },
    Language {
        code: "ja",
        label: "日本語",
        locale: "ja-JP",
        currency: "JPY",
        reference: "注文",
        customer: "顧客",
        city: "都市",
        status: "状態",
        total: "合計",
        shipped: "発送済み",
        processing: "処理中",
        grid: DataGridI18n {
            sort_ascending: "昇順",
            sort_descending: "降順",
            pin_column_start: "左に固定",
            pin_column_end: "右に固定",
            move_column_start: "左へ移動",
            move_column_end: "右へ移動",
            columns_menu: "列",
            toggle_columns: "列の表示切り替え",
            select_all: "すべて選択",
            select_row: "行を選択",
            rows_per_page: "1ページの行数",
            // Japanese counts the total first: that is why these texts are functions.
            pagination_info: |from, to, count| format!("{count}件中 {from}-{to}件"),
            previous_page: "前のページ",
            next_page: "次のページ",
            go_to_page: |page| format!("{page}ページ目"),
            empty: "データがありません",
            ..DEFAULT_DATA_GRID_I18N
        },
    },
];

fn columns(language: &'static Language) -> Vec<DataColumn<Order>> {
    vec![
        DataColumn::display("select")
            .header_view(|_| view! { <DataGridTableRowSelectAll /> })
            .cell(|row| view! { <DataGridTableRowSelect row=row /> })
            .size(44.0)
            .sortable(false)
            .hideable(false)
            .resizable(false),
        DataColumn::new("reference", |order: &Order| order.reference)
            .header_view(|column| view! { <DataGridColumnHeader title=language.reference column=column /> })
            .cell(|row| view! { <span class="font-mono text-xs">{row.original().reference}</span> })
            .size(110.0),
        DataColumn::new("customer", |order: &Order| order.customer)
            .header_view(|column| view! { <DataGridColumnHeader title=language.customer column=column /> })
            .cell(|row| {
                let order = *row.original();
                view! {
                    <div class="flex items-center gap-2">
                        <Avatar class="size-6">
                            <AvatarImage src=order.avatar alt=order.customer />
                            <AvatarFallback class="text-[10px]">{order.initials}</AvatarFallback>
                        </Avatar>
                        <span class="text-foreground truncate font-medium">{order.customer}</span>
                    </div>
                }
            })
            .size(200.0),
        DataColumn::new("city", |order: &Order| order.city)
            .header_view(|column| view! { <DataGridColumnHeader title=language.city column=column /> })
            .cell(|row| view! { <span class="truncate">{row.original().city}</span> })
            .size(120.0),
        DataColumn::new("status", |order: &Order| if order.shipped { "shipped" } else { "processing" })
            .header_view(|column| view! { <DataGridColumnHeader title=language.status column=column /> })
            .cell(|row| {
                let (variant, label) = if row.original().shipped {
                    (BadgeVariant::SuccessLight, language.shipped)
                } else {
                    (BadgeVariant::WarningLight, language.processing)
                };
                view! { <Badge variant=variant>{label}</Badge> }
            })
            .size(140.0),
        DataColumn::new("total", |order: &Order| order.total)
            .header_view(|column| view! { <DataGridColumnHeader title=language.total column=column /> })
            .cell(|row| {
                let total = NumberFormat::currency(language.currency).format(row.original().total, language.locale);
                view! { <span class="block text-end tabular-nums">{total}</span> }
            })
            .size(130.0)
            .header_class("text-end [&>div]:justify-end"),
    ]
}

#[component]
pub fn CDataGrid33() -> impl IntoView {
    let code = RwSignal::new("en".to_string());
    let language = move || LANGUAGES.iter().find(|language| *code.read() == language.code).unwrap_or(&LANGUAGES[0]);
    let table = DataTable::builder(Signal::derive(move || columns(language())), ORDERS.to_vec())
        .row_id(|order| order.id.to_string())
        .page_size(5)
        .build();
    let choose = move |chosen: Vec<String>| {
        if let Some(first) = chosen.into_iter().next() {
            code.set(first);
        }
    };
    view! {
        <DataGrid
            table=table
            record_count=ORDERS.len()
            i18n=Signal::derive(move || &language().grid)
            layout=DataGridLayout { columns_pinnable: true, columns_movable: true, ..Default::default() }
        >
            <Card class="w-full gap-3 py-3.5">
                <CardHeader class="items-center px-3.5">
                    <CardTitle>"Orders"</CardTitle>
                    <CardAction>
                        <ToggleGroup
                            variant=ToggleVariant::Outline
                            size=ToggleSize::Sm
                            value=Signal::derive(move || vec![code.get()])
                            on_value_change=choose
                            attr:aria-label="Grid language"
                        >
                            {LANGUAGES
                                .iter()
                                .map(|language| view! { <ToggleGroupItem value=language.code>{language.label}</ToggleGroupItem> })
                                .collect_view()}
                        </ToggleGroup>
                    </CardAction>
                </CardHeader>
                <DataGridContainer class="border-y">
                    <DataGridScrollArea>
                        <DataGridTable />
                    </DataGridScrollArea>
                </DataGridContainer>
                <CardFooter class="border-none bg-transparent! px-3.5 py-0">
                    <DataGridPagination />
                </CardFooter>
            </Card>
        </DataGrid>
    }
}
