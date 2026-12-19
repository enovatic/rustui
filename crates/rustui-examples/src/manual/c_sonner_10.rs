use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[component]
fn UploadToast(progress: i32) -> impl IntoView {
    let state = if progress >= 100 { "Complete".to_string() } else { format!("Uploading... {progress}%") };
    view! {
        <div class="bg-popover text-popover-foreground border-border rounded-md flex w-[350px] flex-col gap-3 border p-4 shadow-lg">
            <div class="flex items-center gap-3">
                <div class="bg-muted flex size-8 shrink-0 items-center justify-center">
                    <Icon icon=lucide::FILE_ICON class="size-4" />
                </div>
                <div class="flex flex-1 flex-col">
                    <p class="text-sm font-medium">"report-q4-2025.pdf"</p>
                    <p class="text-muted-foreground text-xs">"2.4 MB · " {state}</p>
                </div>
            </div>
            <Progress
                value=f64::from(progress)
                class="**:data-[slot=progress-indicator]:bg-success **:data-[slot=progress-track]:h-1.5"
            />
        </div>
    }
}

#[component]
pub fn CSonner10() -> impl IntoView {
    let on_upload = move |_| {
        let id = toast::custom(|_| view! { <UploadToast progress=0 /> }).persistent().show();
        let progress = StoredValue::new(0);
        let timer = StoredValue::new(None::<IntervalHandle>);
        let advance = move || {
            let step = (js_sys::Math::random() * 15.0) as i32 + 5;
            let now = (progress.get_value() + step).min(100);
            progress.set_value(now);
            let next = toast::custom(move |_| view! { <UploadToast progress=now /> }).id(id.clone());
            if now < 100 {
                next.persistent().show();
            } else {
                next.duration(Duration::from_secs(3)).show();
                timer.with_value(|timer| timer.iter().for_each(IntervalHandle::clear));
            }
        };
        timer.set_value(set_interval_with_handle(advance, Duration::from_millis(500)).ok());
    };
    view! {
        <div class="flex items-center justify-center">
            <Button on:click=on_upload variant=ButtonVariant::Outline class="w-fit">
                "Upload Toast"
            </Button>
        </div>
    }
}
