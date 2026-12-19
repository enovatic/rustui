use leptos::prelude::*;
use rustui::*;

const FORMATS: [(&str, &str, &str); 5] = [
    ("pdf", "PDF document", "Fixed layout, ready to share or print"),
    ("docx", "Word document", "Editable in Word or Google Docs"),
    ("xlsx", "Excel workbook", "Every table on its own sheet"),
    ("csv", "CSV table", "Plain rows for any data tool"),
    ("png", "PNG images", "One image per page, for slides"),
];

#[component]
pub fn CFileType12() -> impl IntoView {
    let format = RwSignal::new("pdf".to_string());
    let exported = RwSignal::new(None::<String>);
    let option = |(value, title, description)| {
        let id = format!("reui-file-type-12-{value}");
        view! {
            <FieldLabel html_for=id.clone()>
                <Field orientation=FieldOrientation::Horizontal>
                    <FileType r#type=value />
                    <FieldContent>
                        <FieldTitle>{title}</FieldTitle>
                        <FieldDescription>{description}</FieldDescription>
                    </FieldContent>
                    <RadioGroupItem value=value id=id />
                </Field>
            </FieldLabel>
        }
    };
    view! {
        <FieldSet class="mx-auto w-full max-w-sm">
            <FieldLegend>"Export format"</FieldLegend>
            <FieldDescription>"Q3 revenue report, 24 pages."</FieldDescription>
            <RadioGroup value=format on_value_change=move |next| format.set(next)>
                {FORMATS.map(option).collect_view()}
            </RadioGroup>
            <div class="flex items-center justify-between gap-3">
                <p role="status" class="text-muted-foreground min-w-0 text-xs">
                    {move || exported.get().map(|format| format!("Exported q3-revenue-report.{format}"))}
                </p>
                <Button r#type="button" on:click=move |_| exported.set(Some(format.get_untracked()))>
                    "Export "
                    {move || format.get().to_uppercase()}
                </Button>
            </div>
        </FieldSet>
    }
}
