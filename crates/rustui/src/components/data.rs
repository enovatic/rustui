//! Tableau, liste déroulante native, progression, chronologie et actions de pièce jointe.

use super::button::Button;
use super::generated::{ButtonSize, ButtonVariant};
use super::misc::Orientation;
use crate::behavior::{Controlled, ElementSlot, VISUALLY_HIDDEN, auto_id, flag};
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::{As, cn};
use leptos::context::Provider;
use leptos::prelude::*;

/// Tableau dans un conteneur défilant. Les attributs vont sur la balise `<table>`.
#[component]
pub fn Table(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let slot = ElementSlot::new();
    forward_attrs(slot, move |attrs| {
        view! {
            <div data-slot="table-container" class="cn-table-container">
                <table
                    data-slot="table"
                    class=move || cn!("cn-table", class.get().unwrap_or_default())
                    {..attrs}
                    {..slot.capture()}
                >
                    {children.map(|c| c())}
                </table>
            </div>
        }
        .into_any()
    })
}

/// Taille d'une liste déroulante native.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NativeSelectSize {
    #[default]
    Default,
    Sm,
}

impl NativeSelectSize {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// Option choisie au premier rendu, pour que le HTML du serveur l'affiche sans JavaScript.
#[derive(Clone)]
struct SelectedOption(Option<String>);

/// Liste déroulante du navigateur. `class` s'applique au conteneur, les attributs et événements au `<select>`.
#[component]
pub fn NativeSelect(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: MaybeProp<NativeSelectSize>,
    /// Valeur imposée, à mettre à jour dans `on:change`.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Valeur choisie au départ.
    #[prop(into, optional)]
    default_value: Option<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let size = move || size.get().unwrap_or_default().as_str();
    let initial = SelectedOption(value.get_untracked().or(default_value));
    let slot = ElementSlot::new();
    forward_attrs(slot, move |attrs| {
        view! {
            <div
                data-slot="native-select-wrapper"
                data-size=size
                class=move || {
                    cn!(
                        "cn-native-select-wrapper group/native-select relative w-fit has-[select:disabled]:opacity-50",
                        class.get().unwrap_or_default()
                    )
                }
            >
                <select
                    data-slot="native-select"
                    data-size=size
                    disabled=move || disabled.get().unwrap_or(false)
                    prop:value=move || value.get()
                    class="cn-native-select outline-none disabled:pointer-events-none disabled:cursor-not-allowed"
                    {..attrs}
                    {..slot.capture()}
                >
                    <Provider value=initial>{children.map(|c| c())}</Provider>
                </select>
                <Icon
                    icon=lucide::CHEVRON_DOWN_ICON
                    attr:data-slot="native-select-icon"
                    class="cn-native-select-icon pointer-events-none absolute select-none"
                />
            </div>
        }
        .into_any()
    })
}

#[component]
pub fn NativeSelectOption(
    #[prop(into)] value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let selected = use_context::<SelectedOption>().is_some_and(|s| s.0.as_deref() == Some(value.as_str()));
    view! {
        <option
            data-slot="native-select-option"
            value=value
            selected=selected
            disabled=move || disabled.get().unwrap_or(false)
            class=move || cn!("bg-[Canvas] text-[CanvasText]", class.get().unwrap_or_default())
        >
            {children.map(|c| c())}
        </option>
    }
}

#[component]
pub fn NativeSelectOptGroup(
    #[prop(into)] label: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <optgroup
            data-slot="native-select-optgroup"
            label=label
            class=move || cn!("bg-[Canvas] text-[CanvasText]", class.get().unwrap_or_default())
        >
            {children.map(|c| c())}
        </optgroup>
    }
}

// ------------------------------------------------------------------ progression

#[derive(Clone, Copy)]
struct ProgressContext {
    value: MaybeProp<f64>,
    label_id: RwSignal<Option<String>>,
}

impl ProgressContext {
    /// Attributs d'état : indéterminé, en cours, terminé.
    fn is(self, state: &str) -> Option<&'static str> {
        let now = match self.value.get() {
            None => "indeterminate",
            Some(100.0) => "complete",
            Some(_) => "progressing",
        };
        flag(now == state)
    }

    fn percent(self) -> Option<String> {
        self.value.get().map(|v| format!("{}%", v.round()))
    }
}

