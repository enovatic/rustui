// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/file-type (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CFileType1() -> impl IntoView {
    view! {
        <div class="mx-auto grid w-fit grid-cols-5 gap-x-4 gap-y-6">
            <FileType r#type="pdf" />
            <FileType r#type="docx" />
            <FileType r#type="xlsx" />
            <FileType r#type="pptx" />
            <FileType r#type="jpg" />
            <FileType r#type="mp4" />
            <FileType r#type="mp3" />
            <FileType r#type="zip" />
            <FileType r#type="fig" />
            <FileType r#type="html" />
        </div>
    }
}

#[component]
pub fn CFileType2() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-fit flex-col gap-5">
            <div class="flex flex-col gap-2.5">
                <span class="text-muted-foreground text-xs capitalize">"outline"</span>
                <div class="flex gap-4">
                    <FileType r#type="pdf" variant=FileTypeVariant::Outline />
                    <FileType r#type="docx" variant=FileTypeVariant::Outline />
                    <FileType r#type="xlsx" variant=FileTypeVariant::Outline />
                    <FileType r#type="jpg" variant=FileTypeVariant::Outline />
                    <FileType r#type="zip" variant=FileTypeVariant::Outline />
                </div>
            </div>
            <div class="flex flex-col gap-2.5">
                <span class="text-muted-foreground text-xs capitalize">"solid"</span>
                <div class="flex gap-4">
                    <FileType r#type="pdf" variant=FileTypeVariant::Solid />
                    <FileType r#type="docx" variant=FileTypeVariant::Solid />
                    <FileType r#type="xlsx" variant=FileTypeVariant::Solid />
                    <FileType r#type="jpg" variant=FileTypeVariant::Solid />
                    <FileType r#type="zip" variant=FileTypeVariant::Solid />
                </div>
            </div>
            <div class="flex flex-col gap-2.5">
                <span class="text-muted-foreground text-xs capitalize">"light"</span>
                <div class="flex gap-4">
                    <FileType r#type="pdf" variant=FileTypeVariant::Light />
                    <FileType r#type="docx" variant=FileTypeVariant::Light />
                    <FileType r#type="xlsx" variant=FileTypeVariant::Light />
                    <FileType r#type="jpg" variant=FileTypeVariant::Light />
                    <FileType r#type="zip" variant=FileTypeVariant::Light />
                </div>
            </div>
            <div class="flex flex-col gap-2.5">
                <span class="text-muted-foreground text-xs capitalize">"mono"</span>
                <div class="flex gap-4">
                    <FileType r#type="pdf" variant=FileTypeVariant::Mono />
                    <FileType r#type="docx" variant=FileTypeVariant::Mono />
                    <FileType r#type="xlsx" variant=FileTypeVariant::Mono />
                    <FileType r#type="jpg" variant=FileTypeVariant::Mono />
                    <FileType r#type="zip" variant=FileTypeVariant::Mono />
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn CFileType3() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-fit items-end gap-6">
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Mini />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"mini"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "18"
                        {"px"}
                    </span>
                </span>
            </div>
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Xs />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"xs"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "24"
                        {"px"}
                    </span>
                </span>
            </div>
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Sm />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"sm"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "32"
                        {"px"}
                    </span>
                </span>
            </div>
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Default />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"default"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "40"
                        {"px"}
                    </span>
                </span>
            </div>
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Lg />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"lg"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "48"
                        {"px"}
                    </span>
                </span>
            </div>
            <div class="flex flex-col items-center gap-3">
                <FileType r#type="pdf" size=FileTypeSize::Xl />
                <span class="flex w-0 flex-col items-center text-xs whitespace-nowrap">
                    <span class="font-medium">"xl"</span>
                    <span class="text-muted-foreground tabular-nums">
                        "56"
                        {"px"}
                    </span>
                </span>
            </div>
        </div>
    }
}

#[component]
pub fn CFileType4() -> impl IntoView {
    view! {
        <ul class="mx-auto flex max-w-lg flex-wrap justify-center gap-x-1 gap-y-5">
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="archive" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"archive"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="audio" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"audio"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="code" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"code"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="design" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"design"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="document" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"document"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="executable" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"executable"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="folder" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"folder"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="font" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"font"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="image" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"image"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="presentation" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"presentation"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="spreadsheet" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"spreadsheet"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="video" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"video"</span>
            </li>
            <li class="flex w-22 flex-col items-center gap-2">
                <FileType r#type="empty" attr:aria-hidden="true" />
                <span class="text-muted-foreground text-xs capitalize">"empty"</span>
            </li>
        </ul>
    }
}

