use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSonner5() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-2">
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Quick notice").description("Disappears in 2 seconds.").duration(Duration::from_secs(2)).show(); }>
                "2s Duration"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Standard notice").description("Disappears in 5 seconds.").duration(Duration::from_secs(5)).show(); }>
                "5s Duration"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="w-full" on:click=move |_| { toast("Extended notice").description("Stays for 10 seconds.").duration(Duration::from_secs(10)).show(); }>
                "10s Duration"
            </Button>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline class="col-span-3 w-full" on:click=move |_| { toast("Persistent notice").description("This toast stays until dismissed.").persistent().close_button(true).show(); }>
                "Persistent"
            </Button>
        </div>
    }
}
