use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCombobox21() -> impl IntoView {
    let status = RwSignal::new(Some("Planned".to_string()));
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Backlog", "Planned", "In Progress", "Paused", "Completed", "Cancelled"] value=Signal::derive(move || status.get().unwrap_or_default()) on_value_change=move |next: String| status.set(Some(next).filter(|v| !v.is_empty())) auto_highlight=true>
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    <ComboboxValue view=|chosen: Values| match chosen.first() {
                            "Backlog" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::CIRCLE_DOT_ICON class=cn!("text-muted-foreground/70! **:text-muted-foreground/70! size-4 shrink-0") />
                                    <span class="truncate">"Backlog"</span>
                                </span>
                            }.into_any(),
                            "Planned" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::CIRCLE_ICON class=cn!("text-foreground/70! [&_*]:text-foreground/70! size-4 shrink-0") />
                                    <span class="truncate">"Planned"</span>
                                </span>
                            }.into_any(),
                            "In Progress" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::CIRCLE_DOT_ICON class=cn!("size-4 shrink-0 text-sky-500! [&_*]:text-sky-500!") />
                                    <span class="truncate">"In Progress"</span>
                                </span>
                            }.into_any(),
                            "Paused" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::PAUSE_CIRCLE_ICON class=cn!("size-4 shrink-0 text-amber-500! [&_*]:text-amber-500!") />
                                    <span class="truncate">"Paused"</span>
                                </span>
                            }.into_any(),
                            "Completed" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::CIRCLE_CHECK_ICON class=cn!("size-4 shrink-0 text-emerald-500! [&_*]:text-emerald-500!") />
                                    <span class="truncate">"Completed"</span>
                                </span>
                            }.into_any(),
                            "Cancelled" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::CIRCLE_XICON class=cn!("text-muted-foreground! [&_*]:text-muted-foreground! size-4 shrink-0") />
                                    <span class="truncate">"Cancelled"</span>
                                </span>
                            }.into_any(),
                            _ => view! {
                                <span class="text-muted-foreground">"Set status"</span>
                            }.into_any(),
                        } placeholder="Set status" />
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Change status" class="mb-1" />
                    <ComboboxEmpty>"No statuses found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="Backlog">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::CIRCLE_DOT_ICON class=cn!("text-muted-foreground/70! **:text-muted-foreground/70! size-4 shrink-0") />
                                <span class="truncate">"Backlog"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxItem value="Planned">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::CIRCLE_ICON class=cn!("text-foreground/70! [&_*]:text-foreground/70! size-4 shrink-0") />
                                <span class="truncate">"Planned"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxItem value="In Progress">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::CIRCLE_DOT_ICON class=cn!("size-4 shrink-0 text-sky-500! [&_*]:text-sky-500!") />
                                <span class="truncate">"In Progress"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxItem value="Paused">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::PAUSE_CIRCLE_ICON class=cn!("size-4 shrink-0 text-amber-500! [&_*]:text-amber-500!") />
                                <span class="truncate">"Paused"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxItem value="Completed">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::CIRCLE_CHECK_ICON class=cn!("size-4 shrink-0 text-emerald-500! [&_*]:text-emerald-500!") />
                                <span class="truncate">"Completed"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxItem value="Cancelled">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::CIRCLE_XICON class=cn!("text-muted-foreground! [&_*]:text-muted-foreground! size-4 shrink-0") />
                                <span class="truncate">"Cancelled"</span>
                            </span>
                        </ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}
