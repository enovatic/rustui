use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CContextMenu7() -> impl IntoView {
    let user = RwSignal::new("pedro".to_string());
    let theme = RwSignal::new("light".to_string());
    view! {
        <div class="flex w-full items-center justify-center p-12">
            <ContextMenu>
                <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] w-full max-w-[300px] items-center justify-center border border-dashed text-sm">
                    "Right click here"
                </ContextMenuTrigger>
                <ContextMenuContent>
                    <ContextMenuGroup>
                        <ContextMenuLabel>"People"</ContextMenuLabel>
                        <ContextMenuRadioGroup value=user on_value_change=move |next| user.set(next)>
                            <ContextMenuRadioItem value="pedro">"Pedro Duarte"</ContextMenuRadioItem>
                            <ContextMenuRadioItem value="colm">"Colm Tuite"</ContextMenuRadioItem>
                        </ContextMenuRadioGroup>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuLabel>"Theme"</ContextMenuLabel>
                        <ContextMenuRadioGroup value=theme on_value_change=move |next| theme.set(next)>
                            <ContextMenuRadioItem value="light">"Light"</ContextMenuRadioItem>
                            <ContextMenuRadioItem value="dark">"Dark"</ContextMenuRadioItem>
                            <ContextMenuRadioItem value="system">"System"</ContextMenuRadioItem>
                        </ContextMenuRadioGroup>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        </div>
    }
}
