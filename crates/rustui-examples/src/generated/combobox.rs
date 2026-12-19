// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/combobox (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCombobox1() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"]>
                <ComboboxInput attr:placeholder="Select a framework" />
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
    }
}

#[component]
pub fn CCombobox2() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"]>
                <ComboboxInput attr:placeholder="Select a framework" disabled=true />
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
    }
}

#[component]
pub fn CCombobox3() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-invalid="true">
            <FieldLabel html_for="combobox-framework-invalid">"Framework"</FieldLabel>
            <Combobox items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"]>
                <ComboboxInput id="combobox-framework-invalid" attr:placeholder="Select a framework" attr:aria-invalid="true" />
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
            <FieldError errors=vec!["This field is required.".to_string()] />
        </Field>
    }
}

#[component]
pub fn CCombobox4() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"] default_value="Next.js">
                <ComboboxInput attr:placeholder="Select a framework" show_clear=true />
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
    }
}

#[component]
pub fn CCombobox5() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"] auto_highlight=true>
                <ComboboxInput attr:placeholder="Select a framework" />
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
    }
}

#[component]
pub fn CCombobox6() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["(GMT-5) New York", "(GMT-8) Los Angeles", "(GMT-6) Chicago", "(GMT-5) Toronto", "(GMT-8) Vancouver", "(GMT-3) São Paulo", "(GMT+0) London", "(GMT+1) Paris", "(GMT+1) Berlin", "(GMT+1) Rome", "(GMT+1) Madrid", "(GMT+1) Amsterdam", "(GMT+9) Tokyo", "(GMT+8) Shanghai", "(GMT+8) Singapore", "(GMT+4) Dubai", "(GMT+11) Sydney", "(GMT+9) Seoul"]>
                <ComboboxInput attr:placeholder="Select a timezone" />
                <ComboboxContent>
                    <ComboboxEmpty>"No timezones found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxGroup items=["(GMT-5) New York", "(GMT-8) Los Angeles", "(GMT-6) Chicago", "(GMT-5) Toronto", "(GMT-8) Vancouver", "(GMT-3) São Paulo"]>
                            <ComboboxLabel>"Americas"</ComboboxLabel>
                            <ComboboxCollection>
                                <ComboboxItem value="(GMT-5) New York">"(GMT-5) New York"</ComboboxItem>
                                <ComboboxItem value="(GMT-8) Los Angeles">"(GMT-8) Los Angeles"</ComboboxItem>
                                <ComboboxItem value="(GMT-6) Chicago">"(GMT-6) Chicago"</ComboboxItem>
                                <ComboboxItem value="(GMT-5) Toronto">"(GMT-5) Toronto"</ComboboxItem>
                                <ComboboxItem value="(GMT-8) Vancouver">"(GMT-8) Vancouver"</ComboboxItem>
                                <ComboboxItem value="(GMT-3) São Paulo">"(GMT-3) São Paulo"</ComboboxItem>
                            </ComboboxCollection>
                        </ComboboxGroup>
                        <ComboboxGroup items=["(GMT+0) London", "(GMT+1) Paris", "(GMT+1) Berlin", "(GMT+1) Rome", "(GMT+1) Madrid", "(GMT+1) Amsterdam"]>
                            <ComboboxLabel>"Europe"</ComboboxLabel>
                            <ComboboxCollection>
                                <ComboboxItem value="(GMT+0) London">"(GMT+0) London"</ComboboxItem>
                                <ComboboxItem value="(GMT+1) Paris">"(GMT+1) Paris"</ComboboxItem>
                                <ComboboxItem value="(GMT+1) Berlin">"(GMT+1) Berlin"</ComboboxItem>
                                <ComboboxItem value="(GMT+1) Rome">"(GMT+1) Rome"</ComboboxItem>
                                <ComboboxItem value="(GMT+1) Madrid">"(GMT+1) Madrid"</ComboboxItem>
                                <ComboboxItem value="(GMT+1) Amsterdam">"(GMT+1) Amsterdam"</ComboboxItem>
                            </ComboboxCollection>
                        </ComboboxGroup>
                        <ComboboxGroup items=["(GMT+9) Tokyo", "(GMT+8) Shanghai", "(GMT+8) Singapore", "(GMT+4) Dubai", "(GMT+11) Sydney", "(GMT+9) Seoul"]>
                            <ComboboxLabel>"Asia/Pacific"</ComboboxLabel>
                            <ComboboxCollection>
                                <ComboboxItem value="(GMT+9) Tokyo">"(GMT+9) Tokyo"</ComboboxItem>
                                <ComboboxItem value="(GMT+8) Shanghai">"(GMT+8) Shanghai"</ComboboxItem>
                                <ComboboxItem value="(GMT+8) Singapore">"(GMT+8) Singapore"</ComboboxItem>
                                <ComboboxItem value="(GMT+4) Dubai">"(GMT+4) Dubai"</ComboboxItem>
                                <ComboboxItem value="(GMT+11) Sydney">"(GMT+11) Sydney"</ComboboxItem>
                                <ComboboxItem value="(GMT+9) Seoul">"(GMT+9) Seoul"</ComboboxItem>
                            </ComboboxCollection>
                        </ComboboxGroup>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

