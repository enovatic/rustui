use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButtonGroup25() -> impl IntoView {
    let rating = RwSignal::new(None::<i32>);
    view! {
        <div class="space-y-3">
            <p class="text-sm font-medium">"How likely are you to recommend us?"</p>
            <ButtonGroup>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(1)) class=Signal::derive(move || cn!(if rating.get() == Some(1) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "1"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(2)) class=Signal::derive(move || cn!(if rating.get() == Some(2) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "2"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(3)) class=Signal::derive(move || cn!(if rating.get() == Some(3) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "3"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(4)) class=Signal::derive(move || cn!(if rating.get() == Some(4) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "4"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(5)) class=Signal::derive(move || cn!(if rating.get() == Some(5) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "5"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(6)) class=Signal::derive(move || cn!(if rating.get() == Some(6) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "6"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(7)) class=Signal::derive(move || cn!(if rating.get() == Some(7) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "7"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(8)) class=Signal::derive(move || cn!(if rating.get() == Some(8) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "8"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(9)) class=Signal::derive(move || cn!(if rating.get() == Some(9) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "9"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(10)) class=Signal::derive(move || cn!(if rating.get() == Some(10) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "10"
                </Button>
            </ButtonGroup>
            <div class="text-muted-foreground flex justify-between text-xs">
                <span>"Not likely"</span>
                <span>"Very likely"</span>
            </div>
        </div>
    }
}
