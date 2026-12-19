use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[derive(Clone, Copy)]
struct ApiKey {
    name: &'static str,
    key: &'static str,
}

const KEYS: [ApiKey; 3] = [
    ApiKey { name: "Production", key: "AUDO230454*242SDIFPPL" },
    ApiKey { name: "Development", key: "DUILO30454*242SDIFUIP" },
    ApiKey { name: "Staging", key: "IPPODAS230454*242SDI" },
];

#[component]
fn ApiKeyRow(item: ApiKey, #[prop(into)] on_delete: Callback<()>) -> impl IntoView {
    let clipboard = use_clipboard(Duration::from_secs(2));
    let copy_icon = move || match clipboard.copied() {
        true => view! { <Icon icon=lucide::CHECK_ICON class="text-green-500" /> }.into_any(),
        false => view! { <Icon icon=lucide::COPY_ICON /> }.into_any(),
    };
    view! {
        <div class="flex items-center justify-between gap-3.5">
            <div class="flex items-center gap-3">
                <div class="flex items-center gap-1.5">
                    <div class="bg-muted border-border/60 flex size-5.5 shrink-0 items-center justify-center rounded-sm border-2">
                        <Icon icon=lucide::LOCK_ICON class="size-3.25 text-emerald-600" />
                    </div>
                    <div class="w-10 truncate text-xs">{item.name}</div>
                </div>
                <div class="bg-muted w-40 truncate rounded-md px-2 py-1 text-xs">{item.key}</div>
            </div>
            <div class="flex shrink-0 items-center">
                <DropdownMenu>
                    <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconXs)>
                        <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::Start class="min-w-32">
                        <DropdownMenuItem on:click=move |_| clipboard.copy(item.key)>
                            {copy_icon} <span>{move || if clipboard.copied() { "Copied" } else { "Copy key" }}</span>
                        </DropdownMenuItem>
                        <DropdownMenuItem
                            variant=MenuItemVariant::Destructive
                            on:click=move |_| on_delete.run(())
                        >
                            <Icon icon=lucide::TRASH_ICON />
                            <span>"Delete"</span>
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
        </div>
    }
}

#[component]
pub fn CCollapsible7() -> impl IntoView {
    let keys = RwSignal::new(KEYS.to_vec());
    let row = move |item: ApiKey| {
        let on_delete = move |()| keys.update(|keys| keys.retain(|key| key.name != item.name));
        view! { <ApiKeyRow item=item on_delete=on_delete /> }
    };
    view! {
        <div class="h-54 w-full max-w-xs">
            <Frame stacked=true dense=true spacing=FrameSpacing::Sm>
                <Collapsible default_open=true>
                    <CollapsibleTrigger class="flex w-full">
                        <FrameHeader class="flex grow flex-row items-center justify-between gap-1.5 py-1!">
                            <Icon
                                icon=lucide::CHEVRON_RIGHT_ICON
                                class="text-muted-foreground size-4 transition-transform in-aria-expanded:rotate-90"
                            />
                            <FrameTitle class="text-sm font-medium">"API Keys"</FrameTitle>
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::IconSm
                                class="hover:border-border ml-auto"
                                // Un bouton dans un bouton est coupé en deux par le navigateur.
                                render=As::span()
                            >
                                <Icon icon=lucide::PLUS_ICON />
                            </Button>
                        </FrameHeader>
                    </CollapsibleTrigger>
                    <CollapsibleContent>
                        <FramePanel>
                            <div class="flex flex-col gap-2.5">
                                <For each=move || keys.get() key=|item| item.name children=row />
                            </div>
                        </FramePanel>
                    </CollapsibleContent>
                </Collapsible>
            </Frame>
        </div>
    }
}