#[component]
pub fn CCombobox7() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["(GMT-5) New York", "(GMT-8) Los Angeles", "(GMT-6) Chicago", "(GMT-5) Toronto", "(GMT-8) Vancouver", "(GMT-3) São Paulo", "(GMT+0) London", "(GMT+1) Paris", "(GMT+1) Berlin", "(GMT+1) Rome", "(GMT+1) Madrid", "(GMT+1) Amsterdam", "(GMT+9) Tokyo", "(GMT+8) Shanghai", "(GMT+8) Singapore", "(GMT+4) Dubai", "(GMT+11) Sydney", "(GMT+9) Seoul"]>
                <ComboboxInput attr:placeholder="Select a timezone" />
                <ComboboxContent>
                    <ComboboxEmpty>"No timezones found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxGroup items=["(GMT-5) New York", "(GMT-8) Los Angeles", "(GMT-6) Chicago", "(GMT-5) Toronto", "(GMT-8) Vancouver", "(GMT-3) São Paulo"]>
                            <ComboboxLabel>"Americas"</ComboboxLabel>
                            <ComboboxCollection>
                                <ComboboxItem value="(GMT-5) New York">"(GMT-5) New York"</ComboboxItem>
                                <ComboboxItem value="(GMT-8) Los Angeles">"(GMT-8) Los Angeles"</ComboboxItem>
                                <ComboboxItem value="(GMT-6) Chicago">"(GMT-6) Chicago"</ComboboxItem>
                                <ComboboxItem value="(GMT-5) Toronto">"(GMT-5) Toronto"</ComboboxItem>
                                <ComboboxItem value="(GMT-8) Vancouver">"(GMT-8) Vancouver"</ComboboxItem>
                                <ComboboxItem value="(GMT-3) São Paulo">"(GMT-3) São Paulo"</ComboboxItem>
                            </ComboboxCollection>
                            <ComboboxSeparator class="group-last/combobox-group:hidden" />
                        </ComboboxGroup>
                        <ComboboxGroup items=["(GMT+0) London", "(GMT+1) Paris", "(GMT+1) Berlin", "(GMT+1) Rome", "(GMT+1) Madrid", "(GMT+1) Amsterdam"]>
                            <ComboboxLabel>"Europe"</ComboboxLabel>
                            <ComboboxCollection>
                                <ComboboxItem value="(GMT+0) London">"(GMT+0) London"</ComboboxItem>
                                <ComboboxItem value="(GMT+1) Paris">"(GMT+1) Paris"</ComboboxItem>
                                <ComboboxItem value="(GMT+1) Berlin">"(GMT+1) Berlin"</ComboboxItem>
                                <ComboboxItem value="(GMT+1) Rome">"(GMT+1) Rome"</ComboboxItem>
                                <ComboboxItem value="(GMT+1) Madrid">"(GMT+1) Madrid"</ComboboxItem>
                                <ComboboxItem value="(GMT+1) Amsterdam">"(GMT+1) Amsterdam"</ComboboxItem>
                            </ComboboxCollection>
                            <ComboboxSeparator class="group-last/combobox-group:hidden" />
                        </ComboboxGroup>
                        <ComboboxGroup items=["(GMT+9) Tokyo", "(GMT+8) Shanghai", "(GMT+8) Singapore", "(GMT+4) Dubai", "(GMT+11) Sydney", "(GMT+9) Seoul"]>
                            <ComboboxLabel>"Asia/Pacific"</ComboboxLabel>
                            <ComboboxCollection>
                                <ComboboxItem value="(GMT+9) Tokyo">"(GMT+9) Tokyo"</ComboboxItem>
                                <ComboboxItem value="(GMT+8) Shanghai">"(GMT+8) Shanghai"</ComboboxItem>
                                <ComboboxItem value="(GMT+8) Singapore">"(GMT+8) Singapore"</ComboboxItem>
                                <ComboboxItem value="(GMT+4) Dubai">"(GMT+4) Dubai"</ComboboxItem>
                                <ComboboxItem value="(GMT+11) Sydney">"(GMT+11) Sydney"</ComboboxItem>
                                <ComboboxItem value="(GMT+9) Seoul">"(GMT+9) Seoul"</ComboboxItem>
                            </ComboboxCollection>
                            <ComboboxSeparator class="group-last/combobox-group:hidden" />
                        </ComboboxGroup>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

