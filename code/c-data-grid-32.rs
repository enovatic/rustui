use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct Person {
    name: &'static str,
    avatar: &'static str,
    initials: &'static str,
}

#[derive(Clone, PartialEq)]
struct Entry {
    id: String,
    person: Person,
    metrics: Vec<u32>,
    total: u32,
}

const METRICS: usize = 36;
const ROWS: usize = 1000;
const COLUMN_JUMP: usize = 8;

const PEOPLE: [Person; 10] = [
    Person {
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        initials: "AJ",
    },
    Person {
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        initials: "SC",
    },
    Person {
        name: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        initials: "MR",
    },
    Person {
        name: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        initials: "EW",
    },
    Person {
        name: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        initials: "DK",
    },
    Person {
        name: "Aron Thompson",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        initials: "AT",
    },
    Person {
        name: "James Brown",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        initials: "JB",
    },
    Person {
        name: "Maria Garcia",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        initials: "MG",
    },
    Person {
        name: "Nick Johnson",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        initials: "NJ",
    },
    Person {
        name: "Liam Thompson",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        initials: "LT",
    },
];

fn entry(row: usize) -> Entry {
    let metrics: Vec<u32> = (0..METRICS).map(|metric| 100 + ((row * 37 + metric * 19) % 900) as u32).collect();
    Entry { id: (row + 1).to_string(), person: PEOPLE[row % PEOPLE.len()], total: metrics.iter().sum(), metrics }
}

fn metric_id(metric: usize) -> String {
    format!("metric-{}", metric + 1)
}

fn grouped(value: u32) -> String {
    NumberFormat::default().format(value.into(), "en-US")
}

fn metric_column(metric: usize) -> DataColumn<Entry> {
    DataColumn::new(metric_id(metric), move |entry: &Entry| entry.metrics[metric])
        .header_view(move |column| {
            view! { <DataGridColumnHeader title=format!("Metric {:02}", metric + 1) column=column /> }
        })
        .cell(move |row| {
            view! {
                <span class="block text-right font-mono tabular-nums">{grouped(row.original().metrics[metric])}</span>
            }
        })
        .size(124.0)
}

#[component]
pub fn CDataGrid32() -> impl IntoView {
    let mut columns = vec![
        DataColumn::new("id", |entry: &Entry| entry.id.clone())
            .header_view(|column| view! { <DataGridColumnHeader title="#" column=column /> })
            .cell(|row| view! { <span class="text-muted-foreground tabular-nums">{row.original().id.clone()}</span> })
            .size(72.0)
            .sortable(false)
            .hideable(false),
        DataColumn::new("name", |entry: &Entry| entry.person.name)
            .header_view(|column| view! { <DataGridColumnHeader title="Team member" column=column /> })
            .cell(|row| {
                let person = row.original().person;
                view! {
                    <div class="flex items-center gap-2">
                        <Avatar class="size-6">
                            <AvatarImage src=person.avatar alt=person.name />
                            <AvatarFallback class="text-[10px]">{person.initials}</AvatarFallback>
                        </Avatar>
                        <span class="text-foreground truncate font-medium">{person.name}</span>
                    </div>
                }
            })
            .size(190.0)
            .hideable(false),
    ];
    columns.extend((0..METRICS).map(metric_column));
    columns.push(
        DataColumn::new("total", |entry: &Entry| entry.total)
            .header_view(|column| view! { <DataGridColumnHeader title="Total" column=column /> })
            .cell(|row| {
                view! { <span class="block text-right font-medium tabular-nums">{grouped(row.original().total)}</span> }
            })
            .size(132.0)
            .hideable(false),
    );
    let table = DataTable::builder(columns, (0..ROWS).map(entry).collect::<Vec<_>>())
        .row_id(|entry| entry.id.clone())
        .pinned_columns(PinSide::Start, ["id", "name"])
        .pinned_columns(PinSide::End, ["total"])
        .manual_pagination()
        .build();
    let target = RwSignal::new(0_usize);
    // The jump counts unpinned columns only. A pinned metric is already in view.
    let target_column = Signal::derive(move || {
        let pinning = table.column_pinning().get();
        let is_free = |metric: &usize| {
            let id = metric_id(*metric);
            !pinning.start.contains(&id) && !pinning.end.contains(&id)
        };
        (0..METRICS).filter(is_free).position(|metric| metric == target.get())
    });
    let jump =
        move |by: isize| move |_| target.update(|target| *target = target.saturating_add_signed(by).min(METRICS - 1));
    view! {
        <DataGrid
            table=table
            record_count=ROWS
            layout=DataGridLayout {
                dense: true,
                columns_pinnable: true,
                columns_resizable: true,
                header_sticky: true,
                ..Default::default()
            }
            // Above the pinned cells, which would otherwise cover the header while the rows scroll under it.
            classes=DataGridClasses {
                header_sticky: "sticky top-0 z-40 bg-muted/90 backdrop-blur-xs".into(),
                ..Default::default()
            }
        >
            <Card class="w-full gap-3 overflow-hidden py-3.5 pb-0">
                <CardHeader class="items-center px-3.5">
                    <CardTitle>"Performance Matrix"</CardTitle>
                    <CardAction class="flex items-center gap-2">
                        <span class="text-muted-foreground hidden text-xs tabular-nums sm:inline">
                            "Metric "
                            {move || format!("{:02}", target.get() + 1)}
                            " of"
                            " "
                            {METRICS}
                        </span>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Icon
                            class="size-8"
                            disabled=Signal::derive(move || target.get() == 0)
                            on:click=jump(-(COLUMN_JUMP as isize))
                            attr:aria-label="Show previous metric columns"
                            attr:title="Show previous metric columns"
                        >
                            <Icon icon=lucide::CHEVRON_LEFT_ICON attr:aria-hidden="true" />
                        </Button>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Icon
                            class="size-8"
                            disabled=Signal::derive(move || target.get() == METRICS - 1)
                            on:click=jump(COLUMN_JUMP as isize)
                            attr:aria-label="Show next metric columns"
                            attr:title="Show next metric columns"
                        >
                            <Icon icon=lucide::CHEVRON_RIGHT_ICON attr:aria-hidden="true" />
                        </Button>
                    </CardAction>
                </CardHeader>
                <DataGridContainer class="border-t">
                    <DataGridScrollArea class="h-[480px]">
                        <DataGridTableVirtual
                            estimate_size=41.0
                            overscan=8
                            virtual_columns=true
                            smooth_scroll=true
                            scroll_to_column=target_column
                            scroll_to_column_align=ScrollAlign::Center
                        />
                    </DataGridScrollArea>
                </DataGridContainer>
            </Card>
        </DataGrid>
    }
}
