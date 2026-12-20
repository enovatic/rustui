//! Champs de saisie des composantes et menu des formats.

use super::color::{clamp, fixed, split_unit, wrap_hue};
use super::controls::{channel_range, read_channel, resolve_space, snap, with_channel};
use super::{
    ColorPickerChannel, ColorPickerColor, ColorPickerColorSpace, ColorPickerFormat, ctx, format_color, parse_color,
    present, revert_on_escape,
};
use crate::behavior::{Controlled, ElementSlot};
use crate::cn;
use crate::components::button::{InputGroupAddon, input_group_button_as};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::field::InputGroupInput;
use crate::components::generated::{ButtonVariant, InputGroup, InputGroupAddonAlign, InputGroupButtonSize};
use crate::components::misc::{Orientation, Separator};
use crate::icons::{Icon, lucide};
use crate::overlay::Align;
use crate::overlay::dom::{RoundUp, num};
use crate::overlay::popup::ClickOwner;
use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::web_sys::KeyboardEvent;

/// Ce que montre un champ : une composante, ou les six chiffres hexadécimaux.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorPickerField {
    Hex,
    Channel(ColorPickerChannel),
}

impl From<ColorPickerChannel> for ColorPickerField {
    fn from(channel: ColorPickerChannel) -> Self {
        Self::Channel(channel)
    }
}

impl ColorPickerField {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Hex => "hex",
            Self::Channel(channel) => channel.as_str(),
        }
    }
}

impl ColorPickerFormat {
    fn fields(self) -> (ColorPickerColorSpace, Vec<ColorPickerField>) {
        let space = match self {
            Self::Hex => return (ColorPickerColorSpace::Rgb, vec![ColorPickerField::Hex]),
            Self::Rgb => ColorPickerColorSpace::Rgb,
            Self::Hsl => ColorPickerColorSpace::Hsl,
            Self::Hsb => ColorPickerColorSpace::Hsv,
            Self::Oklch => ColorPickerColorSpace::Oklch,
        };
        (space, space.channels().map(ColorPickerField::Channel).to_vec())
    }
}

fn field_text(color: &ColorPickerColor, space: ColorPickerColorSpace, field: ColorPickerField) -> String {
    let channel = match field {
        ColorPickerField::Hex => {
            return format_color(&color.with_alpha(1.0), ColorPickerFormat::Hex)[1..].to_uppercase();
        }
        ColorPickerField::Channel(ColorPickerChannel::Alpha) => {
            return format!("{}%", num((color.alpha * 100.0).round_ties_up()));
        }
        ColorPickerField::Channel(channel) => channel,
    };
    let value = read_channel(color, space, channel);
    match channel {
        ColorPickerChannel::Chroma => fixed(value, 3),
        _ if space == ColorPickerColorSpace::Oklch => fixed(value, 1),
        _ => num(value.round_ties_up()),
    }
}

/// Un nombre tapé, avec une virgule ou un point.
fn typed_number(text: &str) -> Option<f64> {
    let text = text.strip_prefix('+').unwrap_or(text);
    let bare = text.strip_prefix('-').unwrap_or(text);
    let (whole, decimals) = bare.split_once(['.', ',']).unwrap_or((bare, ""));
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    if text.starts_with("+-") || !digits(whole) || !digits(decimals) || (whole.is_empty() && decimals.is_empty()) {
        return None;
    }
    text.replace(',', ".").parse().ok()
}

