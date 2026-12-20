use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct OptionValue {
    id: &'static str,
    value: &'static str,
}

#[derive(Clone)]
struct OptionGroup {
    id: &'static str,
    name: &'static str,
    values: Vec<OptionValue>,
}

fn group(id: &'static str, name: &'static str, values: &[(&'static str, &'static str)]) -> OptionGroup {
    OptionGroup { id, name, values: values.iter().map(|(id, value)| OptionValue { id, value }).collect() }
}

fn option_groups() -> Vec<OptionGroup> {
    vec![
        group("1", "Colors", &[("1-1", "White"), ("1-2", "Black"), ("1-3", "Grey"), ("1-4", "Green")]),
        group("2", "Sizes", &[("2-1", "Small"), ("2-2", "Medium"), ("2-3", "Large")]),
        group("3", "Materials", &[("3-1", "Cotton"), ("3-2", "Polyester"), ("3-3", "Wool")]),
    ]
}

/// "1. White, 2. Black"
fn numbered<'a>(names: impl Iterator<Item = &'a str>) -> String {
    names.enumerate().map(|(at, name)| format!("{}. {name}", at + 1)).collect::<Vec<_>>().join(", ")
}

#[component]
pub fn CSortable3() -> impl IntoView {
    let groups = RwSignal::new(option_groups());
    let reorder = move |next: Vec<OptionGroup>| {
        let order = numbered(next.iter().map(|group| group.name));
        groups.set(next);
        toast::success("Option groups reordered successfully!").description(order).show();
    };
    let reorder_values = move |id: &str, next: Vec<OptionValue>| {
        let order = numbered(next.iter().map(|value| value.value));
        groups.update(|groups| {
            if let Some(group) = groups.iter_mut().find(|group| group.id == id) {
                group.values = next;
            }
        });
        toast::success("Values reordered successfully!").description(order).show();
    };
    let values_of = move |id: &'static str| {
        Memo::new(move |_| {
            groups
                .with(|groups| groups.iter().find(|group| group.id == id).map(|group| group.values.clone()))
                .unwrap_or_default()
        })
    };
    view! {
        <div class="mx-auto w-full max-w-sm space-y-6 p-6">
            <Sortable
                value=groups
                on_value_change=reorder
                get_item_value=|group: &OptionGroup| group.id.to_string()
                class="space-y-4"
            >
                <For each=move || groups.get() key=|group| group.id let:group>
                    <SortableItem value=group.id>
                        <Card class="p-2">
                            <CardContent class="p-0">
                                <div class="mb-2 flex items-center gap-2">
                                    <SortableItemHandle class="text-muted-foreground hover:text-foreground cursor-grab">
                                        <Icon icon=lucide::GRIP_VERTICAL_ICON class="h-4 w-4" />
                                    </SortableItemHandle>
                                    <h3 class="text-sm font-semibold">{group.name}</h3>
                                </div>

                                {
                                    let values = values_of(group.id);
                                    view! {
                                        <Sortable
                                            value=values
                                            on_value_change=move |next| reorder_values(group.id, next)
                                            get_item_value=|value: &OptionValue| value.id.to_string()
                                            class="space-y-2"
                                        >
                                            <For each=move || values.get() key=|value| value.id let:value>
                                                <SortableItem value=value.id>
                                                    <div class="border-border rounded-md flex items-center gap-2 border p-1.5">
                                                        <SortableItemHandle class="text-muted-foreground hover:text-foreground cursor-grab">
                                                            <Icon icon=lucide::GRIP_VERTICAL_ICON class="h-4 w-4" />
                                                        </SortableItemHandle>
                                                        <span class="flex-1 text-sm">{value.value}</span>
                                                    </div>
                                                </SortableItem>
                                            </For>
                                        </Sortable>
                                    }
                                }
                            </CardContent>
                        </Card>
                    </SortableItem>
                </For>
            </Sortable>
        </div>
    }
}
