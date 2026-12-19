//! Ce qui se pose sur la zone ou autour : repère, invite, boutons et aperçu.

use super::export::resolve_frame;
use super::{
    Ctx, SignaturePadExportOptions, SignaturePadFormat, SignaturePadStroke, ctx, serialize_signature_pad,
    signature_pad_stroke_path,
};
use crate::cn;
use crate::components::button::Button;
use crate::components::generated::{ButtonSize, ButtonVariant};
use crate::icons::{Icon, IconData, lucide};
use crate::overlay::dom::num;
use leptos::prelude::*;
use leptos::web_sys::MouseEvent;

/// Ligne pointillée où signer, précédée d'une croix que `children` remplace.
#[component]
pub fn SignaturePadGuide(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div
            data-slot="signature-pad-guide"
            aria-hidden="true"
            class=move || {
                cn!(
                    "text-muted-foreground border-muted-foreground/40 pointer-events-none absolute inset-x-6 bottom-8 flex items-end gap-2 border-b border-dashed pb-1.5 text-xs",
                    class.get().unwrap_or_default()
                )
            }
        >
            {match children {
                Some(children) => children(),
                None => {
                    view! {
                        <svg
                            viewBox="0 0 12 12"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.5"
                            stroke-linecap="round"
                            class="size-3"
                            inner_html=r#"<path d="M2 2l8 8M10 2l-8 8"></path>"#
                        />
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

/// Invite affichée tant que la zone est vide et que personne ne dessine. Par défaut, « Sign here ».
#[component]
pub fn SignaturePadPlaceholder(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let ctx = ctx();
    let shown = Memo::new(move |_| ctx.is_empty() && !ctx.drawing.get());
    move || {
        let children = children.clone();
        shown.get().then(|| {
            view! {
                <div
                    data-slot="signature-pad-placeholder"
                    aria-hidden="true"
                    class=move || {
                        cn!(
                            "text-muted-foreground pointer-events-none absolute inset-0 flex items-center justify-center p-4 text-center text-sm",
                            class.get().unwrap_or_default()
                        )
                    }
                >
                    {match children {
                        Some(children) => children(),
                        None => "Sign here".into_any(),
                    }}
                </div>
            }
        })
    }
}

/// Coin de la zone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SignaturePadControlsPosition {
    TopStart,
    #[default]
    TopEnd,
    BottomStart,
    BottomEnd,
}

impl SignaturePadControlsPosition {
    fn as_str(self) -> &'static str {
        match self {
            Self::TopStart => "top-start",
            Self::TopEnd => "top-end",
            Self::BottomStart => "bottom-start",
            Self::BottomEnd => "bottom-end",
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::TopStart => "top-2 start-2",
            Self::TopEnd => "top-2 end-2",
            Self::BottomStart => "bottom-2 start-2",
            Self::BottomEnd => "bottom-2 end-2",
        }
    }
}

/// Boutons épinglés dans un coin de la zone, au-dessus de l'encre. En haut à la fin par défaut : une signature court le long
/// du bas, où ils couvriraient la ligne et les dernières lettres.
#[component]
pub fn SignaturePadControls(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] position: Signal<SignaturePadControlsPosition>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div
            data-slot="signature-pad-controls"
            data-position=move || position.get().as_str()
            class=move || {
                cn!("absolute z-10 flex items-center gap-1", position.get().class(), class.get().unwrap_or_default())
            }
        >
            {children.map(|children| children())}
        </div>
    }
}

// ------------------------------------------------------------------ boutons

/// Ce qui distingue les quatre boutons.
struct Control {
    data_slot: &'static str,
    /// Nom donné au bouton tant qu'il n'a qu'une icône.
    name: &'static str,
    icon: IconData,
    label: MaybeProp<String>,
    class: MaybeProp<String>,
    variant: Signal<ButtonVariant>,
    size: Signal<ButtonSize>,
    /// Vrai aussi quand l'action n'a pas d'objet.
    disabled: Signal<bool>,
    children: Option<Children>,
}

impl Control {
    fn view(self, action: impl Fn() + Clone + Send + Sync + 'static) -> impl IntoView {
        let Control { data_slot, name, icon, label, class, variant, size, disabled, children } = self;
        let bare = children.is_none();
        view! {
            <Button
                class=class
                variant=variant
                size=size
                disabled=disabled
                data_slot=data_slot
                attr:aria-label=move || label.get().or_else(|| bare.then(|| name.to_string()))
                on:click=move |ev: MouseEvent| {
                    if !ev.default_prevented() {
                        action();
                    }
                }
            >
                {match children {
                    Some(children) => children(),
                    None => view! { <Icon icon=icon /> }.into_any(),
                }}
            </Button>
        }
    }
}

impl Ctx {
    fn locked(self) -> bool {
        self.disabled.get() || self.read_only.get()
    }
}

/// Efface la signature. Une icône par défaut ; `children` la remplace par un texte.
///
/// Comme le bouton se désactive en agissant, il donne le focus à la zone.
#[component]
pub fn SignaturePadClear(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Outline.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::IconSm.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Nom du bouton. Par défaut, « Clear signature » quand il n'a qu'une icône.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let (data_slot, name, icon) = ("signature-pad-clear", "Clear signature", lucide::BRUSH_CLEANING_ICON);
    let disabled = Signal::derive(move || disabled.get() || ctx.is_empty() || ctx.locked());
    Control { data_slot, name, icon, label, class, variant, size, disabled, children }.view(move || {
        ctx.clear();
        ctx.focus();
    })
}

/// Annule la dernière action. Une icône par défaut ; `children` la remplace par un texte.
#[component]
pub fn SignaturePadUndo(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Outline.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::IconSm.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Nom du bouton. Par défaut, « Undo » quand il n'a qu'une icône.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let (data_slot, name, icon) = ("signature-pad-undo", "Undo", lucide::UNDO2_ICON);
    let disabled = Signal::derive(move || disabled.get() || ctx.depth.get().0 == 0 || ctx.locked());
    Control { data_slot, name, icon, label, class, variant, size, disabled, children }.view(move || {
        let last = ctx.depth.get_untracked().0 == 1;
        ctx.undo();
        if last {
            ctx.focus();
        }
    })
}

/// Rétablit la dernière action annulée. Une icône par défaut ; `children` la remplace par un texte.
#[component]
pub fn SignaturePadRedo(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Outline.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::IconSm.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Nom du bouton. Par défaut, « Redo » quand il n'a qu'une icône.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let (data_slot, name, icon) = ("signature-pad-redo", "Redo", lucide::REDO2_ICON);
    let disabled = Signal::derive(move || disabled.get() || ctx.depth.get().1 == 0 || ctx.locked());
    Control { data_slot, name, icon, label, class, variant, size, disabled, children }.view(move || {
        let last = ctx.depth.get_untracked().1 == 1;
        ctx.redo();
        if last {
            ctx.focus();
        }
    })
}

/// Donne la signature à `on_save`, dans le format voulu et en traits. Désactivé tant que la zone est vide.
#[component]
pub fn SignaturePadSave(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = SignaturePadFormat::Png)] format: SignaturePadFormat,
    #[prop(optional)] options: SignaturePadExportOptions,
    #[prop(into, optional)] on_save: Option<Callback<(String, Vec<SignaturePadStroke>)>>,
    #[prop(into, default = ButtonVariant::Outline.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::IconSm.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Nom du bouton. Par défaut, « Save signature » quand il n'a qu'une icône.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let (data_slot, name, icon) = ("signature-pad-save", "Save signature", lucide::SAVE_ICON);
    let disabled = Signal::derive(move || disabled.get() || ctx.is_empty() || ctx.disabled.get());
    Control { data_slot, name, icon, label, class, variant, size, disabled, children }.view(move || {
        if let Some(on_save) = on_save {
            let strokes = ctx.strokes.get_untracked();
            on_save.run((serialize_signature_pad(&strokes, format, &ctx.framed(&options)), strokes));
        }
    })
}

