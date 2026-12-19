// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/skeleton (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSkeleton1() -> impl IntoView {
    view! {
        <div class="flex items-center gap-4">
            <Skeleton class="h-12 w-12 rounded-full" />
            <div class="space-y-2">
                <Skeleton class="h-4 w-[200px]" />
                <Skeleton class="h-4 w-[140px]" />
            </div>
        </div>
    }
}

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

#[component]
pub fn CSkeleton3() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-3/4" />
                <div class="mt-4 flex flex-col gap-2">
                    <Skeleton class="h-4 w-full" />
                    <Skeleton class="h-4 w-5/6" />
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn CSkeleton4() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <div class="flex flex-col gap-6">
                <div class="flex flex-col gap-2">
                    <Skeleton class="h-4 w-20" />
                    <Skeleton class="h-10 w-full" />
                </div>
                <div class="flex flex-col gap-2">
                    <Skeleton class="h-4 w-24" />
                    <Skeleton class="h-10 w-full" />
                </div>
                <Skeleton class="h-10 w-28" />
            </div>
        </div>
    }
}

#[component]
pub fn CSkeleton5() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col gap-4">
            <div class="flex gap-4 border-b pb-2">
                <Skeleton class="h-4 flex-1" />
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-4 w-20" />
            </div>
            <div class="flex gap-4">
                <Skeleton class="h-4 flex-1" />
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-4 w-20" />
            </div>
            <div class="flex gap-4">
                <Skeleton class="h-4 flex-1" />
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-4 w-20" />
            </div>
            <div class="flex gap-4">
                <Skeleton class="h-4 flex-1" />
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-4 w-20" />
            </div>
            <div class="flex gap-4">
                <Skeleton class="h-4 flex-1" />
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-4 w-20" />
            </div>
        </div>
    }
}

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

#[component]
pub fn CSkeleton7() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <div class="flex flex-col">
                <div class="flex items-center justify-between pb-4">
                    <Skeleton class="h-5 w-28" />
                    <Skeleton class="h-8 w-20 rounded-md" />
                </div>
                <Separator class="opacity-60" />
                <div class="border-border/60 flex items-center gap-3 border-b py-3 last:border-b-0">
                    <Skeleton class="size-9 shrink-0 rounded-full" />
                    <div class="flex flex-1 flex-col gap-1.5">
                        <Skeleton class="h-3.5 w-32" />
                        <Skeleton class="h-3 w-48" />
                    </div>
                    <Skeleton class="h-7 w-16 rounded-md" />
                </div>
                <div class="border-border/60 flex items-center gap-3 border-b py-3 last:border-b-0">
                    <Skeleton class="size-9 shrink-0 rounded-full" />
                    <div class="flex flex-1 flex-col gap-1.5">
                        <Skeleton class="h-3.5 w-32" />
                        <Skeleton class="h-3 w-48" />
                    </div>
                    <Skeleton class="h-7 w-16 rounded-md" />
                </div>
                <div class="border-border/60 flex items-center gap-3 border-b py-3 last:border-b-0">
                    <Skeleton class="size-9 shrink-0 rounded-full" />
                    <div class="flex flex-1 flex-col gap-1.5">
                        <Skeleton class="h-3.5 w-32" />
                        <Skeleton class="h-3 w-48" />
                    </div>
                    <Skeleton class="h-7 w-16 rounded-md" />
                </div>
            </div>
        </div>
    }
}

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

#[component]
pub fn CSkeleton10() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardContent>
                <div class="flex items-start gap-2.5">
                    <Skeleton class="size-8 shrink-0 rounded-full" />
                    <div class="flex flex-col gap-1">
                        <Skeleton class="h-3 w-16" />
                        <Skeleton class="h-16 w-48 rounded-lg rounded-tl-none" />
                        <Skeleton class="h-2.5 w-12" />
                    </div>
                </div>
                <div class="flex items-start justify-end gap-2.5">
                    <div class="flex flex-col items-end gap-1">
                        <Skeleton class="h-10 w-40 rounded-lg rounded-tr-none" />
                        <Skeleton class="h-2.5 w-12" />
                    </div>
                </div>
                <div class="flex items-start gap-2.5">
                    <Skeleton class="size-8 shrink-0 rounded-full" />
                    <div class="flex flex-col gap-1">
                        <Skeleton class="h-3 w-20" />
                        <Skeleton class="h-24 w-56 rounded-lg rounded-tl-none" />
                        <Skeleton class="h-2.5 w-12" />
                    </div>
                </div>
                <div class="flex items-center gap-2 pt-2">
                    <Skeleton class="h-9 flex-1 rounded-md" />
                    <Skeleton class="h-9 w-9 rounded-md" />
                </div>
            </CardContent>
        </Card>
    }
}