#[component]
pub fn CCombobox8() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Item 1", "Item 2", "Item 3", "Item 4", "Item 5", "Item 6", "Item 7", "Item 8", "Item 9", "Item 10", "Item 11", "Item 12", "Item 13", "Item 14", "Item 15", "Item 16", "Item 17", "Item 18", "Item 19", "Item 20", "Item 21", "Item 22", "Item 23", "Item 24", "Item 25", "Item 26", "Item 27", "Item 28", "Item 29", "Item 30", "Item 31", "Item 32", "Item 33", "Item 34", "Item 35", "Item 36", "Item 37", "Item 38", "Item 39", "Item 40", "Item 41", "Item 42", "Item 43", "Item 44", "Item 45", "Item 46", "Item 47", "Item 48", "Item 49", "Item 50", "Item 51", "Item 52", "Item 53", "Item 54", "Item 55", "Item 56", "Item 57", "Item 58", "Item 59", "Item 60", "Item 61", "Item 62", "Item 63", "Item 64", "Item 65", "Item 66", "Item 67", "Item 68", "Item 69", "Item 70", "Item 71", "Item 72", "Item 73", "Item 74", "Item 75", "Item 76", "Item 77", "Item 78", "Item 79", "Item 80", "Item 81", "Item 82", "Item 83", "Item 84", "Item 85", "Item 86", "Item 87", "Item 88", "Item 89", "Item 90", "Item 91", "Item 92", "Item 93", "Item 94", "Item 95", "Item 96", "Item 97", "Item 98", "Item 99", "Item 100"]>
                <ComboboxInput attr:placeholder="Search from 100 items" />
                <ComboboxContent>
                    <ComboboxEmpty>"No items found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="Item 1">"Item 1"</ComboboxItem>
                        <ComboboxItem value="Item 2">"Item 2"</ComboboxItem>
                        <ComboboxItem value="Item 3">"Item 3"</ComboboxItem>
                        <ComboboxItem value="Item 4">"Item 4"</ComboboxItem>
                        <ComboboxItem value="Item 5">"Item 5"</ComboboxItem>
                        <ComboboxItem value="Item 6">"Item 6"</ComboboxItem>
                        <ComboboxItem value="Item 7">"Item 7"</ComboboxItem>
                        <ComboboxItem value="Item 8">"Item 8"</ComboboxItem>
                        <ComboboxItem value="Item 9">"Item 9"</ComboboxItem>
                        <ComboboxItem value="Item 10">"Item 10"</ComboboxItem>
                        <ComboboxItem value="Item 11">"Item 11"</ComboboxItem>
                        <ComboboxItem value="Item 12">"Item 12"</ComboboxItem>
                        <ComboboxItem value="Item 13">"Item 13"</ComboboxItem>
                        <ComboboxItem value="Item 14">"Item 14"</ComboboxItem>
                        <ComboboxItem value="Item 15">"Item 15"</ComboboxItem>
                        <ComboboxItem value="Item 16">"Item 16"</ComboboxItem>
                        <ComboboxItem value="Item 17">"Item 17"</ComboboxItem>
                        <ComboboxItem value="Item 18">"Item 18"</ComboboxItem>
                        <ComboboxItem value="Item 19">"Item 19"</ComboboxItem>
                        <ComboboxItem value="Item 20">"Item 20"</ComboboxItem>
                        <ComboboxItem value="Item 21">"Item 21"</ComboboxItem>
                        <ComboboxItem value="Item 22">"Item 22"</ComboboxItem>
                        <ComboboxItem value="Item 23">"Item 23"</ComboboxItem>
                        <ComboboxItem value="Item 24">"Item 24"</ComboboxItem>
                        <ComboboxItem value="Item 25">"Item 25"</ComboboxItem>
                        <ComboboxItem value="Item 26">"Item 26"</ComboboxItem>
                        <ComboboxItem value="Item 27">"Item 27"</ComboboxItem>
                        <ComboboxItem value="Item 28">"Item 28"</ComboboxItem>
                        <ComboboxItem value="Item 29">"Item 29"</ComboboxItem>
                        <ComboboxItem value="Item 30">"Item 30"</ComboboxItem>
                        <ComboboxItem value="Item 31">"Item 31"</ComboboxItem>
                        <ComboboxItem value="Item 32">"Item 32"</ComboboxItem>
                        <ComboboxItem value="Item 33">"Item 33"</ComboboxItem>
                        <ComboboxItem value="Item 34">"Item 34"</ComboboxItem>
                        <ComboboxItem value="Item 35">"Item 35"</ComboboxItem>
                        <ComboboxItem value="Item 36">"Item 36"</ComboboxItem>
                        <ComboboxItem value="Item 37">"Item 37"</ComboboxItem>
                        <ComboboxItem value="Item 38">"Item 38"</ComboboxItem>
                        <ComboboxItem value="Item 39">"Item 39"</ComboboxItem>
                        <ComboboxItem value="Item 40">"Item 40"</ComboboxItem>
                        <ComboboxItem value="Item 41">"Item 41"</ComboboxItem>
                        <ComboboxItem value="Item 42">"Item 42"</ComboboxItem>
                        <ComboboxItem value="Item 43">"Item 43"</ComboboxItem>
                        <ComboboxItem value="Item 44">"Item 44"</ComboboxItem>
                        <ComboboxItem value="Item 45">"Item 45"</ComboboxItem>
                        <ComboboxItem value="Item 46">"Item 46"</ComboboxItem>
                        <ComboboxItem value="Item 47">"Item 47"</ComboboxItem>
                        <ComboboxItem value="Item 48">"Item 48"</ComboboxItem>
                        <ComboboxItem value="Item 49">"Item 49"</ComboboxItem>
                        <ComboboxItem value="Item 50">"Item 50"</ComboboxItem>
                        <ComboboxItem value="Item 51">"Item 51"</ComboboxItem>
                        <ComboboxItem value="Item 52">"Item 52"</ComboboxItem>
                        <ComboboxItem value="Item 53">"Item 53"</ComboboxItem>
                        <ComboboxItem value="Item 54">"Item 54"</ComboboxItem>
                        <ComboboxItem value="Item 55">"Item 55"</ComboboxItem>
                        <ComboboxItem value="Item 56">"Item 56"</ComboboxItem>
                        <ComboboxItem value="Item 57">"Item 57"</ComboboxItem>
                        <ComboboxItem value="Item 58">"Item 58"</ComboboxItem>
                        <ComboboxItem value="Item 59">"Item 59"</ComboboxItem>
                        <ComboboxItem value="Item 60">"Item 60"</ComboboxItem>
                        <ComboboxItem value="Item 61">"Item 61"</ComboboxItem>
                        <ComboboxItem value="Item 62">"Item 62"</ComboboxItem>
                        <ComboboxItem value="Item 63">"Item 63"</ComboboxItem>
                        <ComboboxItem value="Item 64">"Item 64"</ComboboxItem>
                        <ComboboxItem value="Item 65">"Item 65"</ComboboxItem>
                        <ComboboxItem value="Item 66">"Item 66"</ComboboxItem>
                        <ComboboxItem value="Item 67">"Item 67"</ComboboxItem>
                        <ComboboxItem value="Item 68">"Item 68"</ComboboxItem>
                        <ComboboxItem value="Item 69">"Item 69"</ComboboxItem>
                        <ComboboxItem value="Item 70">"Item 70"</ComboboxItem>
                        <ComboboxItem value="Item 71">"Item 71"</ComboboxItem>
                        <ComboboxItem value="Item 72">"Item 72"</ComboboxItem>
                        <ComboboxItem value="Item 73">"Item 73"</ComboboxItem>
                        <ComboboxItem value="Item 74">"Item 74"</ComboboxItem>
                        <ComboboxItem value="Item 75">"Item 75"</ComboboxItem>
                        <ComboboxItem value="Item 76">"Item 76"</ComboboxItem>
                        <ComboboxItem value="Item 77">"Item 77"</ComboboxItem>
                        <ComboboxItem value="Item 78">"Item 78"</ComboboxItem>
                        <ComboboxItem value="Item 79">"Item 79"</ComboboxItem>
                        <ComboboxItem value="Item 80">"Item 80"</ComboboxItem>
                        <ComboboxItem value="Item 81">"Item 81"</ComboboxItem>
                        <ComboboxItem value="Item 82">"Item 82"</ComboboxItem>
                        <ComboboxItem value="Item 83">"Item 83"</ComboboxItem>
                        <ComboboxItem value="Item 84">"Item 84"</ComboboxItem>
                        <ComboboxItem value="Item 85">"Item 85"</ComboboxItem>
                        <ComboboxItem value="Item 86">"Item 86"</ComboboxItem>
                        <ComboboxItem value="Item 87">"Item 87"</ComboboxItem>
                        <ComboboxItem value="Item 88">"Item 88"</ComboboxItem>
                        <ComboboxItem value="Item 89">"Item 89"</ComboboxItem>
                        <ComboboxItem value="Item 90">"Item 90"</ComboboxItem>
                        <ComboboxItem value="Item 91">"Item 91"</ComboboxItem>
                        <ComboboxItem value="Item 92">"Item 92"</ComboboxItem>
                        <ComboboxItem value="Item 93">"Item 93"</ComboboxItem>
                        <ComboboxItem value="Item 94">"Item 94"</ComboboxItem>
                        <ComboboxItem value="Item 95">"Item 95"</ComboboxItem>
                        <ComboboxItem value="Item 96">"Item 96"</ComboboxItem>
                        <ComboboxItem value="Item 97">"Item 97"</ComboboxItem>
                        <ComboboxItem value="Item 98">"Item 98"</ComboboxItem>
                        <ComboboxItem value="Item 99">"Item 99"</ComboboxItem>
                        <ComboboxItem value="Item 100">"Item 100"</ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

