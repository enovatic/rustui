use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPhoneInput2() -> impl IntoView {
    view! {
        <PhoneInput
            variant=PhoneInputSize::Sm
            default_country="NL"
            value="+31612345678"
            attr:placeholder="Enter phone number"
        />
    }
}
