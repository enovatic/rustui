use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CFileType7() -> impl IntoView {
    view! {
        <ItemGroup attr:aria-label="Attachments" class="mx-auto w-full max-w-md">
            <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                <ItemMedia>
                    <FileType r#type=get_file_type("master-services-agreement-signed.pdf") variant=FileTypeVariant::Light attr:aria-hidden="true" />
                </ItemMedia>
                <ItemContent class="min-w-0">
                    <ItemTitle class="max-w-full">
                        <span class="truncate" title="master-services-agreement-signed.pdf">
                            "master-services-agreement-signed.pdf"
                        </span>
                    </ItemTitle>
                    <ItemDescription>
                        "2.1 MB"
                        <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                        <time datetime="2026-10-06">"Oct 6"</time>
                    </ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button r#type="button" variant=ButtonVariant::Ghost size=ButtonSize::IconSm attr:aria-label="Download master-services-agreement-signed.pdf">
                        <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
                    </Button>
                </ItemActions>
            </Item>
            <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                <ItemMedia>
                    <FileType r#type=get_file_type("q3-board-deck.pptx") variant=FileTypeVariant::Light attr:aria-hidden="true" />
                </ItemMedia>
                <ItemContent class="min-w-0">
                    <ItemTitle class="max-w-full">
                        <span class="truncate" title="q3-board-deck.pptx">"q3-board-deck.pptx"</span>
                    </ItemTitle>
                    <ItemDescription>
                        "18.4 MB"
                        <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                        <time datetime="2026-10-02">"Oct 2"</time>
                    </ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button r#type="button" variant=ButtonVariant::Ghost size=ButtonSize::IconSm attr:aria-label="Download q3-board-deck.pptx">
                        <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
                    </Button>
                </ItemActions>
            </Item>
            <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                <ItemMedia>
                    <FileType r#type=get_file_type("revenue-forecast-2027.xlsx") variant=FileTypeVariant::Light attr:aria-hidden="true" />
                </ItemMedia>
                <ItemContent class="min-w-0">
                    <ItemTitle class="max-w-full">
                        <span class="truncate" title="revenue-forecast-2027.xlsx">
                            "revenue-forecast-2027.xlsx"
                        </span>
                    </ItemTitle>
                    <ItemDescription>
                        "860 KB"
                        <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                        <time datetime="2026-09-29">"Sep 29"</time>
                    </ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button r#type="button" variant=ButtonVariant::Ghost size=ButtonSize::IconSm attr:aria-label="Download revenue-forecast-2027.xlsx">
                        <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
                    </Button>
                </ItemActions>
            </Item>
            <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                <ItemMedia>
                    <FileType r#type=get_file_type("launch-brief.docx") variant=FileTypeVariant::Light attr:aria-hidden="true" />
                </ItemMedia>
                <ItemContent class="min-w-0">
                    <ItemTitle class="max-w-full">
                        <span class="truncate" title="launch-brief.docx">"launch-brief.docx"</span>
                    </ItemTitle>
                    <ItemDescription>
                        "312 KB"
                        <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                        <time datetime="2026-09-24">"Sep 24"</time>
                    </ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button r#type="button" variant=ButtonVariant::Ghost size=ButtonSize::IconSm attr:aria-label="Download launch-brief.docx">
                        <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
                    </Button>
                </ItemActions>
            </Item>
            <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                <ItemMedia>
                    <FileType r#type=get_file_type("product-demo.mp4") variant=FileTypeVariant::Light attr:aria-hidden="true" />
                </ItemMedia>
                <ItemContent class="min-w-0">
                    <ItemTitle class="max-w-full">
                        <span class="truncate" title="product-demo.mp4">"product-demo.mp4"</span>
                    </ItemTitle>
                    <ItemDescription>
                        "64.2 MB"
                        <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                        <time datetime="2026-09-18">"Sep 18"</time>
                    </ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button r#type="button" variant=ButtonVariant::Ghost size=ButtonSize::IconSm attr:aria-label="Download product-demo.mp4">
                        <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
                    </Button>
                </ItemActions>
            </Item>
        </ItemGroup>
    }
}
