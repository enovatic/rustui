use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

type Requirement = (&'static str, fn(&str) -> bool);

const REQUIREMENTS: [Requirement; 5] = [
    ("At least 8 characters", |password| password.chars().count() >= 8),
    ("At least 1 number", |password| password.contains(|c: char| c.is_ascii_digit())),
    ("At least 1 lowercase letter", |password| password.contains(|c: char| c.is_ascii_lowercase())),
    ("At least 1 uppercase letter", |password| password.contains(|c: char| c.is_ascii_uppercase())),
    ("At least 1 special character", |password| password.contains(|c| r#"!@#$%^&*(),.?":{}|<>"#.contains(c))),
];

#[component]
pub fn CInput23() -> impl IntoView {
    let password = RwSignal::new(String::new());
    let is_visible = RwSignal::new(false);
    let score = Memo::new(move |_| {
        password.with(|password| REQUIREMENTS.iter().filter(|(_, is_met)| is_met(password)).count())
    });
    let color = move || match score.get() {
        0 => "bg-border",
        1 => "bg-red-500",
        2 => "bg-orange-500",
        3 => "bg-amber-500",
        4 => "bg-green-500",
        _ => "bg-emerald-500",
    };
    let verdict = move || match score.get() {
        0 => "Enter a password",
        1..=2 => "Weak security",
        3..=4 => "Medium security",
        _ => "Strong security",
    };
    let segment = move |index| {
        let class = move || {
            let color = if index < score.get() { color() } else { "bg-border" };
            format!("h-1 flex-1 rounded-full transition-colors duration-500 {color}")
        };
        view! { <div class=class /> }
    };
    let requirement = move |(text, is_met): Requirement| {
        let is_met = Memo::new(move |_| password.with(|password| is_met(password)));
        let mark = move || match is_met.get() {
            true => view! { <Icon icon=lucide::CHECK_ICON class="size-3.5 text-emerald-500" /> }.into_any(),
            false => view! { <Icon icon=lucide::XICON class="text-muted-foreground/60 size-3.5" /> }.into_any(),
        };
        let color = move || if is_met.get() { "text-emerald-600" } else { "text-muted-foreground" };
        view! {
            <li class="flex items-center gap-1">
                {mark}
                <span class=move || format!("text-xs transition-colors {}", color())>
                    {text}
                    <span class="sr-only">
                        {move || if is_met.get() { " - Requirement met" } else { " - Requirement not met" }}
                    </span>
                </span>
            </li>
        }
    };
    let eye = move || if is_visible.get() { lucide::EYE_OFF_ICON } else { lucide::EYE_ICON };
    view! {
        <div class="w-full max-w-xs">
            <Field>
                <FieldLabel html_for="reui-input-23">"Secure Password"</FieldLabel>
                <div class="relative">
                    <Input
                        attr:aria-describedby="reui-input-23-description"
                        class="pe-9"
                        attr:id="reui-input-23"
                        on:input=move |ev| password.set(event_target_value(&ev))
                        attr:placeholder="Create a strong password"
                        attr:r#type=move || if is_visible.get() { "text" } else { "password" }
                        prop:value=move || password.get()
                        attr:value=move || password.get()
                    />
                    <button
                        aria-controls="password"
                        aria-label=move || if is_visible.get() { "Hide password" } else { "Show password" }
                        aria-pressed=move || is_visible.get().to_string()
                        class="text-muted-foreground/80 hover:text-foreground focus-visible:border-ring focus-visible:ring-ring/50 absolute inset-y-0 end-0 flex h-full w-9 items-center justify-center rounded-e-md transition-[color,box-shadow] outline-none focus:z-10 focus-visible:ring-[3px] disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50"
                        on:click=move |_| is_visible.update(|is_visible| *is_visible = !*is_visible)
                        type="button"
                    >
                        <Icon icon=Signal::derive(eye) class="size-3.5" />
                    </button>
                </div>
            </Field>
            <div
                aria-label="Password strength"
                aria-valuemax="5"
                aria-valuemin="0"
                aria-valuenow=move || score.get().to_string()
                class="mt-3 mb-4 flex gap-1"
                role="progressbar"
            >
                {(0..5).map(segment).collect_view()}
            </div>
            <div class="mb-3 flex items-center justify-between">
                <p class="text-foreground text-sm font-medium" id="reui-input-23-description">
                    {verdict}
                </p>
                <span class="text-muted-foreground text-xs">{move || score.get()} "/5 requirements met"</span>
            </div>
            <ul aria-label="Password requirements" class="space-y-1.5">
                {REQUIREMENTS.map(requirement).collect_view()}
            </ul>
        </div>
    }
}