#[component]
pub fn CFileType5() -> impl IntoView {
    view! {
        <Tabs default_value="outline" class="w-full">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <TabsList attr:aria-label="Variant">
                    <TabsTrigger value="outline">"Outline"</TabsTrigger>
                    <TabsTrigger value="solid">"Solid"</TabsTrigger>
                    <TabsTrigger value="light">"Light"</TabsTrigger>
                    <TabsTrigger value="mono">"Mono"</TabsTrigger>
                </TabsList>
                <p class="text-muted-foreground text-sm">
                    "171"
                    {" extensions in "}
                    {"11"}
                    {" "}
                    {"families"}
                </p>
            </div>
            <TabsContent value="outline">
                <div class="@container">
                    <div class="divide-y">
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Documents"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "14"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="pdf" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="doc" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="docx" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="odt" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="rtf" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="pages" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="txt" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="md" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="log" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="mdx" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="mdc" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="eml" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="srt" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="vtt" variant=FileTypeVariant::Outline />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Spreadsheets"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "10"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="xls" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="xlsx" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="xlsm" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ods" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="csv" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="tsv" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="numbers" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="parquet" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="sqlite" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="db" variant=FileTypeVariant::Outline />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Presentations"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "4"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="ppt" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="pptx" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="odp" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="key" variant=FileTypeVariant::Outline />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Images"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "14"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="png" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="jpg" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="jpeg" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="gif" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="webp" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="avif" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="heic" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="bmp" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="tif" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="tiff" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ico" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="raw" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="svg" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="jxl" variant=FileTypeVariant::Outline />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Video"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "9"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="mp4" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="mov" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="avi" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="mkv" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="webm" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="mpeg" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="mpg" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="wmv" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="m3u8" variant=FileTypeVariant::Outline />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Audio"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "8"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="mp3" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="wav" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="aac" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="flac" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ogg" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="m4a" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="aiff" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="opus" variant=FileTypeVariant::Outline />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Code and data"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "74"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="js" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="jsx" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="mjs" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ts" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="tsx" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="html" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="htm" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="css" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="scss" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="json" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="xml" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="yaml" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="yml" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="sql" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="py" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="java" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="php" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="rb" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="go" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="rs" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="c" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="cpp" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="h" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="cs" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="sh" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="rss" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="cjs" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="mts" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="vue" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="svelte" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="astro" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="graphql" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="gql" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="prisma" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="wasm" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="map" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="kt" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="kts" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="swift" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="dart" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="lua" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="r" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="scala" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ex" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="exs" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="hpp" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="cc" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="cu" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ps1" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="bat" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="bash" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="zsh" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="gradle" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ipynb" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="env" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="toml" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ini" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="conf" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="jsonc" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="lock" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="git" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ignore" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="dockerfile" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="makefile" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="tf" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="tfvars" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="hcl" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="proto" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="jsonl" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ndjson" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="diff" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="patch" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="pem" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="crt" variant=FileTypeVariant::Outline />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Archives"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "15"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="zip" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="rar" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="7z" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="tar" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="gz" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="tgz" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="bz2" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="xz" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="zst" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="jar" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="whl" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="safetensors" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="gguf" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="onnx" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="pt" variant=FileTypeVariant::Outline />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Design"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "8"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="fig" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="sketch" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="psd" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ai" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="eps" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="indd" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="aep" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="xd" variant=FileTypeVariant::Outline />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Applications"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "11"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="exe" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="msi" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="dmg" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="apk" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="deb" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="iso" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="app" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="pkg" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="ipa" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="aab" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="rpm" variant=FileTypeVariant::Outline />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Fonts"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "4"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="ttf" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="otf" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="woff" variant=FileTypeVariant::Outline />
                                </li>
                                <li>
                                    <FileType r#type="woff2" variant=FileTypeVariant::Outline />
                                </li>
                            </ul>
                        </div>
                    </div>
                </div>
            </TabsContent>
            <TabsContent value="solid">
                <div class="@container">
                    <div class="divide-y">
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Documents"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "14"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="pdf" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="doc" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="docx" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="odt" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="rtf" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="pages" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="txt" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="md" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="log" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="mdx" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="mdc" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="eml" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="srt" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="vtt" variant=FileTypeVariant::Solid />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Spreadsheets"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "10"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="xls" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="xlsx" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="xlsm" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ods" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="csv" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="tsv" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="numbers" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="parquet" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="sqlite" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="db" variant=FileTypeVariant::Solid />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Presentations"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "4"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="ppt" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="pptx" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="odp" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="key" variant=FileTypeVariant::Solid />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Images"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "14"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="png" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="jpg" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="jpeg" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="gif" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="webp" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="avif" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="heic" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="bmp" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="tif" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="tiff" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ico" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="raw" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="svg" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="jxl" variant=FileTypeVariant::Solid />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Video"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "9"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="mp4" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="mov" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="avi" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="mkv" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="webm" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="mpeg" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="mpg" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="wmv" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="m3u8" variant=FileTypeVariant::Solid />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Audio"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "8"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="mp3" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="wav" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="aac" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="flac" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ogg" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="m4a" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="aiff" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="opus" variant=FileTypeVariant::Solid />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Code and data"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "74"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="js" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="jsx" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="mjs" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ts" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="tsx" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="html" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="htm" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="css" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="scss" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="json" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="xml" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="yaml" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="yml" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="sql" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="py" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="java" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="php" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="rb" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="go" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="rs" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="c" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="cpp" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="h" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="cs" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="sh" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="rss" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="cjs" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="mts" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="vue" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="svelte" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="astro" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="graphql" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="gql" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="prisma" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="wasm" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="map" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="kt" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="kts" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="swift" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="dart" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="lua" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="r" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="scala" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ex" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="exs" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="hpp" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="cc" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="cu" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ps1" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="bat" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="bash" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="zsh" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="gradle" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ipynb" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="env" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="toml" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ini" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="conf" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="jsonc" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="lock" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="git" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ignore" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="dockerfile" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="makefile" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="tf" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="tfvars" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="hcl" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="proto" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="jsonl" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ndjson" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="diff" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="patch" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="pem" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="crt" variant=FileTypeVariant::Solid />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Archives"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "15"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="zip" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="rar" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="7z" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="tar" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="gz" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="tgz" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="bz2" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="xz" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="zst" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="jar" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="whl" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="safetensors" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="gguf" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="onnx" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="pt" variant=FileTypeVariant::Solid />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Design"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "8"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="fig" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="sketch" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="psd" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ai" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="eps" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="indd" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="aep" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="xd" variant=FileTypeVariant::Solid />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Applications"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "11"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="exe" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="msi" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="dmg" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="apk" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="deb" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="iso" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="app" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="pkg" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="ipa" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="aab" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="rpm" variant=FileTypeVariant::Solid />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Fonts"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "4"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="ttf" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="otf" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="woff" variant=FileTypeVariant::Solid />
                                </li>
                                <li>
                                    <FileType r#type="woff2" variant=FileTypeVariant::Solid />
                                </li>
                            </ul>
                        </div>
                    </div>
                </div>
            </TabsContent>
            <TabsContent value="light">
                <div class="@container">
                    <div class="divide-y">
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Documents"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "14"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="pdf" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="doc" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="docx" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="odt" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="rtf" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="pages" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="txt" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="md" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="log" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="mdx" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="mdc" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="eml" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="srt" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="vtt" variant=FileTypeVariant::Light />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Spreadsheets"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "10"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="xls" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="xlsx" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="xlsm" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ods" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="csv" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="tsv" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="numbers" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="parquet" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="sqlite" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="db" variant=FileTypeVariant::Light />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Presentations"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "4"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="ppt" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="pptx" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="odp" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="key" variant=FileTypeVariant::Light />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Images"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "14"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="png" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="jpg" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="jpeg" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="gif" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="webp" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="avif" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="heic" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="bmp" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="tif" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="tiff" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ico" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="raw" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="svg" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="jxl" variant=FileTypeVariant::Light />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Video"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "9"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="mp4" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="mov" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="avi" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="mkv" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="webm" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="mpeg" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="mpg" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="wmv" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="m3u8" variant=FileTypeVariant::Light />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Audio"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "8"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="mp3" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="wav" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="aac" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="flac" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ogg" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="m4a" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="aiff" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="opus" variant=FileTypeVariant::Light />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Code and data"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "74"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="js" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="jsx" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="mjs" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ts" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="tsx" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="html" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="htm" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="css" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="scss" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="json" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="xml" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="yaml" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="yml" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="sql" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="py" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="java" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="php" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="rb" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="go" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="rs" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="c" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="cpp" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="h" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="cs" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="sh" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="rss" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="cjs" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="mts" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="vue" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="svelte" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="astro" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="graphql" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="gql" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="prisma" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="wasm" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="map" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="kt" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="kts" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="swift" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="dart" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="lua" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="r" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="scala" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ex" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="exs" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="hpp" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="cc" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="cu" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ps1" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="bat" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="bash" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="zsh" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="gradle" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ipynb" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="env" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="toml" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ini" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="conf" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="jsonc" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="lock" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="git" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ignore" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="dockerfile" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="makefile" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="tf" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="tfvars" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="hcl" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="proto" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="jsonl" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ndjson" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="diff" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="patch" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="pem" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="crt" variant=FileTypeVariant::Light />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Archives"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "15"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="zip" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="rar" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="7z" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="tar" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="gz" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="tgz" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="bz2" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="xz" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="zst" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="jar" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="whl" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="safetensors" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="gguf" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="onnx" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="pt" variant=FileTypeVariant::Light />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Design"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "8"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="fig" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="sketch" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="psd" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ai" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="eps" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="indd" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="aep" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="xd" variant=FileTypeVariant::Light />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Applications"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "11"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="exe" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="msi" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="dmg" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="apk" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="deb" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="iso" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="app" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="pkg" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="ipa" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="aab" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="rpm" variant=FileTypeVariant::Light />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Fonts"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "4"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="ttf" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="otf" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="woff" variant=FileTypeVariant::Light />
                                </li>
                                <li>
                                    <FileType r#type="woff2" variant=FileTypeVariant::Light />
                                </li>
                            </ul>
                        </div>
                    </div>
                </div>
            </TabsContent>
            <TabsContent value="mono">
                <div class="@container">
                    <div class="divide-y">
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Documents"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "14"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="pdf" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="doc" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="docx" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="odt" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="rtf" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="pages" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="txt" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="md" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="log" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="mdx" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="mdc" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="eml" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="srt" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="vtt" variant=FileTypeVariant::Mono />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Spreadsheets"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "10"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="xls" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="xlsx" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="xlsm" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ods" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="csv" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="tsv" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="numbers" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="parquet" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="sqlite" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="db" variant=FileTypeVariant::Mono />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Presentations"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "4"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="ppt" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="pptx" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="odp" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="key" variant=FileTypeVariant::Mono />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Images"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "14"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="png" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="jpg" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="jpeg" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="gif" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="webp" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="avif" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="heic" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="bmp" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="tif" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="tiff" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ico" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="raw" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="svg" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="jxl" variant=FileTypeVariant::Mono />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Video"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "9"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="mp4" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="mov" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="avi" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="mkv" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="webm" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="mpeg" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="mpg" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="wmv" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="m3u8" variant=FileTypeVariant::Mono />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Audio"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "8"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="mp3" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="wav" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="aac" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="flac" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ogg" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="m4a" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="aiff" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="opus" variant=FileTypeVariant::Mono />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Code and data"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "74"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="js" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="jsx" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="mjs" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ts" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="tsx" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="html" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="htm" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="css" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="scss" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="json" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="xml" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="yaml" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="yml" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="sql" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="py" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="java" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="php" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="rb" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="go" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="rs" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="c" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="cpp" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="h" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="cs" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="sh" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="rss" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="cjs" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="mts" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="vue" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="svelte" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="astro" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="graphql" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="gql" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="prisma" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="wasm" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="map" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="kt" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="kts" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="swift" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="dart" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="lua" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="r" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="scala" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ex" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="exs" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="hpp" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="cc" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="cu" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ps1" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="bat" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="bash" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="zsh" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="gradle" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ipynb" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="env" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="toml" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ini" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="conf" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="jsonc" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="lock" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="git" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ignore" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="dockerfile" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="makefile" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="tf" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="tfvars" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="hcl" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="proto" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="jsonl" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ndjson" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="diff" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="patch" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="pem" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="crt" variant=FileTypeVariant::Mono />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Archives"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "15"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="zip" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="rar" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="7z" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="tar" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="gz" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="tgz" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="bz2" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="xz" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="zst" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="jar" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="whl" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="safetensors" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="gguf" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="onnx" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="pt" variant=FileTypeVariant::Mono />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Design"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "8"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="fig" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="sketch" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="psd" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ai" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="eps" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="indd" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="aep" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="xd" variant=FileTypeVariant::Mono />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Applications"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "11"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="exe" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="msi" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="dmg" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="apk" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="deb" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="iso" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="app" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="pkg" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="ipa" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="aab" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="rpm" variant=FileTypeVariant::Mono />
                                </li>
                            </ul>
                        </div>
                        <div class="flex flex-col gap-3 py-4 last:pb-0 @2xl:flex-row @2xl:gap-6">
                            <p class="flex items-baseline gap-2 text-sm font-medium @2xl:w-36 @2xl:shrink-0 @2xl:pt-2.5">
                                "Fonts"
                                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                                    "4"
                                </span>
                            </p>
                            <ul class="flex flex-wrap gap-2">
                                <li>
                                    <FileType r#type="ttf" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="otf" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="woff" variant=FileTypeVariant::Mono />
                                </li>
                                <li>
                                    <FileType r#type="woff2" variant=FileTypeVariant::Mono />
                                </li>
                            </ul>
                        </div>
                    </div>
                </div>
            </TabsContent>
        </Tabs>
    }
}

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

