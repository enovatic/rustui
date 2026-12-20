use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton52() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline class="group/button h-auto justify-start gap-3 px-4 py-3 text-left">
            <div class="bg-muted text-accent-foreground group-hover/button:bg-background rounded-md flex size-10 items-center justify-center">
                <Icon icon=lucide::CREDIT_CARD_ICON decorative=false attr:aria-hidden="true" class="size-5" />
            </div>
            <div class="flex flex-col gap-0.5">
                <span>"Credit Card"</span>
                <span class="text-muted-foreground text-xs font-normal">
                    "Pay securely with your Visa or Mastercard"
                </span>
            </div>
        </Button>
    }
}
