use leptos::prelude::*;
use rustui::*;

const MONTHLY_PRICE: f64 = 9.0;

#[component]
pub fn Seats() -> impl IntoView {
    let seats = RwSignal::new(Some(12.0));
    let yearly = RwSignal::new(true);
    let total = move || {
        let months = if yearly.get() { 10.0 } else { 12.0 };
        let price = seats.get().unwrap_or(1.0) * MONTHLY_PRICE * months;
        let euros = NumberFormat { maximum_fraction_digits: Some(0), ..NumberFormat::currency("EUR") };
        format!("Payer {} par an", euros.format(price, "fr"))
    };
    view! {
        <FieldGroup>
            <Field>
                <FieldLabel html_for="seats">"Places"</FieldLabel>
                <NumberField
                    id="seats"
                    value=seats
                    min=1.0
                    max=200.0
                    on_value_change=Callback::new(move |n| seats.set(n))
                >
                    <NumberFieldGroup>
                        <NumberFieldDecrement />
                        <NumberFieldInput />
                        <NumberFieldIncrement />
                    </NumberFieldGroup>
                </NumberField>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <FieldLabel html_for="yearly">"À l'année, deux mois offerts"</FieldLabel>
                <Switch
                    id="yearly"
                    checked=yearly
                    on_checked_change=Callback::new(move |on| yearly.set(on))
                />
            </Field>
            <Button>{total}</Button>
        </FieldGroup>
    }
}
