use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPhoneInput3() -> impl IntoView {
    view! {
        <PhoneInput
            variant=PhoneInputSize::Lg
            default_country="US"
            value="+12125551234"
            attr:placeholder="Enter phone number"
        />
    }
}
