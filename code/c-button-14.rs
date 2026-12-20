use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton14() -> impl IntoView {
    view! {
        <Button>
            <Icon icon=lucide::CLOUD_DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
            "Download"
        </Button>
    }
}
