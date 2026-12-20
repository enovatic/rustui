use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, MouseEvent};
use rustui::*;

#[component]
pub fn CSignaturePad8() -> impl IntoView {
    let open = RwSignal::new(false);
    let signature = RwSignal::new(Vec::<SignaturePadStroke>::new());
    // Edits land in a draft, so Cancel leaves the saved signature untouched.
    let draft = RwSignal::new(Vec::<SignaturePadStroke>::new());
    let saved = Memo::new(move |_| !signature.read().is_empty());
    let row_action = StoredValue::new_local(None::<HtmlElement>);
    let focus_row = move || {
        if let Some(button) = row_action.get_value() {
            let _ = button.focus();
        }
    };

    let edit = move |ev: MouseEvent| {
        // Safari does not focus a clicked button; focusing it here gives the
        // dialog the element to return focus to.
        row_action.set_value(ev.current_target().and_then(|button| button.dyn_into().ok()));
        focus_row();
        draft.set(signature.get());
        open.set(true);
    };
    let remove = move |_| {
        signature.set(Vec::new());
        // Remove unmounts itself, so focus moves to the row's action.
        focus_row();
    };
    let save = move |_| {
        signature.set(draft.get());
        open.set(false);
    };

    view! {
        <Item variant=ItemVariant::Outline class="mx-auto w-full max-w-lg">
            <ItemContent>
                <ItemTitle>"Authorized signature"</ItemTitle>
                <ItemDescription>"Printed on invoices and purchase orders."</ItemDescription>
            </ItemContent>
            <ItemActions>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on:click=edit>
                    {move || if saved.get() { "Edit" } else { "Add signature" }}
                </Button>
            </ItemActions>
            <Show when=move || saved.get()>
                <ItemFooter>
                    <SignaturePadPreview strokes=signature class="h-10 w-auto" />
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on:click=remove>
                        "Remove"
                    </Button>
                </ItemFooter>
            </Show>
        </Item>
        <Dialog open=open on_open_change=move |next| open.set(next)>
            <DialogContent class="sm:max-w-lg">
                <DialogHeader>
                    <DialogTitle>"Draw your signature"</DialogTitle>
                    <DialogDescription>"Saved to your profile and reused on new documents."</DialogDescription>
                </DialogHeader>
                <SignaturePad value=draft on_value_change=move |next| draft.set(next)>
                    <SignaturePadArea variant=SignaturePadAreaVariant::Muted class="h-48">
                        <SignaturePadGuide />
                        <SignaturePadPlaceholder />
                        <SignaturePadControls>
                            <SignaturePadUndo />
                            <SignaturePadClear />
                        </SignaturePadControls>
                    </SignaturePadArea>
                </SignaturePad>
                <DialogFooter>
                    <Button variant=ButtonVariant::Outline on:click=move |_| open.set(false)>
                        "Cancel"
                    </Button>
                    <Button disabled=Signal::derive(move || draft.read().is_empty()) on:click=save>
                        "Save signature"
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