#[component]
pub fn CCombobox9() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"]>
                <ComboboxInput attr:placeholder="Select a framework">
                    <InputGroupAddon>
                        <Icon icon=lucide::GLOBE_ICON class="text-muted-foreground size-4" />
                    </InputGroupAddon>
                </ComboboxInput>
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
    }
}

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

#[component]
pub fn CCombobox12() -> impl IntoView {
    let anchor = use_combobox_anchor();
    view! {
        <Field class="max-w-xs">
            <Combobox multiple=true auto_highlight=true items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"] default_values=["Next.js"]>
                <ComboboxChips anchor=anchor>
                    <ComboboxValue each=|value: String| view! {
                            <ComboboxChip>{value}</ComboboxChip>
                        } />
                    <ComboboxChipsInput attr:placeholder="Select frameworks..." />
                </ComboboxChips>
                <ComboboxContent anchor=anchor>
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
    }
}

#[component]
pub fn CCombobox13() -> impl IntoView {
    let anchor = use_combobox_anchor();
    view! {
        <Field class="max-w-xs">
            <Combobox multiple=true auto_highlight=true items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"] default_values=["Next.js", "SvelteKit"] disabled=true>
                <ComboboxChips anchor=anchor>
                    <ComboboxValue each=|value: String| view! {
                            <ComboboxChip>{value}</ComboboxChip>
                        } />
                    <ComboboxChipsInput attr:placeholder="Select frameworks..." />
                </ComboboxChips>
                <ComboboxContent anchor=anchor>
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
    }
}

#[component]
pub fn CCombobox14() -> impl IntoView {
    let anchor = use_combobox_anchor();
    view! {
        <Field class="max-w-xs" attr:data-invalid="true">
            <FieldLabel html_for="combobox-multiple-invalid">"Frameworks"</FieldLabel>
            <Combobox multiple=true auto_highlight=true items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"] default_values=["Next.js", "SvelteKit"]>
                <ComboboxChips anchor=anchor>
                    <ComboboxValue each=|value: String| view! {
                            <ComboboxChip show_remove=true>{value}</ComboboxChip>
                        } />
                    <ComboboxChipsInput id="combobox-multiple-invalid" attr:placeholder="Select frameworks..." attr:aria-invalid="true" />
                </ComboboxChips>
                <ComboboxContent anchor=anchor>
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
            <FieldError errors=vec!["This field is required.".to_string()] />
        </Field>
    }
}

#[component]
pub fn CCombobox15() -> impl IntoView {
    let anchor = use_combobox_anchor();
    view! {
        <Field class="max-w-xs">
            <Combobox multiple=true auto_highlight=true items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"] default_values=["Next.js", "SvelteKit"]>
                <ComboboxChips anchor=anchor>
                    <ComboboxValue each=|value: String| view! {
                            <ComboboxChip show_remove=false>{value}</ComboboxChip>
                        } />
                    <ComboboxChipsInput attr:placeholder="Select frameworks..." />
                </ComboboxChips>
                <ComboboxContent anchor=anchor>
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
    }
}

#[component]
pub fn CCombobox16() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Alex Johnson", "Sarah Chen", "Michael Rodriguez", "Emma Wilson", "David Kim", "Aron Thompson", "James Brown", "Maria Garcia", "Nick Johnson", "Liam Thompson"] default_value="Alex Johnson">
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    <ComboboxValue view=|chosen: Values| match chosen.first() {
                            "Alex Johnson" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback>"AJ"</AvatarFallback>
                                    </Avatar>
                                    <span>"Alex Johnson"</span>
                                </span>
                            }.into_any(),
                            "Sarah Chen" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback>"SC"</AvatarFallback>
                                    </Avatar>
                                    <span>"Sarah Chen"</span>
                                </span>
                            }.into_any(),
                            "Michael Rodriguez" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                        <AvatarFallback>"MR"</AvatarFallback>
                                    </Avatar>
                                    <span>"Michael Rodriguez"</span>
                                </span>
                            }.into_any(),
                            "Emma Wilson" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                        <AvatarFallback>"EW"</AvatarFallback>
                                    </Avatar>
                                    <span>"Emma Wilson"</span>
                                </span>
                            }.into_any(),
                            "David Kim" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                        <AvatarFallback>"DK"</AvatarFallback>
                                    </Avatar>
                                    <span>"David Kim"</span>
                                </span>
                            }.into_any(),
                            "Aron Thompson" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                                        <AvatarFallback>"LT"</AvatarFallback>
                                    </Avatar>
                                    <span>"Aron Thompson"</span>
                                </span>
                            }.into_any(),
                            "James Brown" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                        <AvatarFallback>"JB"</AvatarFallback>
                                    </Avatar>
                                    <span>"James Brown"</span>
                                </span>
                            }.into_any(),
                            "Maria Garcia" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                        <AvatarFallback>"MG"</AvatarFallback>
                                    </Avatar>
                                    <span>"Maria Garcia"</span>
                                </span>
                            }.into_any(),
                            "Nick Johnson" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                                        <AvatarFallback>"NJ"</AvatarFallback>
                                    </Avatar>
                                    <span>"Nick Johnson"</span>
                                </span>
                            }.into_any(),
                            "Liam Thompson" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                                        <AvatarFallback>"LT"</AvatarFallback>
                                    </Avatar>
                                    <span>"Liam Thompson"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Search members..." />
                    <ComboboxEmpty>"No members found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="Alex Johnson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                    <AvatarFallback>"AJ"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Alex Johnson"</ItemTitle>
                                    <ItemDescription>"Software Engineer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Sarah Chen">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Sarah Chen"</ItemTitle>
                                    <ItemDescription>"Product Manager"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Michael Rodriguez">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                    <AvatarFallback>"MR"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Michael Rodriguez"</ItemTitle>
                                    <ItemDescription>"UX Designer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Emma Wilson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                    <AvatarFallback>"EW"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Emma Wilson"</ItemTitle>
                                    <ItemDescription>"Technical Lead"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="David Kim">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                    <AvatarFallback>"DK"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"David Kim"</ItemTitle>
                                    <ItemDescription>"CTO"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Aron Thompson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                                    <AvatarFallback>"LT"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Aron Thompson"</ItemTitle>
                                    <ItemDescription>"Software Engineer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="James Brown">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                    <AvatarFallback>"JB"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"James Brown"</ItemTitle>
                                    <ItemDescription>"Product Manager"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Maria Garcia">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                    <AvatarFallback>"MG"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Maria Garcia"</ItemTitle>
                                    <ItemDescription>"UX Designer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Nick Johnson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                                    <AvatarFallback>"NJ"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Nick Johnson"</ItemTitle>
                                    <ItemDescription>"Technical Lead"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Liam Thompson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                                    <AvatarFallback>"LT"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Liam Thompson"</ItemTitle>
                                    <ItemDescription>"CTO"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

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