/// Lit une composante tapée. Le code hexadécimal garde l'opacité en cours sauf s'il porte la sienne ; `%` est une part de
/// l'étendue de la composante, comme en CSS ; une teinte accepte une unité d'angle et fait le tour : -30 vaut 330.
fn read_field(
    text: &str,
    color: &ColorPickerColor,
    space: ColorPickerColorSpace,
    field: ColorPickerField,
) -> Option<ColorPickerColor> {
    let channel = match field {
        ColorPickerField::Hex => {
            let text = text.trim();
            let digits = text.strip_prefix('#').unwrap_or(text);
            if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return None;
            }
            let read = parse_color(digits)?;
            return Some(if matches!(digits.len(), 4 | 8) { read } else { read.with_alpha(color.alpha) });
        }
        ColorPickerField::Channel(channel) => channel,
    };
    let text = text.trim().to_lowercase();
    let (value, unit) = split_unit(&text, &["%", "°", "deg", "grad", "rad", "turn"]);
    let value = typed_number(value.trim_end()).filter(|value| value.is_finite())?;
    if channel == ColorPickerChannel::Hue {
        let degrees = match unit {
            Some("%") => return None,
            Some("rad") => (value * 180.0) / std::f64::consts::PI,
            Some("grad") => value * 0.9,
            Some("turn") => value * 360.0,
            _ => value,
        };
        return Some(with_channel(color, space, channel, wrap_hue(degrees)));
    }
    if unit.is_some_and(|unit| unit != "%") {
        return None;
    }
    if channel == ColorPickerChannel::Alpha {
        return Some(color.with_alpha(clamp(value / 100.0, 0.0, 1.0)));
    }
    let (max, _) = channel_range(space, channel);
    let scaled = if unit.is_some() { (value * max) / 100.0 } else { value };
    Some(with_channel(color, space, channel, clamp(scaled, 0.0, max)))
}

/// Les flèches avancent un champ d'un pas, Page de dix.
fn key_step(key: &str) -> Option<f64> {
    Some(match key {
        "ArrowUp" => 1.0,
        "ArrowDown" => -1.0,
        "PageUp" => 10.0,
        "PageDown" => -10.0,
        _ => return None,
    })
}

/// Chaque champ part de la largeur de sa plus longue valeur ; une ligne trop courte les réduit tous en proportion.
fn field_width(space: ColorPickerColorSpace, field: ColorPickerField) -> &'static str {
    match field {
        ColorPickerField::Hex => "flex-[1_1_calc(5.8ch+0.75rem)] uppercase",
        ColorPickerField::Channel(ColorPickerChannel::Alpha) => "flex-[1_1_calc(4.8ch+0.75rem)]",
        _ if space != ColorPickerColorSpace::Oklch => "flex-[1_1_calc(3.25ch+0.75rem)]",
        ColorPickerField::Channel(ColorPickerChannel::Lightness) => "flex-[1_1_calc(3.7ch+0.75rem)]",
        _ => "flex-[1_1_calc(4.7ch+0.75rem)]",
    }
}

