use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPhoneInput7() -> impl IntoView {
    view! { <PhoneInput default_country="FR" attr:placeholder="Enter phone number" /> }
}
