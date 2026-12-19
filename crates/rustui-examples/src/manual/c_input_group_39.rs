use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Statut, et nombre de contacts qui l'ont.
const STATUSES: [(&str, u32); 3] = [("Active", 12), ("Lead", 7), ("Prospect", 5)];

#[component]
pub fn CInputGroup39() -> impl IntoView {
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
    let row = move |(status, total): (&'static str, u32)| {
        let id = format!("contact-status-{status}");
        view! {
            <div class="flex items-center gap-2.5">
                <Checkbox
                    id=id.clone()
                    checked=Signal::derive(move || selected.with(|selected| selected.contains(&status)))
                    on_checked_change=move |_| toggle(status)
                />
                <Label html_for=id class="flex grow items-center justify-between gap-1.5 font-normal">
                    {status}
                    <span class="text-muted-foreground text-xs">{total}</span>
                </Label>
            </div>
        }
    };
    let filter = move || match count.get() {
        0 => "Status".into_any(),
        count => view! { <span class="tabular-nums">{count}</span> }.into_any(),
    };
    view! {
        <Field class="max-w-sm">
            <InputGroup>
                <InputGroupAddon align=InputGroupAddonAlign::InlineStart>
                    <Icon icon=lucide::SEARCH_ICON />
                </InputGroupAddon>
                <InputGroupInput
                    attr:placeholder="Search contacts..."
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
                                .attr("aria-label", "Filter contacts")
                        >
                            <Icon icon=lucide::LIST_FILTER_ICON class="size-3.5" />
                            {filter}
                        </PopoverTrigger>
                        <PopoverContent align=Align::End class="w-44 p-3">
                            <div class="flex flex-col gap-2">{STATUSES.map(row).collect_view()}</div>
                        </PopoverContent>
                    </Popover>
                    <DropdownMenu>
                        <DropdownMenuTrigger
                            render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconXs)
                                .attr("aria-label", "More actions")
                        >
                            <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="w-36">
                            <DropdownMenuGroup>
                                <DropdownMenuItem>"Bulk email"</DropdownMenuItem>
                                <DropdownMenuItem>"Export CSV"</DropdownMenuItem>
                                <DropdownMenuItem>"Add contact"</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
