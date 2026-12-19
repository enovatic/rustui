// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/spinner (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSpinner1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-6">
            <Spinner />
        </div>
    }
}

#[component]
pub fn CSpinner2() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <Button>
                <Spinner attr:data-icon="inline-start" />
                " Processing…"
            </Button>
            <Button variant=ButtonVariant::Outline disabled=true>
                <Spinner attr:data-icon="inline-start" />
                " Loading…"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon disabled=true attr:aria-label="Loading">
                <Spinner />
            </Button>
        </div>
    }
}

#[component]
pub fn CSpinner3() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-4">
            <Badge>
                <Spinner attr:data-icon="inline-start" />
                "Updating"
            </Badge>
            <Badge variant=BadgeVariant::Secondary>
                <Spinner attr:data-icon="inline-start" />
                "Syncing"
            </Badge>
            <Badge variant=BadgeVariant::Outline>
                <Spinner attr:data-icon="inline-start" />
                "Loading"
            </Badge>
            <Badge variant=BadgeVariant::DestructiveLight>
                <Spinner attr:data-icon="inline-start" />
                "Updating"
            </Badge>
            <Badge variant=BadgeVariant::SuccessLight>
                <Spinner attr:data-icon="inline-start" />
                "Syncing"
            </Badge>
            <Badge variant=BadgeVariant::InfoLight>
                <Spinner attr:data-icon="inline-start" />
                "Loading"
            </Badge>
        </div>
    }
}

#[component]
pub fn CSpinner4() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="search-loading">"Searching"</FieldLabel>
            <InputGroup attr:id="search-loading">
                <InputGroupInput attr:placeholder="Search records…" />
                <InputGroupAddon>
                    <Spinner class="size-4" />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}

#[component]
pub fn CSpinner5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty class="min-h-[300px] w-full max-w-md">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Spinner class="size-4" />
                    </EmptyMedia>
                    <EmptyTitle>"Loading projects"</EmptyTitle>
                    <EmptyDescription>
                        "Please wait while we fetch your project data. This should only take a moment."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button variant=ButtonVariant::Outline disabled=true>"Cancel"</Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}

#[component]
pub fn CSpinner6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-3">
            <Button disabled=true>
                <Spinner />
                "Saving..."
            </Button>
            <Button variant=ButtonVariant::Outline disabled=true>
                <Spinner />
                "Loading"
            </Button>
            <Button variant=ButtonVariant::Secondary disabled=true>
                <Spinner />
                "Processing"
            </Button>
        </div>
    }
}

#[component]
pub fn CSpinner7() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs overflow-hidden">
            <Card>
                <CardHeader>
                    <CardTitle>"Monthly Report"</CardTitle>
                    <CardDescription>"Revenue and growth metrics."</CardDescription>
                </CardHeader>
                <CardContent class="space-y-3">
                    <div class="flex items-center justify-between text-sm">
                        <span class="text-muted-foreground">"Revenue"</span>
                        <span class="font-medium">"$12,450"</span>
                    </div>
                    <div class="flex items-center justify-between text-sm">
                        <span class="text-muted-foreground">"Growth"</span>
                        <span class="font-medium">"+18.2%"</span>
                    </div>
                    <div class="flex items-center justify-between text-sm">
                        <span class="text-muted-foreground">"Users"</span>
                        <span class="font-medium">"1,248"</span>
                    </div>
                </CardContent>
            </Card>
            <Card class="bg-background/80 absolute inset-0 z-10 backdrop-blur-xs">
                <CardContent class="flex grow flex-col items-center justify-center gap-2">
                    <Spinner class="size-5 opacity-60" />
                    <span class="text-muted-foreground text-sm">"Refreshing data..."</span>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
pub fn CSpinner8() -> impl IntoView {
    view! {
        <Card class="min-h-[200px] w-full max-w-xs">
            <CardContent class="flex grow flex-col items-center justify-center gap-4">
                <Spinner class="size-4 opacity-50" />
                <div class="flex flex-col items-center gap-1">
                    <p class="text-sm font-medium">"Setting up your workspace"</p>
                    <p class="text-muted-foreground text-xs">"This may take a few seconds..."</p>
                </div>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn CSpinner9() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col gap-3">
            <div class="flex items-center gap-2">
                <Spinner class="size-3.5" />
                <span class="text-muted-foreground text-sm">"Checking availability..."</span>
            </div>
            <div class="flex items-center gap-2">
                <Spinner class="text-success size-3.5" />
                <span class="text-sm">
                    <span class="text-success font-medium">"Connected"</span>
                    <span class="text-muted-foreground">" — syncing data"</span>
                </span>
            </div>
            <div class="flex items-center gap-2">
                <Spinner class="text-warning size-3.5" />
                <span class="text-sm">
                    <span class="text-warning font-medium">"Reconnecting"</span>
                    <span class="text-muted-foreground">" — attempt 3 of 5"</span>
                </span>
            </div>
        </div>
    }
}

#[component]
pub fn CSpinner10() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-1.5">
            <span class="bg-primary size-2 animate-bounce rounded-full [animation-delay:-0.3s]" />
            <span class="bg-primary size-2 animate-bounce rounded-full [animation-delay:-0.15s]" />
            <span class="bg-primary size-2 animate-bounce rounded-full" />
        </div>
    }
}

#[component]
pub fn CSpinner11() -> impl IntoView {
    view! {
        <Card class="relative w-full max-w-xs">
            <CardContent class="space-y-3 p-4">
                <h3 class="text-sm font-semibold">"Dashboard Overview"</h3>
                <p class="text-muted-foreground text-sm">
                    "Monthly revenue and user statistics for the current period."
                </p>
                <div class="grid grid-cols-2 gap-4">
                    <div class="rounded-md border p-3">
                        <p class="text-muted-foreground text-xs">"Revenue"</p>
                        <p class="text-lg font-bold">"$12,450"</p>
                    </div>
                    <div class="rounded-md border p-3">
                        <p class="text-muted-foreground text-xs">"Users"</p>
                        <p class="text-lg font-bold">"1,234"</p>
                    </div>
                </div>
            </CardContent>
            <Card class="bg-background/80 absolute inset-0 z-10 flex items-center justify-center backdrop-blur-xs">
                <CardContent class="flex grow flex-col items-center justify-center gap-2">
                    <Spinner class="size-4 opacity-60" />
                </CardContent>
            </Card>
        </Card>
    }
}

#[component]
pub fn CSpinner12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-4">
            <Spinner class="size-4 text-blue-500" />
            <Spinner class="size-4 text-green-500" />
            <Spinner class="size-4 text-red-500" />
            <Spinner class="size-4 text-yellow-500" />
            <Spinner class="size-4 text-purple-500" />
        </div>
    }
}
