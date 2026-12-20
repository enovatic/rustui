use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile8() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-3">
            <IconTile attr:aria-hidden="true" class="border-primary/10 bg-primary/10 text-primary dark:border-primary/25 dark:bg-primary/15">
                <Icon icon=lucide::STAR_ICON />
            </IconTile>
            <IconTile attr:aria-hidden="true" class="border-success/15 bg-success/10 text-success-foreground dark:border-success/25 dark:bg-success/15 dark:text-success">
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
            </IconTile>
            <IconTile attr:aria-hidden="true" class="border-warning/15 bg-warning/10 text-warning-foreground dark:border-warning/25 dark:bg-warning/15 dark:text-warning">
                <Icon icon=lucide::CLOCK_ICON />
            </IconTile>
            <IconTile attr:aria-hidden="true" class="border-destructive/15 bg-destructive/10 text-destructive-foreground dark:border-destructive/25 dark:bg-destructive/15 dark:text-destructive">
                <Icon icon=lucide::CIRCLE_ALERT_ICON />
            </IconTile>
        </div>
    }
}