#[component]
pub fn CCombobox18() -> impl IntoView {
    let value = RwSignal::new(None::<String>);
    view! {
        <Field class="max-w-xs">
            <Combobox value=Signal::derive(move || value.get().unwrap_or_default()) on_value_change=move |next: String| value.set(Some(next).filter(|v| !v.is_empty())) items=["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"]>
                <ComboboxInput attr:placeholder="Select framework" show_trigger=false show_clear=true>
                    {move || (!value.get().is_some()).then(|| view! {
                            <ComboboxTrigger icon=|| view! {
                                    <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON class="text-muted-foreground pointer-events-none size-4" />
                                } />
                    })}
                </ComboboxInput>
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
    }
}

#[component]
pub fn CCombobox19() -> impl IntoView {
    let anchor = use_combobox_anchor();
    view! {
        <Field class="max-w-xs">
            <Combobox multiple=true items=["Alex Johnson", "Sarah Chen", "Michael Rodriguez", "Emma Wilson", "David Kim", "Aron Thompson", "James Brown", "Maria Garcia", "Nick Johnson", "Liam Thompson"] default_values=["Alex Johnson", "Sarah Chen"]>
                <ComboboxChips anchor=anchor class="has-data-[slot=combobox-chip]:pl-1">
                    <ComboboxValue each=|value: String| match value.as_str() {
                            "Alex Johnson" => view! {
                                <ComboboxChip show_remove=true class="rounded-full gap-1.5">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback class="text-[8px]">"AJ"</AvatarFallback>
                                    </Avatar>
                                    "Alex Johnson"
                                </ComboboxChip>
                            }.into_any(),
                            "Sarah Chen" => view! {
                                <ComboboxChip show_remove=true class="rounded-full gap-1.5">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback class="text-[8px]">"SC"</AvatarFallback>
                                    </Avatar>
                                    "Sarah Chen"
                                </ComboboxChip>
                            }.into_any(),
                            "Michael Rodriguez" => view! {
                                <ComboboxChip show_remove=true class="rounded-full gap-1.5">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                        <AvatarFallback class="text-[8px]">"MR"</AvatarFallback>
                                    </Avatar>
                                    "Michael Rodriguez"
                                </ComboboxChip>
                            }.into_any(),
                            "Emma Wilson" => view! {
                                <ComboboxChip show_remove=true class="rounded-full gap-1.5">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                        <AvatarFallback class="text-[8px]">"EW"</AvatarFallback>
                                    </Avatar>
                                    "Emma Wilson"
                                </ComboboxChip>
                            }.into_any(),
                            "David Kim" => view! {
                                <ComboboxChip show_remove=true class="rounded-full gap-1.5">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                        <AvatarFallback class="text-[8px]">"DK"</AvatarFallback>
                                    </Avatar>
                                    "David Kim"
                                </ComboboxChip>
                            }.into_any(),
                            "Aron Thompson" => view! {
                                <ComboboxChip show_remove=true class="rounded-full gap-1.5">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                                        <AvatarFallback class="text-[8px]">"LT"</AvatarFallback>
                                    </Avatar>
                                    "Aron Thompson"
                                </ComboboxChip>
                            }.into_any(),
                            "James Brown" => view! {
                                <ComboboxChip show_remove=true class="rounded-full gap-1.5">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                        <AvatarFallback class="text-[8px]">"JB"</AvatarFallback>
                                    </Avatar>
                                    "James Brown"
                                </ComboboxChip>
                            }.into_any(),
                            "Maria Garcia" => view! {
                                <ComboboxChip show_remove=true class="rounded-full gap-1.5">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                        <AvatarFallback class="text-[8px]">"MG"</AvatarFallback>
                                    </Avatar>
                                    "Maria Garcia"
                                </ComboboxChip>
                            }.into_any(),
                            "Nick Johnson" => view! {
                                <ComboboxChip show_remove=true class="rounded-full gap-1.5">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                                        <AvatarFallback class="text-[8px]">"NJ"</AvatarFallback>
                                    </Avatar>
                                    "Nick Johnson"
                                </ComboboxChip>
                            }.into_any(),
                            "Liam Thompson" => view! {
                                <ComboboxChip show_remove=true class="rounded-full gap-1.5">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                                        <AvatarFallback class="text-[8px]">"LT"</AvatarFallback>
                                    </Avatar>
                                    "Liam Thompson"
                                </ComboboxChip>
                            }.into_any(),
                            _ => ().into_any(),
                        } />
                    <ComboboxChipsInput attr:placeholder="Add members..." />
                </ComboboxChips>
                <ComboboxContent anchor=anchor class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxEmpty>"No members found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="Alex Johnson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                    <AvatarFallback>"AJ"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Alex Johnson"</ItemTitle>
                                    <ItemDescription>"Software Engineer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Sarah Chen">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Sarah Chen"</ItemTitle>
                                    <ItemDescription>"Product Manager"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Michael Rodriguez">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                    <AvatarFallback>"MR"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Michael Rodriguez"</ItemTitle>
                                    <ItemDescription>"UX Designer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Emma Wilson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                    <AvatarFallback>"EW"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Emma Wilson"</ItemTitle>
                                    <ItemDescription>"Technical Lead"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="David Kim">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                    <AvatarFallback>"DK"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"David Kim"</ItemTitle>
                                    <ItemDescription>"CTO"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Aron Thompson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                                    <AvatarFallback>"LT"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Aron Thompson"</ItemTitle>
                                    <ItemDescription>"Software Engineer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="James Brown">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                    <AvatarFallback>"JB"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"James Brown"</ItemTitle>
                                    <ItemDescription>"Product Manager"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Maria Garcia">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                    <AvatarFallback>"MG"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Maria Garcia"</ItemTitle>
                                    <ItemDescription>"UX Designer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Nick Johnson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                                    <AvatarFallback>"NJ"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Nick Johnson"</ItemTitle>
                                    <ItemDescription>"Technical Lead"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Liam Thompson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                                    <AvatarFallback>"LT"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Liam Thompson"</ItemTitle>
                                    <ItemDescription>"CTO"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

#[component]
pub fn CCombobox20() -> impl IntoView {
    let anchor = use_combobox_anchor();
    view! {
        <Field class="max-w-xs">
            <Combobox multiple=true items=["Alex Johnson", "Sarah Chen", "Michael Rodriguez", "Emma Wilson", "David Kim", "Aron Thompson", "James Brown", "Maria Garcia", "Nick Johnson", "Liam Thompson"] default_values=["Aron Thompson", "Liam Thompson", "Emma Wilson"]>
                <ComboboxChips anchor=anchor class="border-none bg-transparent p-0 shadow-none ring-0 focus-within:ring-0">
                    <ComboboxValue each=|value: String| match value.as_str() {
                            "Alex Johnson" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback class="text-[8px]">"AJ"</AvatarFallback>
                                    </Avatar>
                                    "Alex Johnson"
                                </ComboboxChip>
                            }.into_any(),
                            "Sarah Chen" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback class="text-[8px]">"SC"</AvatarFallback>
                                    </Avatar>
                                    "Sarah Chen"
                                </ComboboxChip>
                            }.into_any(),
                            "Michael Rodriguez" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                        <AvatarFallback class="text-[8px]">"MR"</AvatarFallback>
                                    </Avatar>
                                    "Michael Rodriguez"
                                </ComboboxChip>
                            }.into_any(),
                            "Emma Wilson" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                        <AvatarFallback class="text-[8px]">"EW"</AvatarFallback>
                                    </Avatar>
                                    "Emma Wilson"
                                </ComboboxChip>
                            }.into_any(),
                            "David Kim" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                        <AvatarFallback class="text-[8px]">"DK"</AvatarFallback>
                                    </Avatar>
                                    "David Kim"
                                </ComboboxChip>
                            }.into_any(),
                            "Aron Thompson" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                                        <AvatarFallback class="text-[8px]">"LT"</AvatarFallback>
                                    </Avatar>
                                    "Aron Thompson"
                                </ComboboxChip>
                            }.into_any(),
                            "James Brown" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                        <AvatarFallback class="text-[8px]">"JB"</AvatarFallback>
                                    </Avatar>
                                    "James Brown"
                                </ComboboxChip>
                            }.into_any(),
                            "Maria Garcia" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                        <AvatarFallback class="text-[8px]">"MG"</AvatarFallback>
                                    </Avatar>
                                    "Maria Garcia"
                                </ComboboxChip>
                            }.into_any(),
                            "Nick Johnson" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                                        <AvatarFallback class="text-[8px]">"NJ"</AvatarFallback>
                                    </Avatar>
                                    "Nick Johnson"
                                </ComboboxChip>
                            }.into_any(),
                            "Liam Thompson" => view! {
                                <ComboboxChip show_remove=true class="bg-background rounded-full inline-flex h-auto items-center gap-1.5 border py-0.5 pl-2 shadow-xs **:data-[slot=combobox-chip-remove]:mr-0.5 **:data-[slot=combobox-chip-remove]:bg-transparent">
                                    <Avatar class="size-4">
                                        <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                                        <AvatarFallback class="text-[8px]">"LT"</AvatarFallback>
                                    </Avatar>
                                    "Liam Thompson"
                                </ComboboxChip>
                            }.into_any(),
                            _ => ().into_any(),
                        } />
                    <ComboboxChipsInput attr:placeholder="Add members..." class="bg-transparent" />
                </ComboboxChips>
                <ComboboxContent anchor=anchor class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxEmpty>"No members found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="Alex Johnson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                    <AvatarFallback>"AJ"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Alex Johnson"</ItemTitle>
                                    <ItemDescription>"Software Engineer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Sarah Chen">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Sarah Chen"</ItemTitle>
                                    <ItemDescription>"Product Manager"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Michael Rodriguez">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                    <AvatarFallback>"MR"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Michael Rodriguez"</ItemTitle>
                                    <ItemDescription>"UX Designer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Emma Wilson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                    <AvatarFallback>"EW"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Emma Wilson"</ItemTitle>
                                    <ItemDescription>"Technical Lead"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="David Kim">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                    <AvatarFallback>"DK"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"David Kim"</ItemTitle>
                                    <ItemDescription>"CTO"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Aron Thompson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                                    <AvatarFallback>"LT"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Aron Thompson"</ItemTitle>
                                    <ItemDescription>"Software Engineer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="James Brown">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                                    <AvatarFallback>"JB"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"James Brown"</ItemTitle>
                                    <ItemDescription>"Product Manager"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Maria Garcia">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                                    <AvatarFallback>"MG"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Maria Garcia"</ItemTitle>
                                    <ItemDescription>"UX Designer"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Nick Johnson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                                    <AvatarFallback>"NJ"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Nick Johnson"</ItemTitle>
                                    <ItemDescription>"Technical Lead"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                        <ComboboxItem value="Liam Thompson">
                            <Item size=ItemSize::Xs class="p-0">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                                    <AvatarFallback>"LT"</AvatarFallback>
                                </Avatar>
                                <ItemContent>
                                    <ItemTitle class="whitespace-nowrap">"Liam Thompson"</ItemTitle>
                                    <ItemDescription>"CTO"</ItemDescription>
                                </ItemContent>
                            </Item>
                        </ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

