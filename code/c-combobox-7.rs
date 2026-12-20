use leptos::prelude::*;
use rustui::*;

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
