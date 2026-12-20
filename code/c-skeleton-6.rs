use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSkeleton6() -> impl IntoView {
    view! {
        <div class="mx-auto grid w-full max-w-lg grid-cols-3 gap-4">
            <Card>
                <CardHeader class="pb-2">
                    <Skeleton class="h-3 w-16" />
                </CardHeader>
                <CardContent class="space-y-2">
                    <Skeleton class="h-7 w-24" />
                    <Skeleton class="h-3 w-20" />
                </CardContent>
            </Card>
            <Card>
                <CardHeader class="pb-2">
                    <Skeleton class="h-3 w-16" />
                </CardHeader>
                <CardContent class="space-y-2">
                    <Skeleton class="h-7 w-24" />
                    <Skeleton class="h-3 w-20" />
                </CardContent>
            </Card>
            <Card>
                <CardHeader class="pb-2">
                    <Skeleton class="h-3 w-16" />
                </CardHeader>
                <CardContent class="space-y-2">
                    <Skeleton class="h-7 w-24" />
                    <Skeleton class="h-3 w-20" />
                </CardContent>
            </Card>
        </div>
    }
}
