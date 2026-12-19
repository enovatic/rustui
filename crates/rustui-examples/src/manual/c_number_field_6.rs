use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const DEFAULT_AMOUNT: Option<f64> = Some(5.0);

/// Montant accepté, ou raison du refus.
fn validate(amount: Option<f64>) -> Result<f64, &'static str> {
    match amount {
        None => Err("Amount must be a number."),
        Some(amount) if amount < 10.0 => Err("Amount must be at least 10."),
        Some(amount) if amount > 100.0 => Err("Amount must be at most 100."),
        Some(amount) => Ok(amount),
    }
}

#[component]
pub fn CNumberField6() -> impl IntoView {
    let amount = RwSignal::new(DEFAULT_AMOUNT);
    let error = RwSignal::new(None::<&'static str>);
    let is_invalid = move || error.get().is_some().to_string();
    let reset = move || {
        amount.set(DEFAULT_AMOUNT);
        error.set(None);
    };
    let on_change = move |next| {
        amount.set(next);
        error.set(validate(next).err());
    };
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        match validate(amount.get_untracked()) {
            Ok(amount) => {
                toast::success("Form submitted")
                    .description_view(move || {
                        view! {
                            <ShadcnAlert variant=ShadcnAlertVariant::Default>
                                <Icon icon=lucide::CIRCLE_ALERT_ICON />
                                <ShadcnAlertDescription>
                                    "Your form has successfully submitted with amount: " {amount}
                                </ShadcnAlertDescription>
                            </ShadcnAlert>
                        }
                    })
                    .show();
                reset();
            }
            Err(reason) => error.set(Some(reason)),
        }
    };
    view! {
        <div class="w-full max-w-68">
            <form on:submit=on_submit>
                <FieldGroup>
                    <FieldSet>
                        <FieldGroup>
                            <Field attr:data-invalid=is_invalid>
                                <FieldLabel html_for="number-field-amount">"Amount"</FieldLabel>
                                <NumberField
                                    id="number-field-amount"
                                    value=amount
                                    on_value_change=on_change
                                    min=0.0
                                    max=100.0
                                >
                                    <NumberFieldGroup attr:aria-invalid=is_invalid>
                                        <NumberFieldDecrement />
                                        <NumberFieldInput />
                                        <NumberFieldIncrement />
                                    </NumberFieldGroup>
                                </NumberField>
                                <FieldDescription>"Enter an amount between 10 and 100."</FieldDescription>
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
                        <Button r#type="submit" class="flex-1">
                            "Submit"
                        </Button>
                    </Field>
                </FieldGroup>
            </form>
        </div>
    }
}
