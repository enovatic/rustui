//! Traits et géométrie de l'encre.

use crate::overlay::dom::{RoundUp, num};

/// Position en pixels CSS depuis le coin haut gauche de la zone, puis diamètre de l'encre à cet endroit.
pub type SignaturePadPoint = [f64; 3];

/// Un trait, du contact au relâchement.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignaturePadStroke {
    pub points: Vec<SignaturePadPoint>,
    /// Retenue seulement quand la zone a une `color` ; sinon l'encre suit la couleur du texte.
    pub color: Option<String>,
}

/// Cadre de l'encre, en pixels CSS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SignaturePadBounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Au-delà d'environ 100 degrés, la tangente moyenne se retourne et le contour se pince : le trait est coupé à cet
/// endroit et chaque morceau reçoit ses propres bouts ronds.
const CORNER_COS: f64 = -0.17;

pub(super) fn round(value: f64) -> f64 {
    (value * 100.0).round_ties_up() / 100.0
}

fn pair((x, y): (f64, f64)) -> String {
    format!("{} {}", num(round(x)), num(round(y)))
}

fn circle_path(x: f64, y: f64, r: f64) -> String {
    let radius = round(r.max(0.25));
    let (r, across) = (num(radius), num(round(radius * 2.0)));
    let back = num(round(-radius * 2.0));
    format!("M{}a{r} {r} 0 1 0 {across} 0a{r} {r} 0 1 0 {back} 0Z", pair((x - radius, y)))
}

/// Un contour plein : le bord gauche à l'aller, un bout rond, le bord droit au retour, un bout rond. Tous les arcs
/// tournent dans le sens du contour : les morceaux qui se recouvrent et les boucles s'additionnent au lieu de se trouer.
fn outline_path(points: &[SignaturePadPoint]) -> String {
    let last = points.len() - 1;
    let [start_x, start_y, start_size] = points[0];
    if last == 0 {
        return circle_path(start_x, start_y, start_size / 2.0);
    }
    let (mut left, mut right) = (Vec::with_capacity(points.len()), Vec::with_capacity(points.len()));
    let (mut nx, mut ny) = (0.0, 1.0);
    for (i, [x, y, size]) in points.iter().enumerate() {
        let [ax, ay, _] = points[i.saturating_sub(1)];
        let [bx, by, _] = points[(i + 1).min(last)];
        let length = (bx - ax).hypot(by - ay);
        if length > 1e-6 {
            nx = -(by - ay) / length;
            ny = (bx - ax) / length;
        }
        let r = size / 2.0;
        left.push((x + nx * r, y + ny * r));
        right.push((x - nx * r, y - ny * r));
    }
    let middle = |a: (f64, f64), b: (f64, f64)| pair(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0));
    let end_radius = num(round(points[last][2] / 2.0));
    let start_radius = num(round(start_size / 2.0));

    let mut d = format!("M{}", pair(left[0]));
    for i in 1..last {
        d += &format!("Q{} {}", pair(left[i]), middle(left[i], left[i + 1]));
    }
    d += &format!("L{}A{end_radius} {end_radius} 0 0 0 {}", pair(left[last]), pair(right[last]));
    for i in (1..last).rev() {
        d += &format!("Q{} {}", pair(right[i]), middle(right[i], right[i - 1]));
    }
    d + &format!("L{}A{start_radius} {start_radius} 0 0 0 {}Z", pair(right[0]), pair(left[0]))
}

fn is_corner(a: SignaturePadPoint, b: SignaturePadPoint, c: SignaturePadPoint) -> bool {
    let (ux, uy) = (b[0] - a[0], b[1] - a[1]);
    let (vx, vy) = (c[0] - b[0], c[1] - b[1]);
    let lengths = ux.hypot(uy) * vx.hypot(vy);
    lengths > 0.0 && (ux * vx + uy * vy) / lengths < CORNER_COS
}

