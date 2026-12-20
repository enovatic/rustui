use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRating8() -> impl IntoView {
    let selected = RwSignal::new(None::<i32>);
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col items-center gap-3">
            <p class="text-sm font-medium">"How was your experience?"</p>
            <div class="flex gap-2">
                <button type="button" on:click=move |_| selected.set(Some(1)) class=move || cn!("rounded-lg flex size-10 items-center justify-center border-2 text-2xl transition-all", if selected.get() == Some(1) { "border-border bg-muted scale-110" } else { "hover:bg-muted border-transparent" })>
                    "😞"
                </button>
                <button type="button" on:click=move |_| selected.set(Some(2)) class=move || cn!("rounded-lg flex size-10 items-center justify-center border-2 text-2xl transition-all", if selected.get() == Some(2) { "border-border bg-muted scale-110" } else { "hover:bg-muted border-transparent" })>
                    "😕"
                </button>
                <button type="button" on:click=move |_| selected.set(Some(3)) class=move || cn!("rounded-lg flex size-10 items-center justify-center border-2 text-2xl transition-all", if selected.get() == Some(3) { "border-border bg-muted scale-110" } else { "hover:bg-muted border-transparent" })>
                    "😐"
                </button>
                <button type="button" on:click=move |_| selected.set(Some(4)) class=move || cn!("rounded-lg flex size-10 items-center justify-center border-2 text-2xl transition-all", if selected.get() == Some(4) { "border-border bg-muted scale-110" } else { "hover:bg-muted border-transparent" })>
                    "😊"
                </button>
                <button type="button" on:click=move |_| selected.set(Some(5)) class=move || cn!("rounded-lg flex size-10 items-center justify-center border-2 text-2xl transition-all", if selected.get() == Some(5) { "border-border bg-muted scale-110" } else { "hover:bg-muted border-transparent" })>
                    "🤩"
                </button>
            </div>
            {move || (selected.get().is_some()).then(|| view! {
                    <p class="text-muted-foreground text-sm">
                        {move || if selected.get() == Some(1) { Some("Terrible") } else if selected.get() == Some(2) { Some("Bad") } else if selected.get() == Some(3) { Some("Okay") } else if selected.get() == Some(4) { Some("Good") } else if selected.get() == Some(5) { Some("Amazing") } else { None }}
                    </p>
            })}
        </div>
    }
}