#[component]
pub fn Progress(
    /// Avancement de 0 à 100. Sans valeur, la durée est inconnue.
    #[prop(into, optional)]
    value: MaybeProp<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = ProgressContext { value, label_id: RwSignal::new(None) };
    view! {
        <div
            role="progressbar"
            data-slot="progress"
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow=move || value.get().map(|v| v.to_string())
            aria-valuetext=move || context.percent().unwrap_or_else(|| "indeterminate progress".to_string())
            aria-labelledby=move || context.label_id.get()
            data-indeterminate=move || context.is("indeterminate")
            data-progressing=move || context.is("progressing")
            data-complete=move || context.is("complete")
            class=move || cn!("cn-progress-root flex flex-wrap gap-3", class.get().unwrap_or_default())
        >
            <Provider value=context>
                {children.map(|c| c())}
                <ProgressTrack>
                    <ProgressIndicator />
                </ProgressTrack>
            </Provider>
            <span role="presentation" style=VISUALLY_HIDDEN>
                "x"
            </span>
        </div>
    }
}

#[component]
pub fn ProgressTrack(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<ProgressContext>();
    view! {
        <div
            data-slot="progress-track"
            data-indeterminate=move || context.is("indeterminate")
            data-progressing=move || context.is("progressing")
            data-complete=move || context.is("complete")
            class=move || {
                cn!(
                    "cn-progress-track relative flex w-full items-center overflow-x-hidden",
                    class.get().unwrap_or_default()
                )
            }
        >
            {children.map(|c| c())}
        </div>
    }
}

#[component]
pub fn ProgressIndicator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let context = expect_context::<ProgressContext>();
    let width = move || context.value.get().map(|v| format!("inset-inline-start:0;height:inherit;width:{v}%"));
    view! {
        <div
            data-slot="progress-indicator"
            data-indeterminate=move || context.is("indeterminate")
            data-progressing=move || context.is("progressing")
            data-complete=move || context.is("complete")
            style=move || width().unwrap_or_default()
            class=move || cn!("cn-progress-indicator h-full transition-all", class.get().unwrap_or_default())
        ></div>
    }
}

#[component]
pub fn ProgressLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<ProgressContext>();
    let id = auto_id(MaybeProp::default());
    Effect::new(move |_| context.label_id.set(id.get()));
    view! {
        <span
            role="presentation"
            data-slot="progress-label"
            id=move || id.get()
            data-indeterminate=move || context.is("indeterminate")
            data-progressing=move || context.is("progressing")
            data-complete=move || context.is("complete")
            class=move || cn!("cn-progress-label", class.get().unwrap_or_default())
        >
            {children.map(|c| c())}
        </span>
    }
}

#[component]
pub fn ProgressValue(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let context = expect_context::<ProgressContext>();
    view! {
        <span
            aria-hidden="true"
            data-slot="progress-value"
            data-indeterminate=move || context.is("indeterminate")
            data-progressing=move || context.is("progressing")
            data-complete=move || context.is("complete")
            class=move || cn!("cn-progress-value", class.get().unwrap_or_default())
        >
            {move || context.percent()}
        </span>
    }
}

// ------------------------------------------------------------------ chronologie

#[derive(Clone, Copy)]
struct TimelineContext(Controlled<f64>);

/// Chronologie. Les étapes dont le rang est inférieur ou égal à la valeur sont marquées comme faites.
#[component]
pub fn Timeline(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<f64>,
    #[prop(default = 1.0)] default_value: f64,
    #[prop(into, default = Orientation::Vertical.into())] orientation: Signal<Orientation>,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = TimelineContext(Controlled::new(move || value.get(), default_value, None));
    let children: Children =
        Box::new(move || view! { <Provider value=context>{children.map(|c| c())}</Provider> }.into_any());
    render
        .unwrap_or_else(As::div)
        .slot("timeline")
        .class(Signal::derive(move || {
            cn!(
                "group/timeline flex data-[orientation=horizontal]:w-full data-[orientation=horizontal]:flex-row data-[orientation=vertical]:flex-col",
                class.get().unwrap_or_default()
            )
        }))
        .attrs([("data-orientation", Signal::derive(move || Some(orientation.get().as_str().to_string())))])
        .view(Some(children))
}

