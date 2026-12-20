use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCombobox10() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Afghanistan", "Albania", "Algeria", "American Samoa", "Andorra", "Angola"] default_value="Afghanistan">
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("justify-between font-normal")>
                    <ComboboxValue view=|chosen: Values| match chosen.first() {
                            "Afghanistan" => view! {
                                <span class="flex items-center gap-2">
                                    <img src="https://flagcdn.com/af.svg" alt="" width="16" height="16" class="rounded-xs" />
                                    <span>"Afghanistan"</span>
                                </span>
                            }.into_any(),
                            "Albania" => view! {
                                <span class="flex items-center gap-2">
                                    <img src="https://flagcdn.com/al.svg" alt="" width="16" height="16" class="rounded-xs" />
                                    <span>"Albania"</span>
                                </span>
                            }.into_any(),
                            "Algeria" => view! {
                                <span class="flex items-center gap-2">
                                    <img src="https://flagcdn.com/dz.svg" alt="" width="16" height="16" class="rounded-xs" />
                                    <span>"Algeria"</span>
                                </span>
                            }.into_any(),
                            "American Samoa" => view! {
                                <span class="flex items-center gap-2">
                                    <img src="https://flagcdn.com/as.svg" alt="" width="16" height="16" class="rounded-xs" />
                                    <span>"American Samoa"</span>
                                </span>
                            }.into_any(),
                            "Andorra" => view! {
                                <span class="flex items-center gap-2">
                                    <img src="https://flagcdn.com/ad.svg" alt="" width="16" height="16" class="rounded-xs" />
                                    <span>"Andorra"</span>
                                </span>
                            }.into_any(),
                            "Angola" => view! {
                                <span class="flex items-center gap-2">
                                    <img src="https://flagcdn.com/ao.svg" alt="" width="16" height="16" class="rounded-xs" />
                                    <span>"Angola"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Search" />
                    <ComboboxEmpty>"No items found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="Afghanistan">
                            <img src="https://flagcdn.com/af.svg" alt="" width="16" height="12" class="rounded-xs" />
                            "Afghanistan"
                        </ComboboxItem>
                        <ComboboxItem value="Albania">
                            <img src="https://flagcdn.com/al.svg" alt="" width="16" height="12" class="rounded-xs" />
                            "Albania"
                        </ComboboxItem>
                        <ComboboxItem value="Algeria">
                            <img src="https://flagcdn.com/dz.svg" alt="" width="16" height="12" class="rounded-xs" />
                            "Algeria"
                        </ComboboxItem>
                        <ComboboxItem value="American Samoa">
                            <img src="https://flagcdn.com/as.svg" alt="" width="16" height="12" class="rounded-xs" />
                            "American Samoa"
                        </ComboboxItem>
                        <ComboboxItem value="Andorra">
                            <img src="https://flagcdn.com/ad.svg" alt="" width="16" height="12" class="rounded-xs" />
                            "Andorra"
                        </ComboboxItem>
                        <ComboboxItem value="Angola">
                            <img src="https://flagcdn.com/ao.svg" alt="" width="16" height="12" class="rounded-xs" />
                            "Angola"
                        </ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}
