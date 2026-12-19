use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Idle,
    Loading,
    Success,
}

#[component]
pub fn CButton44() -> impl IntoView {
    let status = RwSignal::new(Status::Idle);
    let is_loading = move || status.get() == Status::Loading;
    let on_save = move |_| {
        if status.get_untracked() != Status::Idle {
            return;
        }
        status.set(Status::Loading);
        set_timeout(move || status.set(Status::Success), Duration::from_millis(900));
    };
    Effect::new(move |_| {
        if status.get() == Status::Success
            && let Ok(timer) = set_timeout_with_handle(move || status.set(Status::Idle), Duration::from_secs(2))
        {
            on_cleanup(move || timer.clear());
        }
    });
    let label = move || match status.get() {
        Status::Loading => view! {
            <Spinner attr:aria-hidden="true" />
            "Saving…"
        }
        .into_any(),
        Status::Success => view! {
            <Icon icon=lucide::CHECK_ICON />
            "Saved"
        }
        .into_any(),
        Status::Idle => "Save changes".into_any(),
    };
    view! {
        <Button
            on:click=on_save
            disabled=Signal::derive(is_loading)
            attr:aria-busy=move || is_loading().to_string()
            attr:aria-live="polite"
            class="min-w-32"
        >
            {label}
        </Button>
    }
}
