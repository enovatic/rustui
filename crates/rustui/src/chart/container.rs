//! Conteneur d'un graphique : couleurs et libellés des séries, taille suivie en continu.

use super::surface::{ChartView, Frame};
use super::value::js_round;
use crate::behavior::auto_id;
use crate::cn;
use crate::overlay::dom::observe_size;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
enum Color {
    #[default]
    None,
    Same(String),
    Themes([String; 2]),
}

/// Libellé, couleur et icône d'une série.
#[derive(Clone, Default)]
pub struct ChartEntry {
    label: Option<String>,
    color: Color,
    icon: Option<ChartView<()>>,
}

impl ChartEntry {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: Some(label.into()), ..Self::default() }
    }

    /// Une couleur sans libellé.
    pub fn unnamed() -> Self {
        Self::default()
    }

    /// Couleur, la même en clair et en sombre. Lue dans le graphique par `var(--color-<clé>)`.
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Color::Same(color.into());
        self
    }

    /// Une couleur pour le thème clair, une pour le sombre.
    pub fn theme(mut self, light: impl Into<String>, dark: impl Into<String>) -> Self {
        self.color = Color::Themes([light.into(), dark.into()]);
        self
    }

    /// Icône montrée à la place de la pastille de couleur.
    pub fn icon<V: IntoView + 'static>(mut self, icon: impl Fn() -> V + Send + Sync + 'static) -> Self {
        self.icon = Some((move |()| icon()).into());
        self
    }

    pub(crate) fn name(&self) -> Option<&str> {
        self.label.as_deref()
    }

    pub(crate) fn drawn_icon(&self) -> Option<AnyView> {
        self.icon.as_ref().map(|icon| icon.draw(()))
    }
}

/// Séries d'un graphique, par clé.
///
/// ```
/// use rustui::{ChartConfig, ChartEntry};
/// let config = ChartConfig::new().entry("desktop", ChartEntry::new("Desktop").color("var(--chart-1)"));
/// assert_eq!(config.label("desktop"), Some("Desktop"));
/// ```
#[derive(Clone, Default)]
pub struct ChartConfig(Arc<Vec<(String, ChartEntry)>>);

impl ChartConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn entry(mut self, key: impl Into<String>, entry: ChartEntry) -> Self {
        Arc::make_mut(&mut self.0).push((key.into(), entry));
        self
    }

    pub(crate) fn get(&self, key: &str) -> Option<&ChartEntry> {
        self.0.iter().find(|(name, _)| name == key).map(|(_, entry)| entry)
    }

    /// Libellé d'une série.
    pub fn label(&self, key: &str) -> Option<&str> {
        self.get(key)?.name()
    }

    fn css(&self, id: &str) -> Option<String> {
        let theme = |prefix: &str, i: usize| {
            let colors = self.0.iter().filter_map(|(key, entry)| {
                let color = match &entry.color {
                    Color::None => return None,
                    Color::Same(color) => color,
                    Color::Themes(colors) => &colors[i],
                };
                Some(format!("  --color-{key}: {color};"))
            });
            let colors: Vec<String> = colors.collect();
            (!colors.is_empty()).then(|| format!("\n{prefix} [data-chart={id}] {{\n{}\n}}\n", colors.join("\n")))
        };
        Some(format!("{}\n{}", theme("", 0)?, theme(".dark", 1)?))
    }
}

/// Cadre d'un graphique : il donne aux séries leurs couleurs et au dessin sa taille.
///
/// ```ignore
/// <ChartContainer config=ChartConfig::new().entry("desktop", ChartEntry::new("Desktop").color("var(--chart-1)"))>
///     <BarChart data=data>
///         <XAxis data_key="month" />
///         <Bar data_key="desktop" fill="var(--color-desktop)" radius=4 />
///     </BarChart>
/// </ChartContainer>
/// ```
#[component]
pub fn ChartContainer(
    config: ChartConfig,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Suffixe de `data-chart`. Engendré s'il manque.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let id = auto_id(id);
    let id = Signal::derive(move || id.get().map(|id| format!("chart-{id}")));
    let size = RwSignal::new((320.0, 200.0));
    let frame = NodeRef::<leptos::html::Div>::new();
    Effect::new(move || {
        let Some(el) = frame.get() else { return };
        let el: HtmlElement = el.unchecked_into();
        let measured = el.clone();
        let measure = move || {
            let now = (js_round(measured.client_width().into()), js_round(measured.client_height().into()));
            if size.get_untracked() != now {
                size.set(now);
            }
        };
        let rect = el.get_bounding_client_rect();
        let start = (js_round(rect.width()), js_round(rect.height()));
        if size.get_untracked() != start {
            size.set(start);
        }
        observe_size(&el, measure);
    });
    provide_context(config.clone());
    provide_context(Frame(size.into()));
    view! {
        <div
            data-slot="chart"
            data-chart=move || id.get()
            class=move || cn!(
                "cn-chart flex aspect-video justify-center text-xs [&_.recharts-cartesian-axis-tick_text]:fill-muted-foreground [&_.recharts-cartesian-grid_line[stroke='#ccc']]:stroke-border/50 [&_.recharts-curve.recharts-tooltip-cursor]:stroke-border [&_.recharts-dot[stroke='#fff']]:stroke-transparent [&_.recharts-layer]:outline-hidden [&_.recharts-polar-grid_[stroke='#ccc']]:stroke-border [&_.recharts-radial-bar-background-sector]:fill-muted [&_.recharts-rectangle.recharts-tooltip-cursor]:fill-muted [&_.recharts-reference-line_[stroke='#ccc']]:stroke-border [&_.recharts-sector]:outline-hidden [&_.recharts-sector[stroke='#fff']]:stroke-transparent [&_.recharts-surface]:outline-hidden",
                class.get().unwrap_or_default()
            )
        >
            <ChartStyle id config />
            <div class="recharts-responsive-container" style="width:100%;height:100%;min-width:0" node_ref=frame>
                <div style="width:0;height:0;overflow:visible">{children()}</div>
            </div>
        </div>
    }
}

/// Feuille de style qui donne sa valeur à chaque `--color-<clé>`. [`ChartContainer`] la pose déjà.
#[component]
pub fn ChartStyle(
    /// Valeur de `data-chart`.
    #[prop(into)]
    id: Signal<Option<String>>,
    config: ChartConfig,
) -> impl IntoView {
    move || config.css(&id.get()?).map(|css| view! { <style inner_html=css></style> })
}
