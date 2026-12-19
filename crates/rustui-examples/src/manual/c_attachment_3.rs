use leptos::prelude::*;
use rustui::*;

struct Shot {
    id: &'static str,
    name: &'static str,
    dimensions: &'static str,
    src: &'static str,
    alt: &'static str,
}

static SHOTS: [Shot; 5] = [
    Shot {
        id: "gradient",
        name: "brand-gradient.png",
        dimensions: "2400 x 1600",
        src: "https://images.unsplash.com/photo-1618005182384-a83a8bd57fbe?w=120&h=120&dpr=2&q=80",
        alt: "Purple and orange gradient artwork",
    },
    Shot {
        id: "mesh",
        name: "mesh-backdrop.png",
        dimensions: "1800 x 1200",
        src: "https://images.unsplash.com/photo-1620121692029-d088224ddc74?w=120&h=120&dpr=2&q=80",
        alt: "Blue and violet mesh render",
    },
    Shot {
        id: "spectrum",
        name: "spectrum-wash.jpg",
        dimensions: "3000 x 2000",
        src: "https://images.unsplash.com/photo-1579546929518-9e396f3cc809?w=120&h=120&dpr=2&q=80",
        alt: "Soft rainbow spectrum wash",
    },
    Shot {
        id: "waves",
        name: "wave-pattern.png",
        dimensions: "1200 x 1200",
        src: "https://images.unsplash.com/photo-1620641788421-7a1c342ea42e?w=120&h=120&dpr=2&q=80",
        alt: "Magenta and violet wave pattern",
    },
    Shot {
        id: "ink",
        name: "ink-render.png",
        dimensions: "2000 x 1400",
        src: "https://images.unsplash.com/photo-1541701494587-cb58502866ab?w=120&h=120&dpr=2&q=80",
        alt: "Colourful ink dispersing in water",
    },
];

#[component]
pub fn CAttachment3() -> impl IntoView {
    let selected = RwSignal::new(None::<&'static Shot>);
    let is_selected = move |shot: &Shot| selected.get().is_some_and(|selected| selected.id == shot.id);
    let card = move |shot: &'static Shot| {
        view! {
            <Attachment orientation=AttachmentOrientation::Vertical>
                <AttachmentMedia variant=AttachmentMediaVariant::Image>
                    <img src=shot.src alt=shot.alt width="120" height="120" loading="lazy" decoding="async" />
                </AttachmentMedia>
                <AttachmentContent>
                    <AttachmentTitle>{shot.name}</AttachmentTitle>
                </AttachmentContent>
                <AttachmentTrigger
                    attr:r#type="button"
                    attr:aria-label=format!("Preview {}", shot.name)
                    attr:aria-pressed=move || is_selected(shot).to_string()
                    on:click=move |_| selected.set(Some(shot))
                />
            </Attachment>
        }
    };
    let details = move || {
        match selected.get() {
        Some(shot) => view! {
            {shot.name}
            <span aria-hidden="true" class="bg-muted-foreground/40 mx-1.5 inline-block size-1 rounded-full align-middle" />
            {shot.dimensions}
        }
        .into_any(),
        None => "Select a shot to see its details.".into_any(),
    }
    };
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-2">
            <AttachmentGroup attr:role="group" attr:aria-label="Screenshots in this thread">
                {SHOTS.iter().map(card).collect_view()}
            </AttachmentGroup>
            <p class="text-muted-foreground text-xs" aria-live="polite">
                {details}
            </p>
        </div>
    }
}
