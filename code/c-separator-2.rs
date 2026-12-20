use leptos::prelude::*;
use rustui::*;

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
