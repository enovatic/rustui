use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCard5() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs gap-2 pt-5">
            <CardHeader>
                <CardTitle>"Need a help in Claim?"</CardTitle>
            </CardHeader>
            <CardContent class="mb-2">
                <p>"Go to this step by step guideline process on how to certify for your weekly benefits:"</p>
            </CardContent>
            <CardFooter class="py-2">
                <Button variant=ButtonVariant::Link class="px-0">
                    "See our guideline"
                    <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </CardFooter>
        </Card>
    }
}