#[component]
pub fn CFileType9() -> impl IntoView {
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let value = RwSignal::new("Q3 report.pdf".to_string());
    view! {
        <div class="flex w-full max-w-md flex-col gap-6">
            <div class="flex flex-col gap-3">
                <Field>
                    <FieldLabel html_for="c-file-type-9-id-value">
                        "File name, path, URL or MIME type"
                    </FieldLabel>
                    <InputGroup>
                        <InputGroupAddon>
                            <FileType r#type=Signal::derive(move || get_file_type(&value.get())) size=FileTypeSize::Mini attr:aria-hidden="true" />
                        </InputGroupAddon>
                        <InputGroupInput attr:id="c-file-type-9-id-value" prop:value=move || value.get() attr:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev)) attr:placeholder="invoice.docx or image/png" attr:autocomplete="off" attr:spellcheck="false" {..} node_ref=input_ref />
                        {move || (!value.get().is_empty()).then(|| view! {
                                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                    <InputGroupButton size=InputGroupButtonSize::IconXs attr:aria-label="Clear" on:click=move |_| {
                                            value.set("".to_string());
                                            let _ = input_ref.get_untracked().map(|el| el.focus());
                                        }>
                                        <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" />
                                    </InputGroupButton>
                                </InputGroupAddon>
                        })}
                    </InputGroup>
                </Field>
                <div role="group" aria-labelledby="c-file-type-9-id-samples" class="flex flex-wrap items-center gap-1.5">
                    <span id="c-file-type-9-id-samples" class="text-muted-foreground me-1 text-xs">
                        "Try"
                    </span>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set("Q3 report.pdf".to_string())>
                        <span class="truncate">"Q3 report.pdf"</span>
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set("photos/IMG_2041.HEIC".to_string())>
                        <span class="truncate">"photos/IMG_2041.HEIC"</span>
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set("video/quicktime".to_string())>
                        <span class="truncate">"video/quicktime"</span>
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set("assets/".to_string())>
                        <span class="truncate">"assets/"</span>
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set(".env.local".to_string())>
                        <span class="truncate">".env.local"</span>
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="max-w-full" on:click=move |_| value.set("https://example.com/data.csv?v=2".to_string())>
                        <span class="truncate">"https://example.com/data.csv?v=2"</span>
                    </Button>
                </div>
            </div>
            <Card>
                <CardContent>
                    <div class="grid grid-cols-4 justify-items-center gap-4">
                        <div class="flex flex-col items-center gap-2">
                            <FileType r#type=Signal::derive(move || get_file_type(&value.get())) variant=FileTypeVariant::Outline size=FileTypeSize::Lg />
                            <span class="text-muted-foreground text-xs">"Outline"</span>
                        </div>
                        <div class="flex flex-col items-center gap-2">
                            <FileType r#type=Signal::derive(move || get_file_type(&value.get())) variant=FileTypeVariant::Solid size=FileTypeSize::Lg />
                            <span class="text-muted-foreground text-xs">"Solid"</span>
                        </div>
                        <div class="flex flex-col items-center gap-2">
                            <FileType r#type=Signal::derive(move || get_file_type(&value.get())) variant=FileTypeVariant::Light size=FileTypeSize::Lg />
                            <span class="text-muted-foreground text-xs">"Light"</span>
                        </div>
                        <div class="flex flex-col items-center gap-2">
                            <FileType r#type=Signal::derive(move || get_file_type(&value.get())) variant=FileTypeVariant::Mono size=FileTypeSize::Lg />
                            <span class="text-muted-foreground text-xs">"Mono"</span>
                        </div>
                    </div>
                </CardContent>
                <CardFooter>
                    <div role="status" class="flex min-w-0 flex-1 flex-col gap-1">
                        <dl class="flex min-w-0 flex-wrap gap-x-6 gap-y-1">
                            <div class="flex min-w-0 gap-2">
                                <dt class="text-muted-foreground">"Type"</dt>
                                <dd class="truncate font-mono">{move || get_file_type(&value.get())}</dd>
                            </div>
                            <div class="flex gap-2">
                                <dt class="text-muted-foreground">"Family"</dt>
                                <dd class="font-mono">
                                    {move || get_file_type_category(&get_file_type(&value.get())).as_str()}
                                </dd>
                            </div>
                        </dl>
                        {move || (value.get().trim().to_string().is_empty() || (get_file_type(&value.get()) == "empty" || get_file_type_category(&get_file_type(&value.get())).as_str() == "file")).then(|| view! {
                                <p class="text-muted-foreground text-xs">
                                    {move || if value.get().trim().to_string().is_empty() { Some("Nothing to resolve yet, so it shows a blank page.") } else if get_file_type(&value.get()) == "empty" { Some("No extension or known MIME type, so it shows a blank page.") } else if get_file_type_category(&get_file_type(&value.get())).as_str() == "file" { Some("Unknown extension, so it shows a neutral page with its label.") } else { None }}
                                </p>
                        })}
                    </div>
                </CardFooter>
            </Card>
        </div>
    }
}

