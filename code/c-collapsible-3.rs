use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCollapsible3() -> impl IntoView {
    view! {
        <div class="h-40 w-full max-w-xs">
            <Card class="py-3">
                <CardContent class="px-3">
                    <Collapsible>
                        <CollapsibleTrigger class="flex w-full cursor-pointer items-center justify-between text-sm">
                            <span>"How do I reset my password?"</span>
                            <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-4 shrink-0 transition-transform in-aria-expanded:rotate-180" />
                        </CollapsibleTrigger>
                        <CollapsibleContent class="h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                            <div class="text-muted-foreground pt-3 text-sm">
                                r#"You can reset your password by clicking the "Forgot Password" link on the login page. We'll send you an email with instructions to create a new password."#
                            </div>
                        </CollapsibleContent>
                    </Collapsible>
                </CardContent>
            </Card>
        </div>
    }
}
