use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPhoneInput4() -> impl IntoView {
    view! { <PhoneInput disabled=true attr:placeholder="Enter phone number" /> }
}
