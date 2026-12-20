use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle7() -> impl IntoView {
    let pressed = RwSignal::new(false);
    view! {
        <div class="flex items-center justify-center">
            <Toggle attr:aria-label="Toggle notifications" pressed=pressed on_pressed_change=move |next| pressed.set(next)>
                <div class="relative">
                    <Icon icon=lucide::BELL_ICON />
                    {move || (!pressed.get()).then(|| view! {
                            <Badge variant=BadgeVariant::Destructive size=BadgeSize::Xs class="absolute -top-2 -right-2 rounded-full!">
                                "3"
                            </Badge>
                    })}
                </div>
            </Toggle>
        </div>
    }
}
