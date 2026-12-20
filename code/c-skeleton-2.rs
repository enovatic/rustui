use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSkeleton2() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardHeader class="gap-2">
                <Skeleton class="h-4 w-2/3" />
                <Skeleton class="h-4 w-1/2" />
            </CardHeader>
            <CardContent>
                <Skeleton class="aspect-video w-full rounded-md" />
            </CardContent>
        </Card>
    }
}
