use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSwitch14() -> impl IntoView {
    view! {
        <FieldGroup class="grid w-full max-w-md grid-cols-2 gap-4">
            <FieldLabel html_for="feat-analytics" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle class="flex items-start gap-2">
                            <div class="bg-background border-border flex shrink-0 items-center justify-center rounded-md border p-1.5 shadow-xs shadow-black/5">
                                <Icon icon=lucide::BAR_CHART3_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                            </div>
                            <div class="flex flex-col items-start gap-0.5">
                                <span class="text-sm font-semibold">"Analytics"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Track page views and user interactions"
                                </span>
                            </div>
                        </FieldTitle>
                    </FieldContent>
                    <Switch id="feat-analytics" default_checked=true size=SwitchSize::Sm />
                </Field>
            </FieldLabel>
            <FieldLabel html_for="feat-logging" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle class="flex items-start gap-2">
                            <div class="bg-background border-border flex shrink-0 items-center justify-center rounded-md border p-1.5 shadow-xs shadow-black/5">
                                <Icon icon=lucide::BUG_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                            </div>
                            <div class="flex flex-col items-start gap-0.5">
                                <span class="text-sm font-semibold">"Error Logging"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Capture and report runtime errors"
                                </span>
                            </div>
                        </FieldTitle>
                    </FieldContent>
                    <Switch id="feat-logging" default_checked=true size=SwitchSize::Sm />
                </Field>
            </FieldLabel>
            <FieldLabel html_for="feat-cdn" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle class="flex items-start gap-2">
                            <div class="bg-background border-border flex shrink-0 items-center justify-center rounded-md border p-1.5 shadow-xs shadow-black/5">
                                <Icon icon=lucide::GLOBE_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                            </div>
                            <div class="flex flex-col items-start gap-0.5">
                                <span class="text-sm font-semibold">"CDN Caching"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Serve static assets from edge network"
                                </span>
                            </div>
                        </FieldTitle>
                    </FieldContent>
                    <Switch id="feat-cdn" default_checked=false size=SwitchSize::Sm />
                </Field>
            </FieldLabel>
            <FieldLabel html_for="feat-backup" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle class="flex items-start gap-2">
                            <div class="bg-background border-border flex shrink-0 items-center justify-center rounded-md border p-1.5 shadow-xs shadow-black/5">
                                <Icon icon=lucide::DATABASE_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                            </div>
                            <div class="flex flex-col items-start gap-0.5">
                                <span class="text-sm font-semibold">"Auto Backup"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Daily snapshots of your database"
                                </span>
                            </div>
                        </FieldTitle>
                    </FieldContent>
                    <Switch id="feat-backup" default_checked=false size=SwitchSize::Sm />
                </Field>
            </FieldLabel>
        </FieldGroup>
    }
}
