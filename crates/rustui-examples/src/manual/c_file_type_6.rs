use leptos::prelude::*;
use rustui::*;
use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq)]
enum Entry {
    Folder {
        items: u32,
    },
    /// Size in bytes.
    File {
        size: u32,
    },
}

#[derive(Clone, Copy, PartialEq)]
struct FileItem {
    id: &'static str,
    name: &'static str,
    entry: Entry,
    /// ISO date.
    modified: &'static str,
    owner: &'static str,
}

const FILES: [FileItem; 15] = [
    FileItem {
        id: "1",
        name: "Brand assets",
        entry: Entry::Folder { items: 24 },
        modified: "2026-10-02",
        owner: "Ava Patel",
    },
    FileItem {
        id: "2",
        name: "Legal",
        entry: Entry::Folder { items: 6 },
        modified: "2026-09-21",
        owner: "Marco Silva",
    },
    FileItem {
        id: "3",
        name: "Q3 financial report.pdf",
        entry: Entry::File { size: 2_516_582 },
        modified: "2026-10-05",
        owner: "Marco Silva",
    },
    FileItem {
        id: "4",
        name: "Customer interviews - synthesis and next steps.docx",
        entry: Entry::File { size: 190_464 },
        modified: "2026-10-06",
        owner: "You",
    },
    FileItem {
        id: "5",
        name: "Revenue forecast 2027.xlsx",
        entry: Entry::File { size: 933_888 },
        modified: "2026-10-01",
        owner: "Lena Fischer",
    },
    FileItem {
        id: "6",
        name: "Waitlist export.csv",
        entry: Entry::File { size: 5_033_165 },
        modified: "2026-09-29",
        owner: "You",
    },
    FileItem {
        id: "7",
        name: "Launch keynote.pptx",
        entry: Entry::File { size: 19_503_513 },
        modified: "2026-10-04",
        owner: "Ava Patel",
    },
    FileItem {
        id: "8",
        name: "Homepage hero.png",
        entry: Entry::File { size: 1_363_149 },
        modified: "2026-09-30",
        owner: "Ava Patel",
    },
    FileItem {
        id: "9",
        name: "Team offsite.jpg",
        entry: Entry::File { size: 3_250_586 },
        modified: "2026-09-12",
        owner: "Lena Fischer",
    },
    FileItem {
        id: "10",
        name: "Product walkthrough.mp4",
        entry: Entry::File { size: 149_631_795 },
        modified: "2026-10-03",
        owner: "Noah Kim",
    },
    FileItem {
        id: "11",
        name: "Podcast episode 12.mp3",
        entry: Entry::File { size: 40_055_603 },
        modified: "2026-09-24",
        owner: "Noah Kim",
    },
    FileItem {
        id: "12",
        name: "Press kit.zip",
        entry: Entry::File { size: 59_139_686 },
        modified: "2026-10-02",
        owner: "Ava Patel",
    },
    FileItem {
        id: "13",
        name: "Design system.fig",
        entry: Entry::File { size: 24_012_390 },
        modified: "2026-10-06",
        owner: "Ava Patel",
    },
    FileItem {
        id: "14",
        name: "app.config.json",
        entry: Entry::File { size: 4_301 },
        modified: "2026-10-06",
        owner: "Noah Kim",
    },
    FileItem {
        id: "15",
        name: "Office floor plan.dwg",
        entry: Entry::File { size: 7_864_320 },
        modified: "2026-08-27",
        owner: "Lena Fischer",
    },
];

impl FileItem {
    fn is_folder(&self) -> bool {
        matches!(self.entry, Entry::Folder { .. })
    }

    /// A folder name is not a file name: "v2.1 exports" would resolve to a "1 exports" extension.
    fn file_type(&self) -> String {
        if self.is_folder() { "folder".to_string() } else { get_file_type(self.name) }
    }