#[component]
pub fn CFileType10() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-4">
            <div class="flex items-center gap-3">
                <FileType r#type="empty" variant=FileTypeVariant::Light size=FileTypeSize::Xl label="CA-1042" />
                <div class="flex min-w-0 flex-col gap-0.5">
                    <p class="truncate text-sm font-medium">"Supply agreement"</p>
                    <p class="text-muted-foreground truncate text-sm">
                        "Northwind Foods"
                        <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                        "4"
                        {" revisions"}
                    </p>
                </div>
            </div>
            <ItemGroup attr:aria-label="Revisions">
                <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                    <ItemMedia>
                        <FileType r#type=get_file_type("agreement-signed.pdf") variant=FileTypeVariant::Light label="SIGNED" attr:aria-hidden="true" />
                    </ItemMedia>
                    <ItemContent class="min-w-0">
                        <ItemTitle class="max-w-full">
                            <span class="truncate">"agreement-signed.pdf"</span>
                        </ItemTitle>
                        <ItemDescription>
                            "Countersigned"
                            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                            <time datetime="2026-10-04">"Oct 4"</time>
                        </ItemDescription>
                    </ItemContent>
                </Item>
                <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                    <ItemMedia>
                        <FileType r#type=get_file_type("agreement-v3.docx") variant=FileTypeVariant::Light label="V3" attr:aria-hidden="true" />
                    </ItemMedia>
                    <ItemContent class="min-w-0">
                        <ItemTitle class="max-w-full">
                            <span class="truncate">"agreement-v3.docx"</span>
                        </ItemTitle>
                        <ItemDescription>
                            "Counsel review"
                            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                            <time datetime="2026-09-28">"Sep 28"</time>
                        </ItemDescription>
                    </ItemContent>
                </Item>
                <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                    <ItemMedia>
                        <FileType r#type=get_file_type("agreement-v2.docx") variant=FileTypeVariant::Light label="V2" attr:aria-hidden="true" />
                    </ItemMedia>
                    <ItemContent class="min-w-0">
                        <ItemTitle class="max-w-full">
                            <span class="truncate">"agreement-v2.docx"</span>
                        </ItemTitle>
                        <ItemDescription>
                            "Pricing schedule added"
                            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                            <time datetime="2026-09-19">"Sep 19"</time>
                        </ItemDescription>
                    </ItemContent>
                </Item>
                <Item attr:role="listitem" variant=ItemVariant::Outline size=ItemSize::Sm>
                    <ItemMedia>
                        <FileType r#type=get_file_type("agreement-v1.docx") variant=FileTypeVariant::Light label="V1" attr:aria-hidden="true" />
                    </ItemMedia>
                    <ItemContent class="min-w-0">
                        <ItemTitle class="max-w-full">
                            <span class="truncate">"agreement-v1.docx"</span>
                        </ItemTitle>
                        <ItemDescription>
                            "First draft"
                            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
                            <time datetime="2026-09-12">"Sep 12"</time>
                        </ItemDescription>
                    </ItemContent>
                </Item>
            </ItemGroup>
        </div>
    }
}

