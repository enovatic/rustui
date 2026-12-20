use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggleGroup9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup multiple=true orientation=Orientation::Vertical spacing=1.0 default_value=["wifi", "bluetooth"]>
                <ToggleGroupItem value="wifi" attr:aria-label="Wi-Fi" class="w-full">
                    <Icon icon=lucide::WIFI_ICON />
                    "Wi-Fi"
                </ToggleGroupItem>
                <ToggleGroupItem value="bluetooth" attr:aria-label="Bluetooth" class="w-full">
                    <Icon icon=lucide::BLUETOOTH_ICON />
                    "Bluetooth"
                </ToggleGroupItem>
                <ToggleGroupItem value="airplane" attr:aria-label="Airplane Mode" class="w-full">
                    <Icon icon=lucide::PLANE_ICON />
                    "Airplane Mode"
                </ToggleGroupItem>
                <ToggleGroupItem value="location" attr:aria-label="Location" class="w-full">
                    <Icon icon=lucide::MAP_PIN_ICON />
                    "Location"
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
