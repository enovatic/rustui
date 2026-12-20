use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const ORDER: [(&str, &str); 5] = [
    ("Order Number", "GBD99763JS"),
    ("Order Date", "7 September 2024"),
    ("Event Name", "Groove Beats Day Fest"),
    ("Event Date", "20/09/2024"),
    ("Register Date", "20/09/2024 | 09 PM"),
];

#[component]
pub fn CAlertDialog10() -> impl IntoView {
    let line = |(label, value)| {
        view! {
            <div class="flex items-center justify-between text-sm">
                <span class="text-muted-foreground font-medium">{label}</span>
                <span class="text-foreground font-semibold">{value}</span>
            </div>
        }
    };
    view! {
        <AlertDialog>
            <AlertDialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                "View Confirmation"
            </AlertDialogTrigger>
            <AlertDialogContent class="gap-8 p-8 sm:max-w-sm">
                <div class="mx-auto flex flex-col items-center justify-center gap-2">
                    <AlertDialogMedia class="bg-info/10 text-info dark:bg-info/20 size-16 rounded-full">
                        <Icon icon=lucide::CHECK_ICON class="size-5" />
                    </AlertDialogMedia>
                    <AlertDialogTitle class="text-center">"Success! Your e-ticket is registered."</AlertDialogTitle>
                    <AlertDialogDescription class="max-w-xs text-center">
                        "Please check your email for confirmation and further instructions about the event."
                    </AlertDialogDescription>
                </div>
                <div class="bg-muted/60 grid gap-4 rounded-xl p-4">{ORDER.map(line).collect_view()}</div>
                // The footer cancels the default padding of the content: with `p-8`, it has to be widened to match.
                <AlertDialogFooter class="-mx-8 -mb-8 px-8">
                    <AlertDialogCancel size=ButtonSize::Lg variant=ButtonVariant::Default class="w-full sm:w-full">
                        "Back to Home"
                    </AlertDialogCancel>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