#[component]
pub fn CFileType11() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-6">
            <figure class="flex flex-col gap-3">
                <ul class="flex flex-wrap gap-3">
                    <li>
                        <FileType r#type="dwg" />
                    </li>
                    <li>
                        <FileType r#type="stl" />
                    </li>
                    <li>
                        <FileType r#type="blend" />
                    </li>
                    <li>
                        <FileType r#type="step" />
                    </li>
                </ul>
                <figcaption class="text-muted-foreground text-sm text-pretty">
                    "An extension outside the built-in table renders on a neutral page, labeled with the extension itself."
                </figcaption>
            </figure>
            <figure class="@container flex flex-col gap-3">
                <ul class="grid gap-3 @[22rem]:grid-cols-2">
                    <li class="flex min-w-0 items-center gap-3">
                        <FileType r#type="dwg" class="text-teal-700" />
                        <div class="flex min-w-0 flex-col">
                            <span class="truncate text-sm font-medium">"AutoCAD drawing"</span>
                            <code class="text-muted-foreground truncate font-mono text-xs">
                                "text-teal-700"
                            </code>
                        </div>
                    </li>
                    <li class="flex min-w-0 items-center gap-3">
                        <FileType r#type="stl" class="text-indigo-600" />
                        <div class="flex min-w-0 flex-col">
                            <span class="truncate text-sm font-medium">"3D print mesh"</span>
                            <code class="text-muted-foreground truncate font-mono text-xs">
                                "text-indigo-600"
                            </code>
                        </div>
                    </li>
                    <li class="flex min-w-0 items-center gap-3">
                        <FileType r#type="blend" class="text-orange-700" />
                        <div class="flex min-w-0 flex-col">
                            <span class="truncate text-sm font-medium">"Blender scene"</span>
                            <code class="text-muted-foreground truncate font-mono text-xs">
                                "text-orange-700"
                            </code>
                        </div>
                    </li>
                    <li class="flex min-w-0 items-center gap-3">
                        <FileType r#type="step" class="text-rose-600" />
                        <div class="flex min-w-0 flex-col">
                            <span class="truncate text-sm font-medium">"CAD exchange"</span>
                            <code class="text-muted-foreground truncate font-mono text-xs">
                                "text-rose-600"
                            </code>
                        </div>
                    </li>
                </ul>
                <figcaption class="text-muted-foreground text-sm text-pretty">
                    "One "
                    <code class="font-mono">"text-*"</code>
                    " class recolors any type, and the label stays white."
                </figcaption>
            </figure>
        </div>
    }
}

