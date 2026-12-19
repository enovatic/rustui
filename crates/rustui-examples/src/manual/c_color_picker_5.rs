use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const LABEL_COLORS: [(&str, &str); 9] = [
    ("#ef4444", "Red"),
    ("#f97316", "Orange"),
    ("#eab308", "Yellow"),
    ("#22c55e", "Green"),
    ("#14b8a6", "Teal"),
    ("#3b82f6", "Blue"),
    ("#8b5cf6", "Violet"),
    ("#ec4899", "Pink"),
    ("#64748b", "Slate"),
];

#[component]
pub fn CColorPicker5() -> impl IntoView {
    let name = RwSignal::new("Needs design".to_string());
    let color = RwSignal::new(Some("#8b5cf6".to_string()));
    let custom =
        Memo::new(move |_| color.get().is_some_and(|color| !LABEL_COLORS.iter().any(|(value, _)| *value == color)));
    let ink = move || color.get().as_deref().and_then(parse_color).map(|color| get_foreground_color(&color));
    let title = move || {
        let name = name.get().trim().to_string();
        if name.is_empty() { "Untitled".to_string() } else { name }
    };
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Edit label"</CardTitle>
                <CardDescription>"Labels group issues across projects."</CardDescription>
            </CardHeader>
            <CardContent>
                <FieldGroup>
                    <Field>
                        <FieldLabel html_for="label-name">"Name"</FieldLabel>
                        <Input
                            attr:id="label-name"
                            attr:value=move || name.get()
                            prop:value=move || name.get()
                            on:input=move |ev| name.set(event_target_value(&ev))
                        />
                    </Field>
                    <Field>
                        <FieldLabel attr:id="label-color-label">"Color"</FieldLabel>
                        <ColorPicker value=color on_value_change=move |next| color.set(next)>
                            <div class="flex items-center gap-3">
                                <ColorPickerSwatches
                                    colors=LABEL_COLORS.map(ColorPickerPreset::from).to_vec()
                                    shape=ColorPickerSwatchShape::Circle
                                    attr:aria-labelledby="label-color-label"
                                    class="flex-1"
                                />
                                // The plus opens the full picker; once a custom color is set, it shows that color instead.
                                <ColorPickerTrigger size=ButtonSize::IconSm label="Custom color">
                                    {move || {
                                        if custom.get() {
                                            view! { <ColorPickerSwatch shape=ColorPickerSwatchShape::Circle /> }
                                                .into_any()
                                        } else {
                                            view! { <Icon icon=lucide::PLUS_ICON /> }.into_any()
                                        }
                                    }}
                                </ColorPickerTrigger>
                                <ColorPickerContent align=Align::End />
                            </div>
                        </ColorPicker>
                    </Field>
                    <div class="flex items-center gap-3">
                        <span class="text-muted-foreground text-sm">"Preview"</span>
                        <Badge style:background-color=move || color.get() style:color=ink>
                            {title}
                        </Badge>
                    </div>
                </FieldGroup>
            </CardContent>
        </Card>
    }
}
