use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup12() -> impl IntoView {
    let country = RwSignal::new("+1".to_string());
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs)>
                            <span class="tabular-nums">{move || country.get()}</span>
                            <Icon icon=lucide::CHEVRON_DOWN_ICON />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::Start class="min-w-24">
                            <DropdownMenuItem on:click=move |_| country.set("+1".to_string())>
                                "+1 (US)"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| country.set("+44".to_string())>
                                "+44 (UK)"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| country.set("+61".to_string())>
                                "+61 (AU)"
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
                <InputGroupInput r#type="tel" attr:placeholder="123 456 7890" />
            </InputGroup>
        </Field>
    }
}
