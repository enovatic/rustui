use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCard4() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardHeader class="border-b">
                <CardTitle>"Header with Border"</CardTitle>
            </CardHeader>
            <CardContent>
                <p>
                    "The footer has a border-t class applied, creating a visual separation between the content and footer sections."
                </p>
            </CardContent>
            <CardFooter class="border-t">
                <Button variant=ButtonVariant::Outline class="w-full">"Action"</Button>
            </CardFooter>
        </Card>
    }
}
