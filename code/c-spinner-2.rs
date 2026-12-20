use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSpinner2() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <Button>
                <Spinner attr:data-icon="inline-start" />
                " Processing…"
            </Button>
            <Button variant=ButtonVariant::Outline disabled=true>
                <Spinner attr:data-icon="inline-start" />
                " Loading…"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon disabled=true attr:aria-label="Loading">
                <Spinner />
            </Button>
        </div>
    }
}
