use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const ITEMS: [&str; 41] = [
    "feature",
    "fix",
    "bug",
    "docs",
    "internal",
    "mobile",
    "component: accordion",
    "component: alert dialog",
    "component: autocomplete",
    "component: avatar",
    "component: checkbox",
    "component: checkbox group",
    "component: collapsible",
    "component: combobox",
    "component: context menu",
    "component: dialog",
    "component: field",
    "component: fieldset",
    "component: filterable menu",
    "component: form",
    "component: input",
    "component: menu",
    "component: menubar",
    "component: meter",
    "component: navigation menu",
    "component: number field",
    "component: popover",
    "component: preview card",
    "component: progress",
    "component: radio",
    "component: scroll area",
    "component: select",
    "component: separator",
    "component: slider",
    "component: switch",
    "component: tabs",
    "component: toast",
    "component: toggle",
    "component: toggle group",
    "component: toolbar",
    "component: tooltip",
];

/// Raison du refus, s'il y en a une.
fn refusal(feature: &str) -> Option<&'static str> {
    match feature {
        "" => Some("Please select an item."),
        _ if !ITEMS.contains(&feature) => Some("Please select a valid item."),
        _ => None,
    }
}

#[component]
pub fn CAutocomplete12() -> impl IntoView {
    let (feature, error) = (RwSignal::new(String::new()), RwSignal::new(None::<&'static str>));
    let reset = move || {
        feature.set(String::new());
        error.set(None);
    };
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let chosen = feature.get_untracked();
        let reason = refusal(&chosen);
        error.set(reason);
        if reason.is_some() {
            return;
        }
        toast::success("Form submitted")
            .description_view(move || {
                let chosen = chosen.clone();
                view! {
                    <ShadcnAlert variant=ShadcnAlertVariant::Default>
                        <Icon icon=lucide::CIRCLE_ALERT_ICON />
                        <ShadcnAlertDescription>
                            "Your form has successfully submitted with feature: " {chosen}
                        </ShadcnAlertDescription>
                    </ShadcnAlert>
                }
            })
            .show();
        reset();
    };
    view! {
        <div class="w-full max-w-xs">
            <form on:submit=on_submit>
                <FieldGroup>
                    <FieldSet>
                        <FieldGroup>
                            <Field attr:data-invalid=move || error.get().map(|_| "true")>
                                <FieldLabel html_for="autocomplete-feature">"Select Feature"</FieldLabel>
                                <Autocomplete
                                    items=ITEMS
                                    value=feature
                                    on_value_change=move |text| feature.set(text)
                                >
                                    <AutocompleteInput
                                        id="autocomplete-feature"
                                        attr:placeholder="e.g. feature"
                                        attr:aria-invalid=move || error.get().is_some().to_string()
                                    />
                                    <AutocompleteContent>
                                        <AutocompleteEmpty>"No items found."</AutocompleteEmpty>
                                        <AutocompleteList>
                                            {ITEMS
                                                .into_iter()
                                                .map(|item| view! { <AutocompleteItem value=item>{item}</AutocompleteItem> })
                                                .collect_view()}
                                        </AutocompleteList>
                                    </AutocompleteContent>
                                </Autocomplete>
                                <FieldDescription>"Search and select a component feature."</FieldDescription>
                                {move || error.get().map(|reason| view! { <FieldError>{reason}</FieldError> })}
                            </Field>
                        </FieldGroup>
                    </FieldSet>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Button
                            variant=ButtonVariant::Outline
                            r#type="button"
                            on:click=move |_| reset()
                            class="flex-1"
                        >
                            "Cancel"
                        </Button>
                        <Button r#type="submit" class="flex-1">"Submit"</Button>
                    </Field>
                </FieldGroup>
            </form>
        </div>
    }
}
