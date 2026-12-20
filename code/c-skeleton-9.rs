use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSkeleton9() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs space-y-6">
            <Card>
                <CardHeader class="items-center gap-3">
                    <Skeleton class="size-20 rounded-full" />
                    <Skeleton class="h-5 w-32" />
                    <Skeleton class="h-3 w-48" />
                </CardHeader>
                <CardContent class="flex justify-center gap-8">
                    <div class="flex flex-col items-center gap-1">
                        <Skeleton class="h-5 w-10" />
                        <Skeleton class="h-3 w-14" />
                    </div>
                    <div class="flex flex-col items-center gap-1">
                        <Skeleton class="h-5 w-10" />
                        <Skeleton class="h-3 w-14" />
                    </div>
                    <div class="flex flex-col items-center gap-1">
                        <Skeleton class="h-5 w-10" />
                        <Skeleton class="h-3 w-14" />
                    </div>
                </CardContent>
            </Card>
            <Card>
                <CardContent class="space-y-4 pt-4">
                    <Skeleton class="h-4 w-24" />
                    <Separator />
                    <div class="flex items-center justify-between">
                        <Skeleton class="h-3 w-20" />
                        <Skeleton class="h-3 w-32" />
                    </div>
                    <div class="flex items-center justify-between">
                        <Skeleton class="h-3 w-20" />
                        <Skeleton class="h-3 w-32" />
                    </div>
                    <div class="flex items-center justify-between">
                        <Skeleton class="h-3 w-20" />
                        <Skeleton class="h-3 w-32" />
                    </div>
                    <div class="flex items-center justify-between">
                        <Skeleton class="h-3 w-20" />
                        <Skeleton class="h-3 w-32" />
                    </div>
                </CardContent>
            </Card>
        </div>
    }
}