#[component]
pub fn CCombobox21() -> impl IntoView {
    let status = RwSignal::new(Some("Planned".to_string()));
    view! {
        <Field class="max-w-xs">
            <Combobox items=["Backlog", "Planned", "In Progress", "Paused", "Completed", "Cancelled"] value=Signal::derive(move || status.get().unwrap_or_default()) on_value_change=move |next: String| status.set(Some(next).filter(|v| !v.is_empty())) auto_highlight=true>
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    <ComboboxValue view=|chosen: Values| match chosen.first() {
                            "Backlog" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::CIRCLE_DOT_ICON class=cn!("text-muted-foreground/70! **:text-muted-foreground/70! size-4 shrink-0") />
                                    <span class="truncate">"Backlog"</span>
                                </span>
                            }.into_any(),
                            "Planned" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::CIRCLE_ICON class=cn!("text-foreground/70! [&_*]:text-foreground/70! size-4 shrink-0") />
                                    <span class="truncate">"Planned"</span>
                                </span>
                            }.into_any(),
                            "In Progress" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::CIRCLE_DOT_ICON class=cn!("size-4 shrink-0 text-sky-500! [&_*]:text-sky-500!") />
                                    <span class="truncate">"In Progress"</span>
                                </span>
                            }.into_any(),
                            "Paused" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::PAUSE_CIRCLE_ICON class=cn!("size-4 shrink-0 text-amber-500! [&_*]:text-amber-500!") />
                                    <span class="truncate">"Paused"</span>
                                </span>
                            }.into_any(),
                            "Completed" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::CIRCLE_CHECK_ICON class=cn!("size-4 shrink-0 text-emerald-500! [&_*]:text-emerald-500!") />
                                    <span class="truncate">"Completed"</span>
                                </span>
                            }.into_any(),
                            "Cancelled" => view! {
                                <span class=cn!("flex min-w-0 items-center gap-2")>
                                    <Icon icon=lucide::CIRCLE_XICON class=cn!("text-muted-foreground! [&_*]:text-muted-foreground! size-4 shrink-0") />
                                    <span class="truncate">"Cancelled"</span>
                                </span>
                            }.into_any(),
                            _ => view! {
                                <span class="text-muted-foreground">"Set status"</span>
                            }.into_any(),
                        } placeholder="Set status" />
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Change status" class="mb-1" />
                    <ComboboxEmpty>"No statuses found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="Backlog">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::CIRCLE_DOT_ICON class=cn!("text-muted-foreground/70! **:text-muted-foreground/70! size-4 shrink-0") />
                                <span class="truncate">"Backlog"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxItem value="Planned">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::CIRCLE_ICON class=cn!("text-foreground/70! [&_*]:text-foreground/70! size-4 shrink-0") />
                                <span class="truncate">"Planned"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxItem value="In Progress">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::CIRCLE_DOT_ICON class=cn!("size-4 shrink-0 text-sky-500! [&_*]:text-sky-500!") />
                                <span class="truncate">"In Progress"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxItem value="Paused">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::PAUSE_CIRCLE_ICON class=cn!("size-4 shrink-0 text-amber-500! [&_*]:text-amber-500!") />
                                <span class="truncate">"Paused"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxItem value="Completed">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::CIRCLE_CHECK_ICON class=cn!("size-4 shrink-0 text-emerald-500! [&_*]:text-emerald-500!") />
                                <span class="truncate">"Completed"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxItem value="Cancelled">
                            <span class=cn!("flex min-w-0 items-center gap-2")>
                                <Icon icon=lucide::CIRCLE_XICON class=cn!("text-muted-foreground! [&_*]:text-muted-foreground! size-4 shrink-0") />
                                <span class="truncate">"Cancelled"</span>
                            </span>
                        </ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}

