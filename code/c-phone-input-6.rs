use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPhoneInput6() -> impl IntoView {
    view! { <PhoneInput invalid=true attr:placeholder="Enter phone number" /> }
}
