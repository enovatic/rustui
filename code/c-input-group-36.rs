use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup36() -> impl IntoView {
    let method = RwSignal::new("GET".to_string());
    view! {
        <Field class="max-w-md">
            <InputGroup>
                <InputGroupAddon>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs).with_class(Signal::derive(move || cn!("gap-1.5 font-mono text-xs", if method.get() == "GET" { "text-emerald-600 dark:text-emerald-400" } else if method.get() == "POST" { "text-blue-500" } else if method.get() == "PUT" { "text-amber-500" } else if method.get() == "PATCH" { "text-violet-500" } else { "text-destructive" }))).attr("aria-label", Signal::derive(move || format!("HTTP method: {}", method.get())))>
                            {move || method.get()}
                            <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::Start class="w-28">
                            <DropdownMenuGroup>
                                <DropdownMenuItem class=cn!("font-mono text-xs font-semibold", "text-emerald-600 dark:text-emerald-400")>
                                    "GET"
                                </DropdownMenuItem>
                                <DropdownMenuItem class=cn!("font-mono text-xs font-semibold", "text-blue-500")>
                                    "POST"
                                </DropdownMenuItem>
                                <DropdownMenuItem class=cn!("font-mono text-xs font-semibold", "text-amber-500")>
                                    "PUT"
                                </DropdownMenuItem>
                                <DropdownMenuItem class=cn!("font-mono text-xs font-semibold", "text-violet-500")>
                                    "PATCH"
                                </DropdownMenuItem>
                                <DropdownMenuItem class=cn!("font-mono text-xs font-semibold", "text-destructive")>
                                    "DELETE"
                                </DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
                <InputGroupInput attr:value="/v1/agents/run" class="font-mono text-xs" attr:aria-label="API endpoint path" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupButton size=InputGroupButtonSize::Xs attr:aria-label="Send request">
                        "Send"
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
