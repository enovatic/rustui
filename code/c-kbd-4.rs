use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CKbd4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <InputGroup class="max-w-xs">
                <InputGroupInput attr:placeholder="Search…" />
                <InputGroupAddon>
                    <Kbd>"Space"</Kbd>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
