use polycool::Poly;

use crate::{path::{Cubic, Path}, vec::Vec2};


struct Hermite {
    p0: Vec2,
    v0: Vec2,
    p1: Vec2,
    v1: Vec2
}

impl Hermite {
    fn as_cubic(&self) -> Cubic {
        // H(t)        =        p0 B0(t) +   (p0 + (1/3)v0) B1(t) +   (p1 - (1/3)v1) B2(t) +        p1 B3(t)
        Cubic {
            p0: self.p0,
            p1: self.p0 + self.v0/3.0,
            p2: self.p1 - self.v1/3.0,
            p3: self.p1,
        }
    }
}

pub trait Scalar {
    fn sq(self) -> Self;
}

impl Scalar for f32 {
    fn sq(self) -> Self {
        self * self
    }
}

struct OffsetCubic {
    orig: Cubic,
    approx: Cubic,
    offset: f32, 
    poly: Poly<7>,
}

fn make_poly([b0, b1, b2, b3, b4, b5, b6]: [f32; 7]) -> Poly<7> {
    Poly::new([
        b0 as f64,
        6.0 * (b1 - b0) as f64,
        15.0 * (b0 - 2.0 * b1 + b2) as f64,
        20.0 * (-b0 + 3.0 * b1 - 3.0 * b2 + b3) as f64,
        15.0 * (b0 - 4.0 * b1 + 6.0 * b2 - 4.0 * b3 + b4) as f64,
        6.0 * (-b0 + 5.0 * b1 - 10.0 * b2 + 10.0 * b3 - 5.0 * b4 + b5) as f64,
        (b0 - 6.0 * b1 + 15.0 * b2 - 20.0 * b3 + 15.0 * b4 - 6.0 * b5 + b6) as f64
    ])
}

impl OffsetCubic {
    fn eval_curve_and_derivative(offset: f32, p: Vec2, tan: Vec2, curv: f32) -> (Vec2, Vec2) {
        let point = p + tan.norm().turn90() * offset;
        let deriv = tan * (1.0 - offset * curv);
        (point, deriv)
    }

    fn from_cubic_and_offset(cubic: Cubic, offset: f32) -> Option<Self> {
        // TODO: Potentially do more on numerical hardening instead of exiting out
        let ((tan0, tan1), (curv0, curv1)) = get_cubic_data(&cubic)?;
        let (p0, v0) = Self::eval_curve_and_derivative(offset, cubic.p0, tan0, curv0);
        let (p1, v1) = Self::eval_curve_and_derivative(offset, cubic.p3, tan1, curv1);

        let hermite = Hermite { p0, p1, v0, v1 };

        let i0 = cubic.p0 - hermite.p0;
        let i1 = cubic.p1 - hermite.p0 - hermite.v0/3.0;
        let i2 = cubic.p2 - hermite.p1 + hermite.v1/3.0;
        let i3 = cubic.p3 - hermite.p1;

        let Vec2 { x: x0, y: y0 } = i0;
        let Vec2 { x: x1, y: y1 } = i1;
        let Vec2 { x: x2, y: y2 } = i2;
        let Vec2 { x: x3, y: y3 } = i3;

        let coeffs = [
            x0.sq() + y0.sq(),
            x0*x1 + y0*y1,
            0.4*x0*x2 + 0.6*x1.sq() + 0.4*y0*y2 + 0.6*y1.sq(),
            0.1*x0*x3 + 0.9*x1*x2 + 0.1*y0*y3 + 0.9*y1*y2,
            0.4*x1*x3 + 0.6*x2.sq() + 0.4*y1*y3 + 0.6*y2.sq(),
            x2*x3 + y2*y3,
            x3.sq() + y3.sq(),
        ];
 
        Some(Self {
            orig: cubic,
            approx: hermite.as_cubic(),
            offset,
            poly: make_poly(coeffs),
        })
    }

    fn eval_error(&self, t: f32) -> f32 {
        (self.poly.eval(t as f64).abs() as f32 - self.offset.sq()).abs()
    }

