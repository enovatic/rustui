// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/slider (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSlider1() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center justify-center">
            <Slider default_value=50.0 max=100.0 step=1.0 />
        </div>
    }
}

#[component]
pub fn CSlider2() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center justify-center">
            <Slider default_value=[50.0] max=100.0 step=1.0 disabled=true />
        </div>
    }
}

#[component]
pub fn CSlider3() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center justify-center">
            <Slider default_value=[10.0, 40.0, 80.0] max=100.0 step=10.0 />
        </div>
    }
}

#[component]
pub fn CSlider4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-12">
            <Slider default_value=[50.0] max=100.0 step=1.0 orientation=Orientation::Vertical class="h-40" />
            <Slider default_value=[25.0, 75.0] max=100.0 step=5.0 orientation=Orientation::Vertical class="h-40" />
        </div>
    }
}

#[component]
pub fn CSlider6() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center justify-center">
            <Slider default_value=[25.0, 75.0] max=100.0 step=5.0 />
        </div>
    }
}

#[component]
pub fn CSlider9() -> impl IntoView {
    view! {
        <div class="mx-auto grid w-full max-w-sm gap-4">
            <Label class="text-sm font-medium">"Storage"</Label>
            <Slider default_value=15.0 max=35.0 min=5.0 />
            <span aria-hidden="true" class="text-muted-foreground flex w-full items-center justify-between text-xs font-medium">
                <span>"5 GB"</span>
                <span>"20 GB"</span>
                <span>"35 GB"</span>
            </span>
        </div>
    }
}

#[component]
pub fn CSlider10() -> impl IntoView {
    view! {
        <div class="mx-auto grid w-full max-w-sm gap-4">
            <Label class="text-sm font-medium">"Duration (months)"</Label>
            <Slider default_value=5.0 max=12.0 />
            <span aria-hidden="true" class="text-muted-foreground flex w-full items-center justify-between gap-1 px-2.5 text-xs font-medium">
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"0"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"1"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"2"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"3"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"4"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"5"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"6"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"7"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"8"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"9"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"10"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px", "h-0.5") />
                    <span class=cn!("opacity-0")>"11"</span>
                </span>
                <span class="flex w-0 flex-col items-center justify-center gap-2">
                    <span class=cn!("bg-muted-foreground/70 h-1 w-px") />
                    <span class="">"12"</span>
                </span>
            </span>
        </div>
    }
}
