//! Les graphiques eux-mêmes, qui réunissent des séries et des axes.

use super::layout::{ChartMargin, ChartSize, Layout};
use super::surface::{Kind, Setup, surface};
use super::value::ChartRow;
use leptos::prelude::*;

/// Sens des catégories : de gauche à droite, ou de haut en bas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartLayout {
    #[default]
    Horizontal,
    Vertical,
}

impl From<ChartLayout> for Layout {
    fn from(layout: ChartLayout) -> Self {
        match layout {
            ChartLayout::Horizontal => Self::Horizontal,
            ChartLayout::Vertical => Self::Vertical,
        }
    }
}

/// Graphique à barres.
///
/// ```ignore
/// <BarChart data=chart_rows! { month, desktop; "Jan", 300; "Feb", 550 }>
///     <CartesianGrid vertical=false />
///     <XAxis data_key="month" tick_line=false axis_line=false />
///     <ChartTooltip><ChartTooltipContent /></ChartTooltip>
///     <Bar data_key="desktop" fill="var(--color-desktop)" radius=4 />
/// </BarChart>
/// ```
#[component]
pub fn BarChart(
    /// Une ligne par catégorie.
    #[prop(into)]
    data: Signal<Vec<ChartRow>>,
    #[prop(optional)] layout: ChartLayout,
    #[prop(optional)] margin: ChartMargin,
    /// Écart entre les barres d'une même catégorie.
    #[prop(into, default = 4.into())]
    bar_gap: ChartSize,
    /// Écart laissé de chaque côté d'une catégorie.
    #[prop(into, default = "10%".into())]
    bar_category_gap: ChartSize,
    /// Épaisseur des barres qui n'en fixent pas une.
    #[prop(into, optional)]
    bar_size: Option<ChartSize>,
    #[prop(into, optional)] on_mouse_leave: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let setup = Setup {
        layout: layout.into(),
        margin,
        bar_gap,
        category_gap: bar_category_gap,
        bar_size,
        on_mouse_leave,
        ..Setup::new(Kind::Bar, data)
    };
    surface(setup, children)
}

/// Graphique qui mêle des barres, des lignes et des aires.
#[component]
pub fn ComposedChart(
    #[prop(into)] data: Signal<Vec<ChartRow>>,
    #[prop(optional)] layout: ChartLayout,
    #[prop(optional)] margin: ChartMargin,
    #[prop(into, default = 4.into())] bar_gap: ChartSize,
    #[prop(into, default = "10%".into())] bar_category_gap: ChartSize,
    #[prop(into, optional)] bar_size: Option<ChartSize>,
    #[prop(into, optional)] on_mouse_leave: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let setup = Setup {
        layout: layout.into(),
        margin,
        bar_gap,
        category_gap: bar_category_gap,
        bar_size,
        on_mouse_leave,
        ..Setup::new(Kind::Composed, data)
    };
    surface(setup, children)
}

/// Graphique d'aires.
#[component]
pub fn AreaChart(
    #[prop(into)] data: Signal<Vec<ChartRow>>,
    #[prop(optional)] layout: ChartLayout,
    #[prop(optional)] margin: ChartMargin,
    #[prop(into, optional)] on_mouse_leave: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    surface(Setup { layout: layout.into(), margin, on_mouse_leave, ..Setup::new(Kind::Area, data) }, children)
}

/// Graphique de lignes.
#[component]
pub fn LineChart(
    #[prop(into)] data: Signal<Vec<ChartRow>>,
    #[prop(optional)] layout: ChartLayout,
    #[prop(optional)] margin: ChartMargin,
    #[prop(into, optional)] on_mouse_leave: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    surface(Setup { layout: layout.into(), margin, on_mouse_leave, ..Setup::new(Kind::Line, data) }, children)
}

/// Camembert ou anneau. Les données se donnent à chaque [`Pie`](super::Pie).
#[component]
pub fn PieChart(
    #[prop(optional)] margin: ChartMargin,
    #[prop(into, optional)] on_mouse_leave: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let setup =
        Setup { layout: Layout::Centric, margin, on_mouse_leave, ..Setup::new(Kind::Pie, Signal::stored(vec![])) };
    surface(setup, children)
}

/// Graphique en radar.
#[component]
pub fn RadarChart(
    #[prop(into)] data: Signal<Vec<ChartRow>>,
    #[prop(optional)] margin: ChartMargin,
    #[prop(into, default = "50%".into())] cx: ChartSize,
    #[prop(into, default = "50%".into())] cy: ChartSize,
    #[prop(into, default = 0.into())] inner_radius: ChartSize,
    #[prop(into, default = "80%".into())] outer_radius: ChartSize,
    /// Angle de la première catégorie, en degrés : 90 est en haut.
    #[prop(into, default = 90.0)]
    start_angle: f64,
    #[prop(into, default = -270.0)] end_angle: f64,
    #[prop(into, optional)] on_mouse_leave: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let mut setup = Setup { layout: Layout::Centric, margin, on_mouse_leave, ..Setup::new(Kind::Radar, data) };
    setup.polar.cx = cx;
    setup.polar.cy = cy;
    setup.polar.inner = inner_radius;
    setup.polar.outer = outer_radius;
    setup.polar.start = start_angle;
    setup.polar.end = end_angle;
    surface(setup, children)
}

/// Barres enroulées autour d'un centre.
#[component]
pub fn RadialBarChart(
    #[prop(into)] data: Signal<Vec<ChartRow>>,
    #[prop(optional)] margin: ChartMargin,
    #[prop(into, default = "50%".into())] cx: ChartSize,
    #[prop(into, default = "50%".into())] cy: ChartSize,
    #[prop(into, default = 0.into())] inner_radius: ChartSize,
    #[prop(into, default = "80%".into())] outer_radius: ChartSize,
    #[prop(into, default = 0.0)] start_angle: f64,
    #[prop(into, default = 360.0)] end_angle: f64,
    #[prop(into, default = 4.into())] bar_gap: ChartSize,
    #[prop(into, default = "10%".into())] bar_category_gap: ChartSize,
    #[prop(into, optional)] bar_size: Option<ChartSize>,
    #[prop(into, optional)] on_mouse_leave: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let mut setup = Setup {
        layout: Layout::Radial,
        margin,
        bar_gap,
        category_gap: bar_category_gap,
        bar_size,
        on_mouse_leave,
        ..Setup::new(Kind::RadialBar, data)
    };
    setup.polar.cx = cx;
    setup.polar.cy = cy;
    setup.polar.inner = inner_radius;
    setup.polar.outer = outer_radius;
    setup.polar.start = start_angle;
    setup.polar.end = end_angle;
    surface(setup, children)
}
