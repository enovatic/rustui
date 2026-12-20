use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCombobox17() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Dialog open=open on_open_change=move |next| open.set(next)>
            <DialogTrigger render=button_as(ButtonVariant::Default, ButtonSize::Default).with_class("w-full max-w-xs")>
                "Open Dialog"
            </DialogTrigger>
            <DialogContent class="sm:max-w-sm">
                <DialogHeader>
                    <DialogTitle>"Select Framework"</DialogTitle>
                    <DialogDescription>
                        "Choose your preferred framework from the list below."
                    </DialogDescription>
                </DialogHeader>
                <Field class="pt-4">
                    <FieldLabel html_for="framework-dialog" class="sr-only">"Framework"</FieldLabel>
                    <Combobox items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"]>
                        <ComboboxInput id="framework-dialog" attr:placeholder="Select a framework" />
                        <ComboboxContent>
                            <ComboboxEmpty>"No items found."</ComboboxEmpty>
                            <ComboboxList>
                                <ComboboxItem value="Next.js">"Next.js"</ComboboxItem>
                                <ComboboxItem value="SvelteKit">"SvelteKit"</ComboboxItem>
                                <ComboboxItem value="Nuxt.js">"Nuxt.js"</ComboboxItem>
                                <ComboboxItem value="Remix">"Remix"</ComboboxItem>
                                <ComboboxItem value="Astro">"Astro"</ComboboxItem>
                            </ComboboxList>
                        </ComboboxContent>
                    </Combobox>
                </Field>
                <DialogFooter class="pt-4">
                    <Button r#type="button" variant=ButtonVariant::Outline on:click=move |_| open.set(false)>
                        "Cancel"
                    </Button>
                    <Button r#type="button" on:click=move |_| {
                            toast("Framework selected.").show();
                            open.set(false);
                        }>
                        "Confirm"
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
