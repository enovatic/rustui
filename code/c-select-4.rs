use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect4() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select an item"), ("item-0", "Item 0"), ("item-1", "Item 1"), ("item-2", "Item 2"), ("item-3", "Item 3"), ("item-4", "Item 4"), ("item-5", "Item 5"), ("item-6", "Item 6"), ("item-7", "Item 7"), ("item-8", "Item 8"), ("item-9", "Item 9"), ("item-10", "Item 10"), ("item-11", "Item 11"), ("item-12", "Item 12"), ("item-13", "Item 13"), ("item-14", "Item 14"), ("item-15", "Item 15"), ("item-16", "Item 16"), ("item-17", "Item 17"), ("item-18", "Item 18"), ("item-19", "Item 19"), ("item-20", "Item 20"), ("item-21", "Item 21"), ("item-22", "Item 22"), ("item-23", "Item 23"), ("item-24", "Item 24"), ("item-25", "Item 25"), ("item-26", "Item 26"), ("item-27", "Item 27"), ("item-28", "Item 28"), ("item-29", "Item 29"), ("item-30", "Item 30"), ("item-31", "Item 31"), ("item-32", "Item 32"), ("item-33", "Item 33"), ("item-34", "Item 34"), ("item-35", "Item 35"), ("item-36", "Item 36"), ("item-37", "Item 37"), ("item-38", "Item 38"), ("item-39", "Item 39"), ("item-40", "Item 40"), ("item-41", "Item 41"), ("item-42", "Item 42"), ("item-43", "Item 43"), ("item-44", "Item 44"), ("item-45", "Item 45"), ("item-46", "Item 46"), ("item-47", "Item 47"), ("item-48", "Item 48"), ("item-49", "Item 49"), ("item-50", "Item 50"), ("item-51", "Item 51"), ("item-52", "Item 52"), ("item-53", "Item 53"), ("item-54", "Item 54"), ("item-55", "Item 55"), ("item-56", "Item 56"), ("item-57", "Item 57"), ("item-58", "Item 58"), ("item-59", "Item 59"), ("item-60", "Item 60"), ("item-61", "Item 61"), ("item-62", "Item 62"), ("item-63", "Item 63"), ("item-64", "Item 64"), ("item-65", "Item 65"), ("item-66", "Item 66"), ("item-67", "Item 67"), ("item-68", "Item 68"), ("item-69", "Item 69"), ("item-70", "Item 70"), ("item-71", "Item 71"), ("item-72", "Item 72"), ("item-73", "Item 73"), ("item-74", "Item 74"), ("item-75", "Item 75"), ("item-76", "Item 76"), ("item-77", "Item 77"), ("item-78", "Item 78"), ("item-79", "Item 79"), ("item-80", "Item 80"), ("item-81", "Item 81"), ("item-82", "Item 82"), ("item-83", "Item 83"), ("item-84", "Item 84"), ("item-85", "Item 85"), ("item-86", "Item 86"), ("item-87", "Item 87"), ("item-88", "Item 88"), ("item-89", "Item 89"), ("item-90", "Item 90"), ("item-91", "Item 91"), ("item-92", "Item 92"), ("item-93", "Item 93"), ("item-94", "Item 94"), ("item-95", "Item 95"), ("item-96", "Item 96"), ("item-97", "Item 97"), ("item-98", "Item 98"), ("item-99", "Item 99")]>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    <SelectGroup>
                        <SelectItem>"Select an item"</SelectItem>
                        <SelectItem value="item-0">"Item 0"</SelectItem>
                        <SelectItem value="item-1">"Item 1"</SelectItem>
                        <SelectItem value="item-2">"Item 2"</SelectItem>
                        <SelectItem value="item-3">"Item 3"</SelectItem>
                        <SelectItem value="item-4">"Item 4"</SelectItem>
                        <SelectItem value="item-5">"Item 5"</SelectItem>
                        <SelectItem value="item-6">"Item 6"</SelectItem>
                        <SelectItem value="item-7">"Item 7"</SelectItem>
                        <SelectItem value="item-8">"Item 8"</SelectItem>
                        <SelectItem value="item-9">"Item 9"</SelectItem>
                        <SelectItem value="item-10">"Item 10"</SelectItem>
                        <SelectItem value="item-11">"Item 11"</SelectItem>
                        <SelectItem value="item-12">"Item 12"</SelectItem>
                        <SelectItem value="item-13">"Item 13"</SelectItem>
                        <SelectItem value="item-14">"Item 14"</SelectItem>
                        <SelectItem value="item-15">"Item 15"</SelectItem>
                        <SelectItem value="item-16">"Item 16"</SelectItem>
                        <SelectItem value="item-17">"Item 17"</SelectItem>
                        <SelectItem value="item-18">"Item 18"</SelectItem>
                        <SelectItem value="item-19">"Item 19"</SelectItem>
                        <SelectItem value="item-20">"Item 20"</SelectItem>
                        <SelectItem value="item-21">"Item 21"</SelectItem>
                        <SelectItem value="item-22">"Item 22"</SelectItem>
                        <SelectItem value="item-23">"Item 23"</SelectItem>
                        <SelectItem value="item-24">"Item 24"</SelectItem>
                        <SelectItem value="item-25">"Item 25"</SelectItem>
                        <SelectItem value="item-26">"Item 26"</SelectItem>
                        <SelectItem value="item-27">"Item 27"</SelectItem>
                        <SelectItem value="item-28">"Item 28"</SelectItem>
                        <SelectItem value="item-29">"Item 29"</SelectItem>
                        <SelectItem value="item-30">"Item 30"</SelectItem>
                        <SelectItem value="item-31">"Item 31"</SelectItem>
                        <SelectItem value="item-32">"Item 32"</SelectItem>
                        <SelectItem value="item-33">"Item 33"</SelectItem>
                        <SelectItem value="item-34">"Item 34"</SelectItem>
                        <SelectItem value="item-35">"Item 35"</SelectItem>
                        <SelectItem value="item-36">"Item 36"</SelectItem>
                        <SelectItem value="item-37">"Item 37"</SelectItem>
                        <SelectItem value="item-38">"Item 38"</SelectItem>
                        <SelectItem value="item-39">"Item 39"</SelectItem>
                        <SelectItem value="item-40">"Item 40"</SelectItem>
                        <SelectItem value="item-41">"Item 41"</SelectItem>
                        <SelectItem value="item-42">"Item 42"</SelectItem>
                        <SelectItem value="item-43">"Item 43"</SelectItem>
                        <SelectItem value="item-44">"Item 44"</SelectItem>
                        <SelectItem value="item-45">"Item 45"</SelectItem>
                        <SelectItem value="item-46">"Item 46"</SelectItem>
                        <SelectItem value="item-47">"Item 47"</SelectItem>
                        <SelectItem value="item-48">"Item 48"</SelectItem>
                        <SelectItem value="item-49">"Item 49"</SelectItem>
                        <SelectItem value="item-50">"Item 50"</SelectItem>
                        <SelectItem value="item-51">"Item 51"</SelectItem>
                        <SelectItem value="item-52">"Item 52"</SelectItem>
                        <SelectItem value="item-53">"Item 53"</SelectItem>
                        <SelectItem value="item-54">"Item 54"</SelectItem>
                        <SelectItem value="item-55">"Item 55"</SelectItem>
                        <SelectItem value="item-56">"Item 56"</SelectItem>
                        <SelectItem value="item-57">"Item 57"</SelectItem>
                        <SelectItem value="item-58">"Item 58"</SelectItem>
                        <SelectItem value="item-59">"Item 59"</SelectItem>
                        <SelectItem value="item-60">"Item 60"</SelectItem>
                        <SelectItem value="item-61">"Item 61"</SelectItem>
                        <SelectItem value="item-62">"Item 62"</SelectItem>
                        <SelectItem value="item-63">"Item 63"</SelectItem>
                        <SelectItem value="item-64">"Item 64"</SelectItem>
                        <SelectItem value="item-65">"Item 65"</SelectItem>
                        <SelectItem value="item-66">"Item 66"</SelectItem>
                        <SelectItem value="item-67">"Item 67"</SelectItem>
                        <SelectItem value="item-68">"Item 68"</SelectItem>
                        <SelectItem value="item-69">"Item 69"</SelectItem>
                        <SelectItem value="item-70">"Item 70"</SelectItem>
                        <SelectItem value="item-71">"Item 71"</SelectItem>
                        <SelectItem value="item-72">"Item 72"</SelectItem>
                        <SelectItem value="item-73">"Item 73"</SelectItem>
                        <SelectItem value="item-74">"Item 74"</SelectItem>
                        <SelectItem value="item-75">"Item 75"</SelectItem>
                        <SelectItem value="item-76">"Item 76"</SelectItem>
                        <SelectItem value="item-77">"Item 77"</SelectItem>
                        <SelectItem value="item-78">"Item 78"</SelectItem>
                        <SelectItem value="item-79">"Item 79"</SelectItem>
                        <SelectItem value="item-80">"Item 80"</SelectItem>
                        <SelectItem value="item-81">"Item 81"</SelectItem>
                        <SelectItem value="item-82">"Item 82"</SelectItem>
                        <SelectItem value="item-83">"Item 83"</SelectItem>
                        <SelectItem value="item-84">"Item 84"</SelectItem>
                        <SelectItem value="item-85">"Item 85"</SelectItem>
                        <SelectItem value="item-86">"Item 86"</SelectItem>
                        <SelectItem value="item-87">"Item 87"</SelectItem>
                        <SelectItem value="item-88">"Item 88"</SelectItem>
                        <SelectItem value="item-89">"Item 89"</SelectItem>
                        <SelectItem value="item-90">"Item 90"</SelectItem>
                        <SelectItem value="item-91">"Item 91"</SelectItem>
                        <SelectItem value="item-92">"Item 92"</SelectItem>
                        <SelectItem value="item-93">"Item 93"</SelectItem>
                        <SelectItem value="item-94">"Item 94"</SelectItem>
                        <SelectItem value="item-95">"Item 95"</SelectItem>
                        <SelectItem value="item-96">"Item 96"</SelectItem>
                        <SelectItem value="item-97">"Item 97"</SelectItem>
                        <SelectItem value="item-98">"Item 98"</SelectItem>
                        <SelectItem value="item-99">"Item 99"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
