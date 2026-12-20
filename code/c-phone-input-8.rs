use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPhoneInput8() -> impl IntoView {
    view! { <PhoneInput read_only=true value="+12125551234" attr:placeholder="Enter phone number" /> }
}