/// Une composante dans un champ sans bordure, à placer dans un `InputGroup`.
///
/// Le texte est lu à la sortie du champ et sur Entrée ; les flèches haut et bas l'avancent d'un pas, de dix avec Maj.
#[component]
pub fn ColorPickerChannelInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Une composante, ou [`ColorPickerField::Hex`].
    #[prop(into)]
    channel: ColorPickerField,
    #[prop(into, optional)] color_space: Option<ColorPickerColorSpace>,
) -> impl IntoView {
    let ctx = ctx();
    let part = match channel {
        ColorPickerField::Hex => None,
        ColorPickerField::Channel(part) => Some(part),
    };
    let space = part.map_or(ColorPickerColorSpace::Rgb, |part| resolve_space(part, color_space));
    let field = ElementSlot::new();
    // `None` tant que le champ montre la valeur, et non une saisie en cours.
    let text = RwSignal::new(None::<String>);
    let current = Memo::new(move |_| field_text(&ctx.display.get(), space, channel));
    let shown = move || text.get().unwrap_or_else(|| current.get());
    revert_on_escape(field, Signal::derive(move || text.read().is_some()), move || text.set(None));
    let read = move || {
        // Le navigateur annonce aussi la perte du focus d'un champ qu'on vient de supprimer avec son panneau.
        let Some(typed) = text.try_get_untracked().flatten() else { return };
        text.set(None);
        if typed != current.get_untracked()
            && let Some(next) = read_field(&typed, &ctx.display.get_untracked(), space, channel)
        {
            ctx.change(Some(next));
        }
    };
    let on_key = move |ev: KeyboardEvent| {
        if ev.default_prevented() || ctx.copy_on_shortcut(&ev) {
            return;
        }
        if ev.key() == "Enter" {
            return read();
        }
        let (Some(step), Some(part)) = (key_step(&ev.key()), part) else { return };
        if !ctx.can_edit() {
            return;
        }
        ev.prevent_default();
        let Some(from) = read_field(&untrack(shown), &ctx.display.get_untracked(), space, channel) else { return };
        let unit = match part {
            ColorPickerChannel::Alpha => 0.01,
            ColorPickerChannel::Chroma => 0.001,
            _ => 1.0,
        };
        let delta = step * unit * if ev.shift_key() { 10.0 } else { 1.0 };
        let next = snap(read_channel(&from, space, part) + delta, unit);
        let (max, _) = channel_range(space, part);
        let next = if part == ColorPickerChannel::Hue { wrap_hue(next) } else { clamp(next, 0.0, max) };
        text.set(None);
        ctx.change(Some(with_channel(&from, space, part, next)));
    };
    // Un champ numérique est annoncé avec ses bornes.
    let spin = part.is_some();
    let max =
        part.map(|part| num(if part == ColorPickerChannel::Alpha { 100.0 } else { channel_range(space, part).0 }));
    let label = part.map_or(ctx.labels().hex, |part| ctx.labels().channel(part));
    view! {
        <InputGroupInput
            attr:value=shown
            prop:value=shown
            attr:inputmode=if spin { "decimal" } else { "text" }
            attr:maxlength=if spin { "8" } else { "9" }
            disabled=ctx.disabled
            attr:readonly=move || ctx.read_only.get()
            attr:autocomplete="off"
            {..custom_attribute("autocorrect", "off")}
            attr:autocapitalize="off"
            attr:spellcheck="false"
            attr:aria-label=label
            attr:role=spin.then_some("spinbutton")
            attr:aria-valuemin=spin.then_some("0")
            attr:aria-valuemax=max
            attr:aria-valuenow=move || spin.then(|| current.get().trim_end_matches('%').to_string())
            attr:aria-valuetext=move || spin.then(shown)
            attr:data-channel=channel.as_str()
            class=Signal::derive(move || {
                cn!(
                    "h-auto min-w-0 self-stretch pr-1 pl-2 tabular-nums",
                    field_width(space, channel),
                    class.get().unwrap_or_default()
                )
            })
            on:input=move |ev| text.set(Some(event_target_value(&ev)))
            on:blur=move |_| read()
            on:keydown=on_key
        />
    }
    .add_any_attr(field.capture())
}

/// Le bouton du format est en retrait du premier séparateur autant que du bord, dans chaque style.
const FORMAT_ADDON_CLASS: &str = "style-vega:pr-1 style-nova:pr-[0.2rem] style-maia:pr-1.25 style-maia:pl-2.25 style-lyra:pr-[0.2rem] style-mira:pr-[0.225rem] style-luma:pr-1.25 style-luma:pl-2.25 style-rhea:pr-[0.2rem] style-sera:pr-0";

fn divider() -> impl IntoView {
    view! { <Separator orientation=Orientation::Vertical attr:aria-hidden="true" /> }
}

