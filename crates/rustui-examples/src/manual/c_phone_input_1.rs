use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPhoneInput1() -> impl IntoView {
    view! { <PhoneInput attr:placeholder="Enter phone number" /> }
}
