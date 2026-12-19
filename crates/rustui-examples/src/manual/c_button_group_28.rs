use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CButtonGroup28() -> impl IntoView {
    let volume = RwSignal::new(50);
    let is_muted = RwSignal::new(false);
    let on_decrease = move |_| {
        volume.update(|volume| *volume = (*volume - 5).max(0));
        if volume.get_untracked() == 0 {
            is_muted.set(true);
        }
    };
    let on_increase = move |_| {
        volume.update(|volume| *volume = (*volume + 5).min(100));
        is_muted.set(false);
    };
    let label = move || if is_muted.get() { "Muted".to_string() } else { format!("{}%", volume.get()) };
    view! {
        <ButtonGroup>
            <Button
                on:click=on_decrease
                size=ButtonSize::Sm
                variant=ButtonVariant::Outline
                attr:aria-label="Decrease Volume"
            >
                <Icon icon=lucide::MINUS_ICON />
            </Button>
            <Button
                on:click=move |_| is_muted.update(|is_muted| *is_muted = !*is_muted)
                size=ButtonSize::Sm
                variant=ButtonVariant::Outline
                class="min-w-20"
            >
                {label}
            </Button>
            <Button
                on:click=on_increase
                size=ButtonSize::Sm
                variant=ButtonVariant::Outline
                attr:aria-label="Increase Volume"
            >
                <Icon icon=lucide::PLUS_ICON />
            </Button>
        </ButtonGroup>
    }
}
