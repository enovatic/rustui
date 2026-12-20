use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSkeleton8() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardHeader>
                <Skeleton class="aspect-video w-full" />
            </CardHeader>
            <CardContent class="space-y-2">
                <Skeleton class="h-4 w-3/4" />
                <Skeleton class="h-3 w-full" />
                <Skeleton class="h-3 w-2/3" />
            </CardContent>
            <CardFooter class="flex justify-between">
                <Skeleton class="h-8 w-20 rounded-md" />
                <Skeleton class="h-8 w-8 rounded-md" />
            </CardFooter>
        </Card>
    }
}
