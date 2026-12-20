use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSelect32() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="documents" items=[("documents", "Documents"), ("images", "Images"), ("archives", "Archives")]>
                <SelectTrigger class="w-[200px]">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "documents" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::FILE_TEXT_ICON class="size-4" />
                                    <span>"Documents"</span>
                                </span>
                            }.into_any(),
                            "images" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::IMAGE_ICON class="size-4" />
                                    <span>"Images"</span>
                                </span>
                            }.into_any(),
                            "archives" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::ARCHIVE_ICON class="size-4" />
                                    <span>"Archives"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="documents">
                            <span class="flex items-center gap-2">
                                <Icon icon=lucide::FILE_TEXT_ICON class="size-4" />
                                <span>"Documents"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="images">
                            <span class="flex items-center gap-2">
                                <Icon icon=lucide::IMAGE_ICON class="size-4" />
                                <span>"Images"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="archives">
                            <span class="flex items-center gap-2">
                                <Icon icon=lucide::ARCHIVE_ICON class="size-4" />
                                <span>"Archives"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
