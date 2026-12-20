use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSpinner6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-3">
            <Button disabled=true>
                <Spinner />
                "Saving..."
            </Button>
            <Button variant=ButtonVariant::Outline disabled=true>
                <Spinner />
                "Loading"
            </Button>
            <Button variant=ButtonVariant::Secondary disabled=true>
                <Spinner />
                "Processing"
            </Button>
        </div>
    }
}