#[component]
pub fn CFileType13() -> impl IntoView {
    view! {
        <ul class="mx-auto grid w-fit grid-cols-3 gap-x-8 gap-y-6">
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="pdf" icon=|| view! {
                            <Icon icon=lucide::LOCK_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="pdf" icon=|| view! {
                            <Icon icon=lucide::LOCK_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Locked PDF"</span>
            </li>
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="docx" icon=|| view! {
                            <Icon icon=lucide::SHIELD_CHECK_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="docx" icon=|| view! {
                            <Icon icon=lucide::SHIELD_CHECK_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Verified DOCX"</span>
            </li>
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="xlsx" icon=|| view! {
                            <Icon icon=lucide::LINK_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="xlsx" icon=|| view! {
                            <Icon icon=lucide::LINK_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Shared XLSX"</span>
            </li>
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="png" icon=|| view! {
                            <Icon icon=lucide::STAR_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="png" icon=|| view! {
                            <Icon icon=lucide::STAR_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Starred PNG"</span>
            </li>
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="fig" icon=|| view! {
                            <Icon icon=lucide::EYE_OFF_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="fig" icon=|| view! {
                            <Icon icon=lucide::EYE_OFF_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Hidden FIG"</span>
            </li>
            <li class="flex flex-col items-center gap-2.5">
                <div class="flex gap-2">
                    <FileType r#type="zip" icon=|| view! {
                            <Icon icon=lucide::CLOUD_UPLOAD_ICON />
                        } attr:aria-hidden="true" />
                    <FileType r#type="zip" icon=|| view! {
                            <Icon icon=lucide::CLOUD_UPLOAD_ICON />
                        } variant=FileTypeVariant::Solid attr:aria-hidden="true" />
                </div>
                <span class="text-muted-foreground text-xs">"Uploading ZIP"</span>
            </li>
        </ul>
    }
}

#[component]
pub fn CFileType14() -> impl IntoView {
    view! {
        <ul class="mx-auto grid w-full max-w-md gap-4">
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="pdf" label_class="rounded-full" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Pill"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">"rounded-full"</code>
                </div>
            </li>
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="docx" label_class="bg-background ring-1 ring-current ring-inset *:text-current" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Outline"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">
                        "bg-background ring-1 ring-current ring-inset *:text-current"
                    </code>
                </div>
            </li>
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="xlsx" label_class="bg-foreground *:text-background" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Inverted"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">
                        "bg-foreground *:text-background"
                    </code>
                </div>
            </li>
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="json" label_class="font-mono font-semibold" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Monospace"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">
                        "font-mono font-semibold"
                    </code>
                </div>
            </li>
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="docx" label="DRAFT" label_class="bg-amber-400 *:text-amber-950" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Custom text"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">
                        "bg-amber-400 *:text-amber-950"
                    </code>
                </div>
            </li>
            <li class="flex min-w-0 items-center gap-3">
                <FileType r#type="pdf" label="NEW" label_class="text-[length:30cqw] font-bold tracking-wide" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">"Larger"</span>
                    <code class="text-muted-foreground truncate font-mono text-xs">
                        "text-[length:30cqw] font-bold tracking-wide"
                    </code>
                </div>
            </li>
        </ul>
    }
}

#[component]
pub fn CFileType15() -> impl IntoView {
    view! {
        <div class="@container mx-auto w-full max-w-lg">
            <ul aria-label="Repository files" class="grid gap-x-6 gap-y-3 @md:grid-cols-2">
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type(".env.local") />
                    <span class="truncate text-sm" title=".env.local">".env.local"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type(".gitignore") />
                    <span class="truncate text-sm" title=".gitignore">".gitignore"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type(".dockerignore") />
                    <span class="truncate text-sm" title=".dockerignore">".dockerignore"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("Dockerfile") />
                    <span class="truncate text-sm" title="Dockerfile">"Dockerfile"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("Makefile") />
                    <span class="truncate text-sm" title="Makefile">"Makefile"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("wrangler.toml") />
                    <span class="truncate text-sm" title="wrangler.toml">"wrangler.toml"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("schema.prisma") />
                    <span class="truncate text-sm" title="schema.prisma">"schema.prisma"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("main.tf") />
                    <span class="truncate text-sm" title="main.tf">"main.tf"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("App.vue") />
                    <span class="truncate text-sm" title="App.vue">"App.vue"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("schema.graphql") />
                    <span class="truncate text-sm" title="schema.graphql">"schema.graphql"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("train.ipynb") />
                    <span class="truncate text-sm" title="train.ipynb">"train.ipynb"</span>
                </li>
                <li class="flex min-w-0 items-center gap-3">
                    <FileType r#type=get_file_type("model.safetensors") />
                    <span class="truncate text-sm" title="model.safetensors">"model.safetensors"</span>
                </li>
            </ul>
        </div>
    }
}
