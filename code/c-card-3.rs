use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCard3() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs gap-0 p-0">
            <CardHeader class="flex items-center justify-between px-4 py-2">
                <CardTitle>"Header"</CardTitle>
                <CardAction>
                    <Button variant=ButtonVariant::Outline class="w-full">"Action"</Button>
                </CardAction>
            </CardHeader>
            <CardContent class="border-y px-4 py-3">
                <p>
                    "The footer has a border-t class applied, creating a visual separation between the content and footer sections."
                </p>
            </CardContent>
            <CardFooter class="border-none px-4 py-3">
                <Button variant=ButtonVariant::Outline class="w-full">"Action"</Button>
            </CardFooter>
        </Card>
    }
}