// ------------------------------------------------------------------ aperçu

/// Signature enregistrée, recadrée sur l'encre, pour une liste, un reçu ou un document.
///
/// Se passe de `SignaturePad` et s'affiche dès le serveur. La taille se règle en CSS ; l'encre suit la couleur du texte.
#[component]
pub fn SignaturePadPreview(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into)] strokes: Signal<Vec<SignaturePadStroke>>,
    /// Espace gardé autour de l'encre.
    #[prop(default = 4.0)]
    padding: f64,
    /// Encre des traits sans couleur propre.
    #[prop(into, optional)]
    color: MaybeProp<String>,
) -> impl IntoView {
    move || {
        let strokes = strokes.get();
        (!strokes.is_empty()).then(|| {
            let options = SignaturePadExportOptions { padding, ..Default::default() };
            let [x, y, width, height] = resolve_frame(&strokes, &options).map(num);
            let paths = strokes
                .into_iter()
                .map(|stroke| {
                    let d = signature_pad_stroke_path(&stroke);
                    let fill = move || {
                        stroke.color.clone().or_else(|| color.get()).unwrap_or_else(|| "currentColor".to_string())
                    };
                    view! { <path d=d fill=fill /> }
                })
                .collect_view();
            view! {
                <svg
                    data-slot="signature-pad-preview"
                    role="img"
                    aria-label="Signature"
                    viewBox=format!("{x} {y} {width} {height}")
                    width=width
                    height=height
                    class=move || cn!("text-foreground h-auto max-w-full", class.get().unwrap_or_default())
                >
                    {paths}
                </svg>
            }
        })
    }
}
