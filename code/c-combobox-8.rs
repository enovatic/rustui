use leptos::prelude::*;
use rustui::*;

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
