use leptos::prelude::*;
use rustui::*;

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