pub(super) fn points_path(points: &[SignaturePadPoint]) -> String {
    if points.is_empty() {
        return String::new();
    }
    let mut d = String::new();
    let mut start = 0;
    for i in 1..points.len().saturating_sub(1) {
        if is_corner(points[i - 1], points[i], points[i + 1]) {
            d += &outline_path(&points[start..=i]);
            start = i;
        }
    }
    d + &outline_path(&points[start..])
}

/// Contour plein d'un trait, pour l'attribut `d` d'un `<path>`. La zone et tous les exports dessinent le même.
pub fn signature_pad_stroke_path(stroke: &SignaturePadStroke) -> String {
    points_path(&stroke.points)
}

/// Cadre de l'encre, épaisseur comprise ; `None` s'il n'y en a pas.
pub fn signature_pad_bounds(strokes: &[SignaturePadStroke]) -> Option<SignaturePadBounds> {
    let mut points = strokes.iter().flat_map(|stroke| &stroke.points).peekable();
    points.peek()?;
    let (mut min, mut max) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for [x, y, size] in points {
        let r = size / 2.0;
        min = [min[0].min(x - r), min[1].min(y - r)];
        max = [max[0].max(x + r), max[1].max(y + r)];
    }
    Some(SignaturePadBounds { x: min[0], y: min[1], width: max[0] - min[0], height: max[1] - min[1] })
}

/// Compare le contenu et non l'identité : une copie de la même valeur garde l'historique. Le premier et le dernier point
/// suffisent à distinguer une copie d'une vraie modification.
pub(super) fn same_strokes(a: &[SignaturePadStroke], b: &[SignaturePadStroke]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            a.color == b.color
                && a.points.len() == b.points.len()
                && a.points.first() == b.points.first()
                && a.points.last() == b.points.last()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(points: &[SignaturePadPoint]) -> SignaturePadStroke {
        SignaturePadStroke { points: points.to_vec(), color: None }
    }

    /// Contours obtenus avec le code d'origine, exécuté par Node.
    #[test]
    fn contours_de_l_original() {
        assert_eq!(signature_pad_stroke_path(&stroke(&[])), "");
        assert_eq!(signature_pad_stroke_path(&stroke(&[[10.0, 10.0, 2.72]])), DOT);
        assert_eq!(
            signature_pad_stroke_path(&stroke(&[[10.0, 10.0, 2.0], [20.0, 12.5, 2.4], [31.3, 9.0, 1.1]])),
            CURVE
        );
        assert_eq!(
            signature_pad_stroke_path(&stroke(&[[10.0, 10.0, 2.0], [40.0, 10.0, 2.0], [12.0, 14.0, 3.0]])),
            CORNER
        );
    }

    const DOT: &str = "M8.64 10a1.36 1.36 0 1 0 2.72 0a1.36 1.36 0 1 0 -2.72 0Z";
    const CURVE: &str = "M9.76 10.97Q20.06 13.7 25.76 11.61L31.46 9.53A0.55 0.55 0 0 0 31.14 8.47Q19.94 11.3 15.09 10.17L10.24 9.03A1 1 0 0 0 9.76 10.97Z";
    const CORNER: &str = "M10 11L40 11A1 1 0 0 0 40 9L10 9A1 1 0 0 0 10 11ZM39.86 9.01L11.79 12.52A1.5 1.5 0 0 0 12.21 15.48L40.14 10.99A1 1 0 0 0 39.86 9.01Z";

    #[test]
    fn cadre_avec_l_epaisseur() {
        let bounds = signature_pad_bounds(&[stroke(&[[10.0, 10.0, 2.0], [20.0, 5.0, 4.0]])]).unwrap();
        assert_eq!(bounds, SignaturePadBounds { x: 9.0, y: 3.0, width: 13.0, height: 8.0 });
        assert!(signature_pad_bounds(&[stroke(&[])]).is_none());
    }
}
