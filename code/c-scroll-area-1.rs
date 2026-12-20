use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CScrollArea1() -> impl IntoView {
    view! {
        <ScrollArea class="rounded-2xl h-72 w-48 border">
            <div class="p-4">
                <h4 class="mb-4 text-sm leading-none font-medium">"Releases"</h4>
                <div class="flex flex-col divide-y">
                    <div class="py-2 text-sm">"v1.2.0-beta.30"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.29"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.28"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.27"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.26"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.25"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.24"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.23"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.22"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.21"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.20"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.19"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.18"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.17"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.16"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.15"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.14"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.13"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.12"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.11"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.10"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.9"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.8"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.7"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.6"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.5"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.4"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.3"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.2"</div>
                    <div class="py-2 text-sm">"v1.2.0-beta.1"</div>
                </div>
            </div>
        </ScrollArea>
    }
}