    fn compute_max_error2(&self) -> Option<(f32, f32)> {
        const EPSILON: f64 = 1e-3;
        let troots = self.poly.deriv().roots_between(0.0, 1.0, EPSILON);


        if troots.is_empty() { return None; }

        let mut local_max_err = (-1.0, 0.0);
        for troot in troots {
            let max = (troot as f32, self.eval_error(troot as f32));

            if max.1 > local_max_err.1 {
                local_max_err = max;
            }
        }

        Some(local_max_err)

    }

    fn split(&self, t_subdiv: f32) -> (Option<OffsetCubic>, Option<OffsetCubic>) {
        let (cubic1, cubic2) = self.orig.split_at(t_subdiv);
        // TODO: can probably be optimized by the information we already have
        let oc1 = Self::from_cubic_and_offset(cubic1, self.offset);
        let oc2 = Self::from_cubic_and_offset(cubic2, self.offset);
        (oc1, oc2)
    }
}

struct Approx<'a> {
    dest: &'a mut Path,
    resulting_scale: f32
}

#[derive(Debug, Clone, Copy)]
pub struct DegenerateCurveError(());

impl<'a> Approx<'a> {
    const MAX_SUBDIV: usize = 10;

    fn approx(dest: &'a mut Path, source: Cubic, offset: f32, resulting_scale: f32) -> Result<(), DegenerateCurveError> {
        let Some(oc) = OffsetCubic::from_cubic_and_offset(source, offset) else {
            return Err(DegenerateCurveError(()));
        };
        dest.move_to(oc.approx.p0);
        let mut approx = Approx { dest, resulting_scale };

        approx.make_offset_recursively(oc, 0);

        Ok(())
    }

    fn make_offset_recursively(&mut self, oc: OffsetCubic, level: usize) {
        let (t_subdiv, max_err) = self.get_max_error(&oc);
        let approx = &oc.approx;
        let threshold = 0.25 / self.resulting_scale;
        if max_err <= threshold || level >= Self::MAX_SUBDIV {
            self.dest.curve_to(approx.p1, approx.p2, approx.p3);
            return;
        }
        let next_level = level + 1;
        let (oc1, oc2) = oc.split(t_subdiv);

        // If we get None for oc1 or oc2 it means that we've somehow ended up with a curve with
        // (p0 == p1 == p2 == p3), due to splitting. This really shouldn't be possible so ideally
        // you'd unwrap, but I guess just doing nothing is also fine.
        if let Some(oc1) = oc1 {
            self.make_offset_recursively(oc1, next_level);
        }
        if let Some(oc2) = oc2 {
            self.make_offset_recursively(oc2, next_level);
        }
    }

    fn get_max_error(&self, oc: &OffsetCubic) -> (f32, f32) {
        if let Some((t_subdiv, max_err)) = oc.compute_max_error2() {
            return (t_subdiv, max_err.sqrt());
        }
        (0.5, oc.eval_error(0.5).sqrt())
    }
}

fn get_cubic_data(cubic: &Cubic) -> Option<((Vec2, Vec2), (f32, f32))> {
    let (tan0, tan1) = cubic.tangents();
    let (tan0, tan1) = (tan0 * 3.0, tan1 * 3.0);

    const EPSILON: f32 = 1e-6;
    if tan0.length_squared() < EPSILON || tan1.length_squared() < EPSILON {
        // even with all the numerical robustness of Cubic::tangents() it can still be zero 
        // (p0 == p1 == p2 == p3), so a degenerate bezier. In this case we can't build an offset
        // curve.
        return None;
    }

    let derivative1 = cubic.derivative();
    let derivative2 = derivative1.derivative();

    fn get_curvature(d1: Vec2, d2: Vec2) -> f32 {
        // κ = (x'y'' - y'x'')/(x'² + y'²)^(3 / 2)

        let num = d1.x * d2.y - d1.y * d2.x;
        let denom = d1.x.hypot(d1.y);
        num/(denom * denom * denom)
    }

    let curv0 = get_curvature(tan0, derivative2.p0);
    let curv1 = get_curvature(tan1, derivative2.p1);

    Some(((tan0, tan1), (curv0, curv1)))
}

pub fn compute_offset_curve(dest: &mut Path, cubic: Cubic, offset: f32, resulting_scale: f32) -> Result<(), DegenerateCurveError> {
    // Peformence and low curve count is hard, and since this is only for reasarch I suppose this approach
    // is fine
    Approx::approx(dest, cubic, offset, resulting_scale)
}

