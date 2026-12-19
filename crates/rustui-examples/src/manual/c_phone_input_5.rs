use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPhoneInput5() -> impl IntoView {
    view! { <PhoneInput value="+12125551234" attr:placeholder="Enter phone number" /> }
}
