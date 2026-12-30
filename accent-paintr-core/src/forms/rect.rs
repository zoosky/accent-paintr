use crate::{Canvas, Center, Ellipse, FlatIterPath, P2, Paint, Scale, Translate, V2};
use arrayvec::ArrayVec;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Rect {
    pub bottom_left: P2,
    pub width: f32,
    pub height: f32,
}

impl Paint for Rect {
    fn paint(&self, c: &mut Canvas) {
        c.paint(FlatIterPath::new(self.vertices(), /*closed=*/ true));
    }
}

impl Rect {
    /// Returns the smallest `Rect` containing all given vertices. Without vertices, it is an empty
    /// `Rect` at the origin.
    pub fn extent(vertices: impl Iterator<Item = P2>) -> Self {
        let (min, max) = vertices
            .fold(None, |extent, v| {
                let (min, max) = extent.unwrap_or((v, v));
                Some((
                    P2::new(min.x.min(v.x), min.y.min(v.y)),
                    P2::new(max.x.max(v.x), max.y.max(v.y)),
                ))
            })
            .unwrap_or_default();

        Self {
            bottom_left: min,
            width: max.x - min.x,
            height: max.y - min.y,
        }
    }

    pub fn vertices(&self) -> impl DoubleEndedIterator<Item = P2> + Clone + use<> {
        ArrayVec::from([
            self.bottom_left,
            self.bottom_left.translate(V2::new(0., self.height)),
            self.bottom_left.translate(V2::new(self.width, self.height)),
            self.bottom_left.translate(V2::new(self.width, 0.)),
        ])
        .into_iter()
    }
}

impl Center for Rect {
    fn center(&self) -> P2 {
        self.bottom_left
            .translate(V2::new(self.width / 2., self.height / 2.))
    }
}

impl Scale for Rect {
    fn scale(self, factor: f32) -> Self {
        let center = self.center();
        let distance = (center - self.bottom_left).length();
        let phase = Ellipse::circle(center, distance).circumphase(&self.bottom_left);
        Self {
            bottom_left: Ellipse::circle(center, distance * factor).circumpoint(phase),
            height: self.height * factor,
            width: self.width * factor,
        }
    }
}

impl Translate for Rect {
    fn translate(self, offset: V2) -> Self {
        Self {
            bottom_left: self.bottom_left.translate(offset),
            ..self
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn extent_works_everywhere() {
        let extent = |points: &[(f32, f32)]| {
            let r = Rect::extent(points.iter().map(|&(x, y)| P2::new(x, y)));
            (r.bottom_left.x, r.bottom_left.y, r.width, r.height)
        };
        assert_eq!(extent(&[(-10., -10.), (-5., -4.)]), (-10., -10., 5., 6.));
        assert_eq!(extent(&[(-1., 2.), (3., -4.)]), (-1., -4., 4., 6.));
        assert_eq!(extent(&[(2., 3.)]), (2., 3., 0., 0.));
        assert_eq!(extent(&[]), (0., 0., 0., 0.));
    }
}