#[component]
pub fn CCombobox23() -> impl IntoView {
    let lead = RwSignal::new(Some("No lead".to_string()));
    view! {
        <Field class="max-w-xs">
            <Combobox items=["No lead", "Shuhrat Saipov", "Nadia Karimova", "Bekzod Rakhimov", "Lina Bauer", "Omar Haddad", "Priya Nand", "Kenji Watan", "Ava Sinclair", "Nia Okafor", "Matteo Sosa", "Salma Rahman", "Jonas Meyer"] value=Signal::derive(move || lead.get().unwrap_or_default()) on_value_change=move |next: String| lead.set(Some(next).filter(|v| !v.is_empty())) auto_highlight=true>
                <ComboboxTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full justify-between font-normal")>
                    <ComboboxValue view=|chosen: Values| match chosen.first() {
                            "No lead" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Icon icon=lucide::USER_ICON class=cn!("size-4 shrink-0", "text-muted-foreground") />
                                    <span class="truncate">"No lead"</span>
                                </span>
                            }.into_any(),
                            "Shuhrat Saipov" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80" alt="Shuhrat Saipov" />
                                        <AvatarFallback class="text-[9px]">"SS"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Shuhrat Saipov"</span>
                                </span>
                            }.into_any(),
                            "Nadia Karimova" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Nadia Karimova" />
                                        <AvatarFallback class="text-[9px]">"NK"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Nadia Karimova"</span>
                                </span>
                            }.into_any(),
                            "Bekzod Rakhimov" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1506794778202-cad84cf45f1d?w=96&h=96&dpr=2&q=80" alt="Bekzod Rakhimov" />
                                        <AvatarFallback class="text-[9px]">"BR"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Bekzod Rakhimov"</span>
                                </span>
                            }.into_any(),
                            "Lina Bauer" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1517841905240-472988babdf9?w=96&h=96&dpr=2&q=80" alt="Lina Bauer" />
                                        <AvatarFallback class="text-[9px]">"LB"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Lina Bauer"</span>
                                </span>
                            }.into_any(),
                            "Omar Haddad" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1504593811423-6dd665756598?w=96&h=96&dpr=2&q=80" alt="Omar Haddad" />
                                        <AvatarFallback class="text-[9px]">"OH"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Omar Haddad"</span>
                                </span>
                            }.into_any(),
                            "Priya Nand" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1488426862026-3ee34a7d66df?w=96&h=96&dpr=2&q=80" alt="Priya Nand" />
                                        <AvatarFallback class="text-[9px]">"PN"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Priya Nand"</span>
                                </span>
                            }.into_any(),
                            "Kenji Watan" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1504257432389-52343af06ae3?w=96&h=96&dpr=2&q=80" alt="Kenji Watan" />
                                        <AvatarFallback class="text-[9px]">"KW"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Kenji Watan"</span>
                                </span>
                            }.into_any(),
                            "Ava Sinclair" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1544005313-94ddf0286df2?w=96&h=96&dpr=2&q=80" alt="Ava Sinclair" />
                                        <AvatarFallback class="text-[9px]">"AS"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Ava Sinclair"</span>
                                </span>
                            }.into_any(),
                            "Nia Okafor" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1531123897727-8f129e1688ce?w=96&h=96&dpr=2&q=80" alt="Nia Okafor" />
                                        <AvatarFallback class="text-[9px]">"NO"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Nia Okafor"</span>
                                </span>
                            }.into_any(),
                            "Matteo Sosa" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1506795660185-2f0c6a1c7f6c?w=96&h=96&dpr=2&q=80" alt="Matteo Sosa" />
                                        <AvatarFallback class="text-[9px]">"MS"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Matteo Sosa"</span>
                                </span>
                            }.into_any(),
                            "Salma Rahman" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1524504388940-b1c1722653e1?w=96&h=96&dpr=2&q=80" alt="Salma Rahman" />
                                        <AvatarFallback class="text-[9px]">"SR"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Salma Rahman"</span>
                                </span>
                            }.into_any(),
                            "Jonas Meyer" => view! {
                                <span class="flex min-w-0 items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80" alt="Jonas Meyer" />
                                        <AvatarFallback class="text-[9px]">"JM"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Jonas Meyer"</span>
                                </span>
                            }.into_any(),
                            _ => view! {
                                <span class="text-muted-foreground">"No lead"</span>
                            }.into_any(),
                        } placeholder="No lead" />
                </ComboboxTrigger>
                <ComboboxContent class="max-w-(--anchor-width) min-w-(--anchor-width)">
                    <ComboboxInput show_trigger=false attr:placeholder="Select lead" class="mb-1" />
                    <ComboboxEmpty>"No team members found."</ComboboxEmpty>
                    <ComboboxList filter=false>
                        <ComboboxItem value="No lead">
                            <span class="flex min-w-0 items-center gap-2">
                                <Icon icon=lucide::USER_ICON class=cn!("size-4 shrink-0", "text-muted-foreground") />
                                <span class="truncate">"No lead"</span>
                            </span>
                        </ComboboxItem>
                        <ComboboxGroup items=["Shuhrat Saipov", "Nadia Karimova", "Bekzod Rakhimov", "Lina Bauer", "Omar Haddad", "Priya Nand", "Kenji Watan", "Ava Sinclair", "Nia Okafor", "Matteo Sosa", "Salma Rahman", "Jonas Meyer"]>
                            <ComboboxLabel>"Team members"</ComboboxLabel>
                            <ComboboxCollection>
                                <ComboboxItem value="Shuhrat Saipov">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80" alt="Shuhrat Saipov" />
                                                <AvatarFallback class="text-[9px]">"SS"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Shuhrat Saipov"</span>
                                                <span class="text-muted-foreground font-normal">"(You)"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Nadia Karimova">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Nadia Karimova" />
                                                <AvatarFallback class="text-[9px]">"NK"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Nadia Karimova"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Bekzod Rakhimov">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1506794778202-cad84cf45f1d?w=96&h=96&dpr=2&q=80" alt="Bekzod Rakhimov" />
                                                <AvatarFallback class="text-[9px]">"BR"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Bekzod Rakhimov"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Lina Bauer">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1517841905240-472988babdf9?w=96&h=96&dpr=2&q=80" alt="Lina Bauer" />
                                                <AvatarFallback class="text-[9px]">"LB"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Lina Bauer"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Omar Haddad">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1504593811423-6dd665756598?w=96&h=96&dpr=2&q=80" alt="Omar Haddad" />
                                                <AvatarFallback class="text-[9px]">"OH"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Omar Haddad"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Priya Nand">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1488426862026-3ee34a7d66df?w=96&h=96&dpr=2&q=80" alt="Priya Nand" />
                                                <AvatarFallback class="text-[9px]">"PN"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Priya Nand"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Kenji Watan">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1504257432389-52343af06ae3?w=96&h=96&dpr=2&q=80" alt="Kenji Watan" />
                                                <AvatarFallback class="text-[9px]">"KW"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Kenji Watan"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Ava Sinclair">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1544005313-94ddf0286df2?w=96&h=96&dpr=2&q=80" alt="Ava Sinclair" />
                                                <AvatarFallback class="text-[9px]">"AS"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Ava Sinclair"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Nia Okafor">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1531123897727-8f129e1688ce?w=96&h=96&dpr=2&q=80" alt="Nia Okafor" />
                                                <AvatarFallback class="text-[9px]">"NO"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Nia Okafor"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Matteo Sosa">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1506795660185-2f0c6a1c7f6c?w=96&h=96&dpr=2&q=80" alt="Matteo Sosa" />
                                                <AvatarFallback class="text-[9px]">"MS"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Matteo Sosa"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Salma Rahman">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1524504388940-b1c1722653e1?w=96&h=96&dpr=2&q=80" alt="Salma Rahman" />
                                                <AvatarFallback class="text-[9px]">"SR"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Salma Rahman"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                                <ComboboxItem value="Jonas Meyer">
                                    <Item size=ItemSize::Xs class="p-0">
                                        <ItemMedia>
                                            <Avatar class="size-5">
                                                <AvatarImage src="https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80" alt="Jonas Meyer" />
                                                <AvatarFallback class="text-[9px]">"JM"</AvatarFallback>
                                            </Avatar>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle class="gap-1 whitespace-nowrap">
                                                <span>"Jonas Meyer"</span>
                                            </ItemTitle>
                                        </ItemContent>
                                    </Item>
                                </ComboboxItem>
                            </ComboboxCollection>
                        </ComboboxGroup>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}
