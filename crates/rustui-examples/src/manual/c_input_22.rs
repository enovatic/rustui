use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Nombre d'exigences remplies, sur trois.
fn strength(password: &str) -> usize {
    let has_digit = password.contains(|c: char| c.is_ascii_digit());
    let has_special = password.contains(|c| "!@#$%^&*".contains(c));
    [password.chars().count() >= 8, has_digit, has_special].into_iter().filter(|met| *met).count()
}

#[component]
pub fn CInput22() -> impl IntoView {
    let password = RwSignal::new(String::new());
    let status = move || {
        password.with(|password| match (password.is_empty(), strength(password)) {
            (true, _) => {
                ("text-muted-foreground", lucide::INFO_ICON, "Use 8+ characters with a number and a special character.")
            }
            (_, 3) => ("text-emerald-500", lucide::CIRCLE_CHECK_ICON, "Strong password. You're all set!"),
            (_, 2) => ("text-amber-500", lucide::ALERT_TRIANGLE_ICON, "Almost there! Add the missing requirement."),
            _ => (
                "text-destructive",
                lucide::ALERT_TRIANGLE_ICON,
                "Weak password. Include 8+ characters, a number, and a special character.",
            ),
        })
    };
    let icon = Signal::derive(move || status().1);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="reui-input-22">"Password"</FieldLabel>
            <Input
                attr:id="reui-input-22"
                attr:r#type="password"
                prop:value=move || password.get()
                attr:value=move || password.get()
                on:input=move |ev| password.set(event_target_value(&ev))
                attr:placeholder="Enter password"
            />
            <div class=move || cn!("flex items-center gap-2 text-xs transition-colors duration-200", status().0)>
                <Icon icon=icon class="size-3.5 shrink-0" />
                <p>{move || status().2}</p>
            </div>
        </Field>
    }
}
