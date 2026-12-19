use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const TEXT_COLORS: [(&str, &str); 10] = [
    ("#6b7280", "Gray"),
    ("#dc2626", "Red"),
    ("#ea580c", "Orange"),
    ("#ca8a04", "Yellow"),
    ("#16a34a", "Green"),
    ("#0d9488", "Teal"),
    ("#2563eb", "Blue"),
    ("#7c3aed", "Violet"),
    ("#db2777", "Pink"),
    ("#92400e", "Brown"),
];

const HIGHLIGHTS: [(&str, &str); 10] = [
    ("#fef08a", "Yellow"),
    ("#bbf7d0", "Green"),
    ("#bfdbfe", "Blue"),
    ("#fbcfe8", "Pink"),
    ("#fed7aa", "Orange"),
    ("#ddd6fe", "Violet"),
    ("#99f6e4", "Teal"),
    ("#fecaca", "Red"),
    ("#d9f99d", "Lime"),
    ("#e5e7eb", "Gray"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Menu {
    Ink,
    Highlight,
}

/// A palette menu: presets, then a way back to no color at all.
#[component]
fn ColorMenu(title: &'static str, colors: [(&'static str, &'static str); 10], reset: &'static str) -> impl IntoView {
    view! {
        <ColorPickerContent class="w-auto">
            <span class="text-muted-foreground text-xs font-medium">{title}</span>
            <ColorPickerSwatches
                colors=colors.map(ColorPickerPreset::from).to_vec()
                label=title
                class="grid-cols-[repeat(5,var(--color-picker-swatch-size))]"
            />
            <Separator />
            <ColorPickerClear class="justify-start">{reset}</ColorPickerClear>
        </ColorPickerContent>
    }
}

#[component]
pub fn CColorPicker10() -> impl IntoView {
    let bold = RwSignal::new(false);
    // `None` is the editor's default ink and no highlight at all.
    let ink = RwSignal::new(None::<String>);
    let highlight = RwSignal::new(Some("#fef08a".to_string()));
    // Each palette closes on a pick, like an editor menu, and hands focus back to its toolbar button.
    let menu = RwSignal::new(None::<Menu>);
    let toggle = move |which: Menu| move |open: bool| menu.set(open.then_some(which));
    let or = |color: Option<String>, fallback: &str| color.unwrap_or_else(|| fallback.to_string());
    view! {
        // Two panels: the toolbar, then the text it formats.
        <Frame spacing=FrameSpacing::Sm class="w-full max-w-md">
            <FramePanel>
                <div class="flex items-center gap-1">
                    <Toggle
                        size=ToggleSize::Sm
                        attr:aria-label="Bold"
                        pressed=bold
                        on_pressed_change=move |next| bold.set(next)
                    >
                        <Icon icon=lucide::BOLD_ICON />
                    </Toggle>
                    <Separator orientation=Orientation::Vertical class="my-auto h-4" />
                    <ColorPicker
                        value=ink
                        on_value_change=move |next| ink.set(next)
                        on_value_commit=move |_| menu.set(None)
                        open=Signal::derive(move || menu.get() == Some(Menu::Ink))
                        on_open_change=toggle(Menu::Ink)
                        label="Text color"
                    >
                        // The bar under the glyph shows the current ink.
                        <ColorPickerTrigger variant=ButtonVariant::Ghost size=ButtonSize::IconSm>
                            <span class="relative flex">
                                <Icon icon=lucide::TYPE_ICON />
                                <span
                                    aria-hidden="true"
                                    class="absolute inset-x-0 -bottom-1 h-0.5 rounded-full"
                                    style:background=move || or(ink.get(), "currentColor")
                                />
                            </span>
                        </ColorPickerTrigger>
                        <ColorMenu title="Text color" colors=TEXT_COLORS reset="Default color" />
                    </ColorPicker>
                    <ColorPicker
                        value=highlight
                        on_value_change=move |next| highlight.set(next)
                        on_value_commit=move |_| menu.set(None)
                        open=Signal::derive(move || menu.get() == Some(Menu::Highlight))
                        on_open_change=toggle(Menu::Highlight)
                        label="Highlight color"
                    >
                        <ColorPickerTrigger variant=ButtonVariant::Ghost size=ButtonSize::IconSm>
                            <span class="relative flex">
                                <Icon icon=lucide::HIGHLIGHTER_ICON />
                                <span
                                    aria-hidden="true"
                                    class="absolute inset-x-0 -bottom-1 h-0.5 rounded-full"
                                    style:background=move || or(highlight.get(), "transparent")
                                />
                            </span>
                        </ColorPickerTrigger>
                        <ColorMenu title="Highlight" colors=HIGHLIGHTS reset="No highlight" />
                    </ColorPicker>
                </div>
            </FramePanel>
            <FramePanel>
                <p
                    class="text-sm leading-relaxed data-bold:font-semibold"
                    data-bold=move || bold.get().then_some("true")
                    style:color=move || ink.get()
                >
                    "The launch review moves to Thursday." " "
                    <mark
                        class="rounded-sm px-0.5 text-inherit"
                        style:background-color=move || or(highlight.get(), "transparent")
                    >
                        "Bring the final pricing and the onboarding copy"
                    </mark> " " "so we can sign off before the press embargo lifts."
                </p>
            </FramePanel>
        </Frame>
    }
}
