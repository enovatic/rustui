use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCollapsible2() -> impl IntoView {
    view! {
        <div class="h-40 w-full max-w-xs">
            <Collapsible class="flex flex-col gap-2" default_open=true>
                <CollapsibleTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("bg-background! w-full justify-start")>
                    <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" class="size-4 group-aria-expanded/button:rotate-90" />
                    <span class="sr-only">"Toggle notification settings"</span>
                    "Notification settings"
                </CollapsibleTrigger>
                <CollapsibleContent>
                    <Card class="p-0">
                        <FieldGroup class="gap-0 divide-y">
                            <Field>
                                <FieldLabel class="px-3 py-2">
                                    <Checkbox default_checked=true />
                                    <FieldTitle>"Push notifications"</FieldTitle>
                                </FieldLabel>
                            </Field>
                            <Field>
                                <FieldLabel class="px-3 py-2">
                                    <Checkbox default_checked=false />
                                    <FieldTitle>"Email notifications"</FieldTitle>
                                </FieldLabel>
                            </Field>
                            <Field>
                                <FieldLabel class="px-3 py-2">
                                    <Checkbox default_checked=false />
                                    <FieldTitle>"SMS notifications"</FieldTitle>
                                </FieldLabel>
                            </Field>
                        </FieldGroup>
                    </Card>
                </CollapsibleContent>
            </Collapsible>
        </div>
    }
}
