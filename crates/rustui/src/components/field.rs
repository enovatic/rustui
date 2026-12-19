use super::generated::Textarea;
use super::misc::Separator;
use crate::behavior::{ElementSlot, ensure_id};
use crate::cn;
use leptos::prelude::*;

/// Place le curseur après la valeur initiale. Avec le seul attribut `value`, le navigateur le laisse au début.
pub(crate) fn caret_at_end(slot: ElementSlot) {
    Effect::new(move |_| {
        let Some(input) = slot.input() else { return };
        let value = input.value();
        if !value.is_empty() && input.type_() != "file" && document().active_element().as_ref() != Some(&input) {
            input.set_value("");
            input.set_value(&value);
        }
    });
}

#[component]
pub fn Input(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] r#type: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(default = "input")] data_slot: &'static str,
) -> impl IntoView {
    let slot = ElementSlot::new();
    ensure_id(slot);
    caret_at_end(slot);
    view! {
        <input
            type=move || r#type.get()
            disabled=move || disabled.get().unwrap_or(false)
            data-disabled=move || disabled.get().unwrap_or(false).then_some("")
            data-slot=data_slot
            class=move || {
                cn!(
                    "cn-input w-full min-w-0 outline-none file:inline-flex file:border-0 file:bg-transparent file:text-foreground placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50",
                    class.get().unwrap_or_default()
                )
            }
            {..slot.capture()}
        />
    }
}

#[component]
pub fn InputGroupInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] r#type: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
) -> impl IntoView {
    view! {
        <Input
            data_slot="input-group-control"
            r#type=r#type
            disabled=disabled
            class=Signal::derive(move || cn!("cn-input-group-input flex-1", class.get().unwrap_or_default()))
        />
    }
}

#[component]
pub fn InputGroupTextarea(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <Textarea
            data_slot="input-group-control"
            class=Signal::derive(move || {
                cn!("cn-input-group-textarea flex-1 resize-none", class.get().unwrap_or_default())
            })
        >
            {children.map(|c| c())}
        </Textarea>
    }
}

#[component]
pub fn FieldSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let has_children = children.is_some();
    view! {
        <div
            data-slot="field-separator"
            data-content=has_children.to_string()
            class=move || cn!("cn-field-separator relative", class.get().unwrap_or_default())
        >
            <Separator class="absolute inset-0 top-1/2" />
            {children
                .map(|c| {
                    view! {
                        <span
                            class="cn-field-separator-content relative mx-auto block w-fit bg-background"
                            data-slot="field-separator-content"
                        >
                            {c()}
                        </span>
                    }
                })}
        </div>
    }
}

/// Message d'erreur d'un champ : ses enfants, sinon la liste `errors` sans doublons.
/// N'affiche rien s'il n'y a aucun message.
#[component]
pub fn FieldError(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] errors: Signal<Vec<String>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let alert = move |content: AnyView| {
        view! {
            <div
                role="alert"
                data-slot="field-error"
                class=move || cn!("cn-field-error font-normal", class.get().unwrap_or_default())
            >
                {content}
            </div>
        }
        .into_any()
    };
    if let Some(children) = children {
        return alert(children());
    }
    (move || {
        let mut unique: Vec<String> = Vec::new();
        for error in errors.get() {
            if !unique.contains(&error) {
                unique.push(error);
            }
        }
        match unique.len() {
            0 => None,
            1 => Some(alert(unique.remove(0).into_any())),
            _ => {
                let items = unique.into_iter().map(|e| view! { <li>{e}</li> }).collect_view();
                Some(alert(view! { <ul class="ml-4 flex list-disc flex-col gap-1">{items}</ul> }.into_any()))
            }
        }
    })
    .into_any()
}
