use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use rustui::*;
use std::time::Duration;

/// The deployment always happened two hours before the current time.
const AGE: f64 = 2.0 * 60.0 * 60.0 * 1000.0;
const AGO: &str = "about 2 hours ago";
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

fn local(time: f64) -> js_sys::Date {
    js_sys::Date::new(&JsValue::from_f64(time))
}

/// "Sep 7, 2025"
fn day(time: f64) -> String {
    let date = local(time);
    format!("{} {}, {}", MONTHS[date.get_month() as usize], date.get_date(), date.get_full_year())
}

/// "02:05:09 PM"
fn hour(time: f64) -> String {
    let date = local(time);
    let (hours, half) = (date.get_hours(), if date.get_hours() < 12 { "AM" } else { "PM" });
    let hours = if hours % 12 == 0 { 12 } else { hours % 12 };
    format!("{hours:02}:{:02}:{:02} {half}", date.get_minutes(), date.get_seconds())
}

/// "Brussels" for "Europe/Brussels"
fn city() -> String {
    let format = js_sys::Intl::DateTimeFormat::new(&js_sys::Array::new(), &js_sys::Object::new());
    let zone =
        js_sys::Reflect::get(&format.resolved_options(), &"timeZone".into()).ok().and_then(|zone| zone.as_string());
    let city = zone.as_deref().and_then(|zone| zone.rsplit('/').next()).unwrap_or_default().replacen('_', " ", 1);
    if city.is_empty() { "Local".into() } else { city }
}

/// Only rendered in the browser, once the surface opens.
fn times() -> impl IntoView {
    let now = RwSignal::new(js_sys::Date::now());
    if let Ok(timer) = set_interval_with_handle(move || now.set(js_sys::Date::now()), Duration::from_secs(1)) {
        on_cleanup(move || timer.clear());
    }
    view! {
        <div class="px-2 py-1.5">
            <table>
                <tbody>
                    <tr>
                        <td class="pr-4 pb-1.5">
                            <Badge variant=BadgeVariant::Outline>"UTC"</Badge>
                        </td>
                        <td class="pr-6 pb-1.5">{move || day(now.get() - AGE)}</td>
                        <td class="text-muted-foreground pb-1.5">{move || hour(now.get() - AGE)}</td>
                    </tr>
                    <tr>
                        <td class="pr-4">
                            <span class="bg-muted rounded px-1.5 py-0.5 font-medium">{city()}</span>
                        </td>
                        <td class="pr-6">{move || day(now.get())}</td>
                        <td class="text-muted-foreground w-28">{move || hour(now.get())}</td>
                    </tr>
                </tbody>
            </table>
        </div>
    }
}

#[component]
pub fn CPopover9() -> impl IntoView {
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <p class="text-muted-foreground text-sm">
                "Last deployed" {" "}
                <Popover>
                    <PopoverTrigger render=As::button().with_class("text-foreground cursor-default underline decoration-dashed decoration-1 underline-offset-4 outline-hidden")>
                        {AGO}
                    </PopoverTrigger>
                    <PopoverContent class="w-auto max-w-86 gap-0 p-0" align=Align::Start>
                        <p class="text-foreground border-b px-2 py-1 font-medium">{AGO}</p>
                        {times()}
                    </PopoverContent>
                </Popover>
                {" "} "by CI/CD pipeline."
            </p>
        </div>
    }
}
