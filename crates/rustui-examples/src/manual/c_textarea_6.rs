use leptos::prelude::*;
use leptos::web_sys::HtmlElement;
use rustui::*;

const MAX_CHARS: usize = 280;

/// Longueur telle que la compte le navigateur.
fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

#[component]
pub fn CTextarea6() -> impl IntoView {
    let value = RwSignal::new(String::new());
    let on_input = move |ev| {
        let textarea: leptos::web_sys::HtmlTextAreaElement = event_target(&ev);
        let next = textarea.value();
        let fits = length(&next) <= MAX_CHARS;
        if fits {
            value.set(next);
        }
        let style = HtmlElement::style(&textarea);
        let _ = style.set_property("height", "auto");
        let _ = style.set_property("height", &format!("{}px", textarea.scroll_height()));
        if !fits {
            textarea.set_value(&value.get_untracked());
        }
    };
    let used = Memo::new(move |_| value.with(|value| length(value)));
    let color = move || match MAX_CHARS - used.get() {
        0 => "text-destructive font-semibold",
        1..=20 => "text-warning",
        _ => "text-muted-foreground",
    };
    view! {
        <div class="mx-auto w-full max-w-xs">
            <Field class="w-full">
                <div class="flex items-center justify-between">
                    <FieldLabel html_for="auto-resize-textarea">"Bio"</FieldLabel>
                    <span class=move || format!("text-xs tabular-nums {}", color())>{used} "/" {MAX_CHARS}</span>
                </div>
                <Textarea
                    attr:id="auto-resize-textarea"
                    prop:value=move || value.get()
                    on:input=on_input
                    attr:placeholder="Tell us about yourself..."
                    attr:rows="2"
                    class="resize-none overflow-hidden"
                >
                    {move || value.get()}
                </Textarea>
            </Field>
        </div>
    }
}