#[component]
pub fn TimelineItem(
    /// Rang de l'étape, à partir de 1.
    step: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<TimelineContext>();
    render
        .unwrap_or_else(As::div)
        .slot("timeline-item")
        .class(Signal::derive(move || {
            cn!(
                "group/timeline-item relative flex flex-1 flex-col gap-0.5 group-data-[orientation=vertical]/timeline:ms-8 group-data-[orientation=horizontal]/timeline:mt-8 group-data-[orientation=horizontal]/timeline:not-last:pe-8 group-data-[orientation=vertical]/timeline:not-last:pb-6 has-[+[data-completed]]:**:data-[slot=timeline-separator]:bg-primary",
                class.get().unwrap_or_default()
            )
        }))
        .attrs([("data-completed", Signal::derive(move || (step <= context.0.get()).then(|| "true".to_string())))])
        .view(children)
}

macro_rules! timeline_parts {
    ($($name:ident, $tag:ident, $slot:literal, hidden = $hidden:literal, $class:literal;)+) => {$(
        #[component]
        pub fn $name(
            #[prop(into, optional)] class: MaybeProp<String>,
            #[prop(into, optional)] render: Option<As>,
            #[prop(optional)] children: Option<Children>,
        ) -> impl IntoView {
            render
                .unwrap_or_else(As::$tag)
                .slot($slot)
                .class(Signal::derive(move || cn!($class, class.get().unwrap_or_default())))
                .attrs([("aria-hidden", Signal::stored($hidden.then(|| "true".to_string())))])
                .view(children)
        }
    )+};
}

timeline_parts! {
    TimelineContent, div, "timeline-content", hidden = false, "text-muted-foreground text-sm";
    TimelineDate, time, "timeline-date", hidden = false, "mb-1 block font-medium text-muted-foreground text-xs group-data-[orientation=vertical]/timeline:max-sm:h-4";
    TimelineHeader, div, "timeline-header", hidden = false, "";
    TimelineIndicator, div, "timeline-indicator", hidden = true, "group-data-[orientation=horizontal]/timeline:-top-6 group-data-[orientation=horizontal]/timeline:-translate-y-1/2 group-data-[orientation=vertical]/timeline:-left-6 group-data-[orientation=vertical]/timeline:-translate-x-1/2 absolute size-4 rounded-full border-2 border-primary/20 group-data-[orientation=vertical]/timeline:top-0 group-data-[orientation=horizontal]/timeline:left-0 group-data-completed/timeline-item:border-primary";
    TimelineSeparator, div, "timeline-separator", hidden = true, "group-data-[orientation=horizontal]/timeline:-top-6 group-data-[orientation=horizontal]/timeline:-translate-y-1/2 group-data-[orientation=vertical]/timeline:-left-6 group-data-[orientation=vertical]/timeline:-translate-x-1/2 absolute self-start bg-primary/10 group-last/timeline-item:hidden group-data-[orientation=horizontal]/timeline:h-0.5 group-data-[orientation=vertical]/timeline:h-[calc(100%-1rem-0.25rem)] group-data-[orientation=horizontal]/timeline:w-[calc(100%-1rem-0.25rem)] group-data-[orientation=vertical]/timeline:w-0.5 group-data-[orientation=horizontal]/timeline:translate-x-4.5 group-data-[orientation=vertical]/timeline:translate-y-4.5";
    TimelineTitle, h3, "timeline-title", hidden = false, "font-medium text-sm";
}

// ------------------------------------------------------------------ pièces jointes

#[component]
pub fn AttachmentAction(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Ghost.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::IconXs.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(default = "button")] r#type: &'static str,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <Button
            r#type=r#type
            data_slot="attachment-action"
            variant=variant
            size=size
            disabled=disabled
            render=render.unwrap_or_else(As::button)
            class=Signal::derive(move || cn!("cn-attachment-action", class.get().unwrap_or_default()))
        >
            {children.map(|c| c())}
        </Button>
    }
}

/// Zone cliquable qui recouvre toute la pièce jointe.
#[component]
pub fn AttachmentTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let native = render.is_none();
    render
        .unwrap_or_else(As::button)
        .slot("attachment-trigger")
        .class(Signal::derive(move || {
            cn!("cn-attachment-trigger absolute inset-0 z-10 outline-none", class.get().unwrap_or_default())
        }))
        .attrs([("type", Signal::stored(native.then(|| "button".to_string())))])
        .view(children)
}
