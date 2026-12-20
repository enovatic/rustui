use leptos::html;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[component]
pub fn CTrace20() -> impl IntoView {
    let is_screened = RwSignal::new(false);
    let is_requested = RwSignal::new(false);
    let address_ref = NodeRef::<html::Button>::new();
    Effect::new(move |_| {
        if let Ok(timer) = set_timeout_with_handle(move || is_screened.set(true), Duration::from_millis(2400)) {
            on_cleanup(move || timer.clear());
        }
    });
    let on_request = move |_| {
        is_requested.set(true);
        // Le bouton est dans le panneau qu'il remplace : le focus revient à la ligne.
        if let Some(trigger) = address_ref.get_untracked() {
            let _ = trigger.focus();
        }
    };
    let detail = move || match is_requested.get() {
        true => view! { <p class="text-pretty">"Jordan was emailed a link to upload a recent one."</p> }.into_any(),
        false => view! {
            <p class="text-pretty">
                "The utility bill is from June 2, and policy needs one from the last 90 days."
            </p>
            <Button size=ButtonSize::Xs variant=ButtonVariant::Outline on:click=on_request>
                "Request a new document"
            </Button>
        }
        .into_any(),
    };
    let address_status = Signal::derive(move || {
        Some(if is_requested.get() { TraceLineStatus::Pending } else { TraceLineStatus::Error })
    });
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::BADGE_CHECK_ICON />
                    </TraceIcon>
                    <TraceTitle>"Verified the passport"</TraceTitle>
                    <TraceDescription>"chip and MRZ match"</TraceDescription>
                </TraceLine>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::USER_CHECK_ICON />
                    </TraceIcon>
                    <TraceTitle>"Matched the selfie to the photo"</TraceTitle>
                    <TraceDescription>"97% similar"</TraceDescription>
                </TraceLine>
                <TraceLine status=Signal::derive(move || (!is_screened.get()).then_some(TraceLineStatus::Running))>
                    <TraceIcon>
                        <Icon icon=lucide::SHIELD_CHECK_ICON />
                    </TraceIcon>
                    <TraceTitle>
                        {move || match is_screened.get() {
                            true => "Screened sanctions and PEP lists",
                            false => "Screening sanctions and PEP lists",
                        }}
                    </TraceTitle>
                    <Show when=move || is_screened.get()>
                        <TraceDescription>"no matches"</TraceDescription>
                    </Show>
                </TraceLine>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger {..} node_ref=address_ref>
                        <TraceLine status=address_status>
                            <TraceIcon>
                                <Icon icon=lucide::MAP_PIN_ICON />
                            </TraceIcon>
                            <TraceTitle>
                                {move || match is_requested.get() {
                                    true => "Waiting for a new proof of address",
                                    false => "Rejected the proof of address",
                                }}
                            </TraceTitle>
                            <TraceDescription>
                                {move || if is_requested.get() { "requested just now" } else { "too old" }}
                            </TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <div class="flex flex-col items-start gap-3">{detail}</div>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
            <p role="status" class="sr-only">
                {move || match (is_requested.get(), is_screened.get()) {
                    (true, _) => Some("New proof of address requested"),
                    (_, true) => Some("Screening finished, no matches"),
                    _ => None,
                }}
            </p>
        </div>
    }
}
