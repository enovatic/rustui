use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSonner14() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=move |_| { toast::custom(|_| view! {
                        <div class="bg-invert text-invert-foreground rounded-md flex w-[356px] flex-col gap-3 border border-transparent p-4 shadow-lg">
                            <div class="flex items-start gap-3">
                                <div class="flex size-6 shrink-0 items-center justify-center rounded-full bg-red-500 text-white">
                                    <Icon icon=lucide::XICON class="size-3.5" />
                                </div>
                                <div class="flex flex-1 flex-col gap-1">
                                    <p class="text-sm font-semibold">"Build Failed"</p>
                                    <p class="text-invert-foreground/70 text-sm">
                                        "Compilation error in 2 files. Fix errors before deploying."
                                    </p>
                                </div>
                            </div>
                            <Separator class="bg-border/10" />
                            <div class="text-invert-foreground/60 space-y-1 font-mono text-xs">
                                <p>"src/api/auth.ts:42 — TypeError: undefined is not a function"</p>
                                <p>"src/utils/parse.ts:18 — SyntaxError: Unexpected token"</p>
                            </div>
                            <div class="flex gap-2">
                                <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="bg-background/10 border-border/10 text-invert-foreground flex-1" on:click=move |_| toast::dismiss()>
                                    "View Logs"
                                </Button>
                                <Button size=ButtonSize::Xs class="flex-1 border-red-800 bg-red-500 text-white hover:border-red-900 hover:bg-red-600" on:click=move |_| toast::dismiss()>
                                    "Retry Build"
                                </Button>
                            </div>
                        </div>
                }).show(); } variant=ButtonVariant::Outline class="w-fit">
                "Invert Error Toast"
            </Button>
        </div>
    }
}