    fn kind(&self) -> String {
        let file_type = self.file_type();
        let label = match get_file_type_category(&file_type) {
            FileTypeCategory::Archive => "Archive",
            FileTypeCategory::Audio => "Audio",
            FileTypeCategory::Code => "Code",
            FileTypeCategory::Design => "Design",
            FileTypeCategory::Document => "Document",
            FileTypeCategory::Empty => "File",
            FileTypeCategory::Executable => "Application",
            FileTypeCategory::Folder => "Folder",
            FileTypeCategory::Font => "Font",
            FileTypeCategory::Image => "Image",
            FileTypeCategory::Presentation => "Presentation",
            FileTypeCategory::Spreadsheet => "Spreadsheet",
            FileTypeCategory::Video => "Video",
            // An unknown extension has no family to name, so it names the kind itself.
            FileTypeCategory::File => return format!("{} file", file_type.to_uppercase()),
        };
        label.to_string()
    }

    /// Folders have no byte size.
    fn size(&self) -> Option<u32> {
        match self.entry {
            Entry::File { size } => Some(size),
            Entry::Folder { .. } => None,
        }
    }
}

/// Folders group ahead of files, as in a file manager. A descending sort moves them to the end.
fn compare_by_name(a: &FileItem, b: &FileItem) -> Ordering {
    let key = |file: &FileItem| (!file.is_folder(), file.name.to_lowercase());
    key(a).cmp(&key(b))
}

fn file_size(bytes: u32) -> String {
    let (mut value, mut unit) = (f64::from(bytes), 0);
    while value >= 1024.0 {
        value /= 1024.0;
        unit += 1;
    }
    // Drops the trailing zero: 7.5 MB, but 186 KB.
    format!("{} {}", (value * 10.0).round() / 10.0, ["B", "KB", "MB", "GB"][unit])
}

#[component]
pub fn CFileType6() -> impl IntoView {
    let columns = vec![
        DataColumn::new("name", |file: &FileItem| file.name)
            .header_view(|column| view! { <DataGridColumnHeader title="Name" column=column /> })
            .cell(|row| {
                let file = *row.original();
                // A file name already reads its extension, so only the folder icon keeps its name.
                let hidden = (!file.is_folder()).then_some("true");
                view! {
                    <div class="flex min-w-0 items-center gap-2">
                        <FileType r#type=file.file_type() size=FileTypeSize::Mini attr:aria-hidden=hidden />
                        <span class="truncate font-medium" title=file.name>
                            {file.name}
                        </span>
                    </div>
                }
            })
            .sort_with(compare_by_name)
            .size(300.0),
        DataColumn::new("type", FileItem::kind)
            .header_view(|column| view! { <DataGridColumnHeader title="Type" column=column /> })
            .size(130.0),
        DataColumn::new("size", FileItem::size)
            .header_view(|column| view! { <DataGridColumnHeader title="Size" column=column /> })
            .cell(|row| match row.original().entry {
                Entry::Folder { items } => {
                    view! { <span class="text-muted-foreground">{items} " items"</span> }.into_any()
                }
                Entry::File { size } => file_size(size).into_any(),
            })
            .sort_empty_last()
            .size(100.0)
            // The header is a padded button in a flex row: these classes line its arrow up with the figures.
            .header_class("text-end [&>div]:-me-2 [&>div]:justify-end")
            .cell_class("text-end tabular-nums"),
        DataColumn::new("modified", |file: &FileItem| file.modified)
            .header_view(|column| view! { <DataGridColumnHeader title="Modified" column=column /> })
            .cell(|row| Date::parse(row.original().modified, "yyyy-MM-dd").map(|date| date.format("MMM d, yyyy")))
            // ISO dates sort chronologically as plain text.
            .sort_by(SortBy::Text)
            .size(130.0),
        DataColumn::new("owner", |file: &FileItem| file.owner)
            .header_view(|column| view! { <DataGridColumnHeader title="Owner" column=column /> })
            .size(140.0),
    ];
    let table = DataTable::builder(columns, FILES.to_vec())
        .row_id(|file| file.id.to_string())
        .manual_pagination()
        .sorted_by(ColumnSort::asc("name"))
        .build();
    view! {
        <DataGrid table=table record_count=FILES.len()>
            <DataGridContainer>
                <DataGridScrollArea>
                    <DataGridTable />
                </DataGridScrollArea>
            </DataGridContainer>
        </DataGrid>
    }
}
