use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCollapsible5() -> impl IntoView {
    let is_open = RwSignal::new(false);
    view! {
        <div class="h-54 w-full max-w-xs">
            <Card size=CardSize::Sm>
                <CardHeader>
                    <CardTitle>"Unit Pricing"</CardTitle>
                </CardHeader>
                <CardContent>
                    <Collapsible open=is_open on_open_change=move |next| is_open.set(next) class="flex flex-col">
                        <div class="flex items-end gap-2">
                            <Field class="flex-1">
                                <FieldLabel class="sr-only">"Base Price"</FieldLabel>
                                <InputGroup>
                                    <InputGroupInput r#type="number" attr:placeholder="0.00" attr:value="19.00" />
                                    <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                        <InputGroupText>"$"</InputGroupText>
                                    </InputGroupAddon>
                                </InputGroup>
                            </Field>
                            <CollapsibleTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).with_class("shrink-0")>
                                <Icon icon=lucide::SETTINGS2_ICON decorative=false attr:aria-hidden="true" class="size-3.5" />
                            </CollapsibleTrigger>
                        </div>
                        <CollapsibleContent class="-mx-1 -mb-1 h-(--collapsible-panel-height) overflow-hidden px-1 pb-1 transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                            <FieldGroup class="gap-2 pt-3">
                                <Field>
                                    <FieldLabel>"Tax Rate (%)"</FieldLabel>
                                    <InputGroup>
                                        <InputGroupInput r#type="number" attr:placeholder="0" attr:value="15" />
                                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                            <InputGroupText>"%"</InputGroupText>
                                        </InputGroupAddon>
                                    </InputGroup>
                                </Field>
                                <Field>
                                    <FieldLabel>"Discount (%)"</FieldLabel>
                                    <InputGroup>
                                        <InputGroupInput r#type="number" attr:placeholder="0" attr:value="0" />
                                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                            <InputGroupText>"%"</InputGroupText>
                                        </InputGroupAddon>
                                    </InputGroup>
                                </Field>
                            </FieldGroup>
                        </CollapsibleContent>
                    </Collapsible>
                </CardContent>
            </Card>
        </div>
    }
}
