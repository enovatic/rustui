// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/separator (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSeparator1() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col gap-2 text-sm">
            <div class="flex flex-col gap-1">
                <div class="text-sm leading-none font-medium">"Design System"</div>
                <div class="text-muted-foreground text-xs">"The Foundation for your UI."</div>
            </div>
            <Separator />
            <div class="text-muted-foreground">
                "A set of beautifully designed components that you can customize, extend, and build on."
            </div>
        </div>
    }
}

#[component]
pub fn CSeparator2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <div class="flex h-5 items-center gap-4 text-sm">
                <div>"Blog"</div>
                <Separator orientation=Orientation::Vertical />
                <div>"Docs"</div>
                <Separator orientation=Orientation::Vertical />
                <div>"Source"</div>
            </div>
        </div>
    }
}

#[component]
pub fn CSeparator3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <div class="flex items-center gap-4 text-sm">
                <div class="flex flex-col gap-1">
                    <span class="font-medium">"Settings"</span>
                    <span class="text-muted-foreground text-xs">"Manage preferences"</span>
                </div>
                <Separator orientation=Orientation::Vertical class="h-8 [&]:self-auto!" />
                <div class="flex flex-col gap-1">
                    <span class="font-medium">"Account"</span>
                    <span class="text-muted-foreground text-xs">"Profile & security"</span>
                </div>
                <Separator orientation=Orientation::Vertical class="h-8 [&]:self-auto!" />
                <div class="flex flex-col gap-1">
                    <span class="font-medium">"Help"</span>
                    <span class="text-muted-foreground text-xs">"Support & docs"</span>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn CSeparator4() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col gap-2 text-sm">
            <dl class="flex items-center justify-between">
                <dt class="font-medium">"Item 1"</dt>
                <dd class="text-muted-foreground">"Value 1"</dd>
            </dl>
            <Separator />
            <dl class="flex items-center justify-between">
                <dt class="font-medium">"Item 2"</dt>
                <dd class="text-muted-foreground">"Value 2"</dd>
            </dl>
            <Separator />
            <dl class="flex items-center justify-between">
                <dt class="font-medium">"Item 3"</dt>
                <dd class="text-muted-foreground">"Value 3"</dd>
            </dl>
        </div>
    }
}

#[component]
pub fn CSeparator5() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col gap-6">
            <div class="relative">
                <Separator />
                <span class="bg-background text-muted-foreground absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 px-2 text-xs">
                    "or continue with"
                </span>
            </div>
        </div>
    }
}

#[component]
pub fn CSeparator6() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col gap-2 text-sm">
            <p class="font-medium">"Order Summary"</p>
            <Separator />
            <dl class="flex items-center justify-between">
                <dt class="text-muted-foreground">"Subtotal"</dt>
                <dd>"$49.00"</dd>
            </dl>
            <dl class="flex items-center justify-between">
                <dt class="text-muted-foreground">"Discount"</dt>
                <dd class="text-success">"-$5.00"</dd>
            </dl>
            <dl class="flex items-center justify-between">
                <dt class="text-muted-foreground">"Tax"</dt>
                <dd>"$3.52"</dd>
            </dl>
            <Separator />
            <dl class="flex items-center justify-between font-medium">
                <dt>"Total"</dt>
                <dd>"$47.52"</dd>
            </dl>
        </div>
    }
}
