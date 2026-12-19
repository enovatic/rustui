use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const STATUSES: [&str; 3] = ["Pending", "Shipped", "Cancelled"];

#[component]
pub fn CInputGroup37() -> impl IntoView {
    let search_query = RwSignal::new(String::new());
    let selected = RwSignal::new(Vec::<&'static str>::new());
    let is_searching = Memo::new(move |_| !search_query.with(String::is_empty));
    let count = Memo::new(move |_| selected.with(Vec::len));
    let toggle = move |status: &'static str| {
        selected.update(|selected| match selected.iter().position(|item| *item == status) {
            Some(index) => drop(selected.remove(index)),
            None => selected.push(status),
        });
    };
    let row = move |status: &'static str| {
        let id = format!("order-status-{status}");
        view! {
            <div class="flex items-center gap-2.5">
                <Checkbox
                    id=id.clone()
                    checked=Signal::derive(move || selected.with(|selected| selected.contains(&status)))
                    on_checked_change=move |_| toggle(status)
                />
                <Label html_for=id class="text-sm font-normal">
                    {status}
                </Label>
            </div>
        }
    };
    view! {
        <Field class="max-w-sm">
            <InputGroup>
                <InputGroupAddon align=InputGroupAddonAlign::InlineStart>
                    <Icon icon=lucide::SEARCH_ICON />
                </InputGroupAddon>
                <InputGroupInput
                    attr:placeholder="Search orders..."
                    prop:value=move || search_query.get()
                    attr:value=move || search_query.get()
                    on:input=move |ev| search_query.set(event_target_value(&ev))
                />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd class="gap-1">
                    <Show when=move || is_searching.get()>
                        <InputGroupButton
                            attr:aria-label="Clear search"
                            size=InputGroupButtonSize::IconXs
                            variant=ButtonVariant::Ghost
                            on:click=move |_| search_query.set(String::new())
                        >
                            <Icon icon=lucide::XICON />
                        </InputGroupButton>
                    </Show>
                    <Popover>
                        <PopoverTrigger
                            render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs)
                                .with_class("gap-1.5")
                                .attr("aria-label", "Filter order status")
                        >
                            <Icon icon=lucide::LIST_FILTER_ICON class="size-3.5" />
                            "Status"
                            <Show when=move || count.get() != 0>
                                <span class="text-muted-foreground tabular-nums">{count}</span>
                            </Show>
                        </PopoverTrigger>
                        <PopoverContent align=Align::End class="w-40 p-3">
                            <div class="flex flex-col gap-2">{STATUSES.map(row).collect_view()}</div>
                        </PopoverContent>
                    </Popover>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
