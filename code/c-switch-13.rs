use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSwitch13() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <p class="mb-3 text-sm font-medium">"Editor Preferences"</p>
            <Separator />
            <div class="flex flex-col">
                <label for="auto-save" class="flex cursor-pointer items-center justify-between border-b py-3 last:border-b-0">
                    <div class="flex flex-col gap-0.5">
                        <span class="text-sm font-medium">"Auto-save"</span>
                        <span class="text-muted-foreground text-xs">"Save changes automatically"</span>
                    </div>
                    <Switch id="auto-save" default_checked=true size=SwitchSize::Sm />
                </label>
                <label for="spell-check" class="flex cursor-pointer items-center justify-between border-b py-3 last:border-b-0">
                    <div class="flex flex-col gap-0.5">
                        <span class="text-sm font-medium">"Spell check"</span>
                        <span class="text-muted-foreground text-xs">"Highlight spelling errors"</span>
                    </div>
                    <Switch id="spell-check" default_checked=true size=SwitchSize::Sm />
                </label>
                <label for="line-numbers" class="flex cursor-pointer items-center justify-between border-b py-3 last:border-b-0">
                    <div class="flex flex-col gap-0.5">
                        <span class="text-sm font-medium">"Line numbers"</span>
                        <span class="text-muted-foreground text-xs">"Show line numbers in editor"</span>
                    </div>
                    <Switch id="line-numbers" default_checked=false size=SwitchSize::Sm />
                </label>
            </div>
        </div>
    }
}