/// Menu des formats et composantes de la valeur, en champs accolés : un champ hexadécimal, ou trois composantes, plus
/// l'opacité si le sélecteur la prend.
#[component]
pub fn ColorPickerFields(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Format affiché, imposé. Il ne change pas l'écriture de la valeur.
    #[prop(into, optional)]
    format: MaybeProp<ColorPickerFormat>,
    /// Format affiché au départ. Par défaut, celui du sélecteur.
    #[prop(into, optional)]
    default_format: Option<ColorPickerFormat>,
    #[prop(into, optional)] on_format_change: Option<Callback<ColorPickerFormat>>,
    /// Formats du menu. Un seul format masque le menu.
    #[prop(into, default = ColorPickerFormat::ALL.to_vec())]
    formats: Vec<ColorPickerFormat>,
) -> impl IntoView {
    let ctx = ctx();
    let start = default_format.unwrap_or_else(|| ctx.format.get_untracked());
    let state = Controlled::new(move || format.get(), start, on_format_change);
    let shown = Memo::new(move |_| state.get());
    Effect::new(move |_| ctx.fields_format.set(Some(shown.get())));
    on_cleanup(move || {
        ctx.fields_format.try_set(None);
    });
    let menu = formats.len() > 1;
    let listed = move || {
        let (space, fields) = shown.get().fields();
        fields.into_iter().enumerate().map(|(index, field)| (index, space, field)).collect::<Vec<_>>()
    };
    let alpha = Memo::new(move |_| ctx.alpha.get());
    view! {
        <InputGroup
            data_slot="color-picker-fields"
            attr:dir="ltr"
            attr:data-disabled=move || present(ctx.disabled.get())
            class=class
        >
            {menu
                .then(|| {
                    view! {
                        <InputGroupAddon align=InputGroupAddonAlign::InlineStart class=FORMAT_ADDON_CLASS>
                            <FormatMenu shown=shown formats=formats on_pick=move |format| state.set(format) />
                        </InputGroupAddon>
                    }
                })}
            <div class="flex min-w-0 flex-1 self-stretch">
                // Clé complète : d'un format à l'autre, les champs sont recréés. Réutilisés, ils garderaient leurs anciens
                // écouteurs (tachys 0.2.19).
                <For each=listed key=|field| *field let((index, space, field))>
                    {(menu || index > 0).then(divider)}
                    <ColorPickerChannelInput channel=field color_space=space />
                </For>
                {move || {
                    alpha
                        .get()
                        .then(|| {
                            view! {
                                {divider()}
                                <ColorPickerChannelInput
                                    channel=ColorPickerChannel::Alpha
                                    class="w-[calc(4.8ch+0.75rem)] flex-none"
                                />
                            }
                        })
                }}
            </div>
        </InputGroup>
    }
}

/// La valeur sans le nom de sa fonction : `rgb(1 2 3)` donne `1 2 3`.
fn inside(text: &str) -> &str {
    text.split_once('(').map_or(text, |(_, inside)| inside.strip_suffix(')').unwrap_or(inside))
}

#[component]
fn FormatMenu(
    shown: Memo<ColorPickerFormat>,
    formats: Vec<ColorPickerFormat>,
    #[prop(into)] on_pick: Callback<ColorPickerFormat>,
) -> impl IntoView {
    let ctx = ctx();
    let trigger = input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs)
        .slot("color-picker-format-trigger")
        .with_class("gap-1 text-xs font-medium".to_string())
        .attr("aria-label", Signal::derive(move || format!("{}, {}", ctx.labels().format, shown.get().label())));
    let pick = move |name: String| {
        if let Some(format) = ColorPickerFormat::ALL.iter().find(|format| format.as_str() == name) {
            on_pick.run(*format);
        }
    };
    let formats = StoredValue::new(formats);
    view! {
        // Un clic dans le menu ne compte pas comme un clic sur l'ornement, qui donnerait le focus à un champ.
        <Provider value=ClickOwner(None)>
            <DropdownMenu>
                <DropdownMenuTrigger render=trigger disabled=ctx.disabled>
                    {move || shown.get().label()}
                    <Icon icon=lucide::CHEVRON_DOWN_ICON />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-auto min-w-56">
                    <DropdownMenuRadioGroup
                        value=Signal::derive(move || shown.get().as_str().to_string())
                        on_value_change=pick
                    >
                        {formats
                            .get_value()
                            .into_iter()
                            .map(|format| {
                                let written = move || {
                                    inside(&format_color(&ctx.display.get(), format)).to_string()
                                };
                                view! {
                                    <DropdownMenuRadioItem value=format.as_str() close_on_click=true>
                                        <span class="w-12 shrink-0 font-medium">{format.label()}</span>
                                        <span class="text-muted-foreground truncate text-xs tabular-nums">
                                            {written}
                                        </span>
                                    </DropdownMenuRadioItem>
                                }
                            })
                            .collect_view()}
                    </DropdownMenuRadioGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </Provider>
    }
}
