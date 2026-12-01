use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::{affine::Affine, offset, path::{Cubic, Line, Path, PathElement, Quadratic}, vec::Vec2};

#[derive(Clone, Copy)]
pub enum Join {
    Bevel,
    Miter {
        miter_limit: f32
    },
    Round,
}

#[derive(Clone, Copy)]
pub enum Cap {
    Butt,
    Square,
    Round,
}

#[derive(Clone, Copy)]
pub struct Stroke {
    pub width: f32,
    pub join: Join,
    pub start_cap: Cap,
    pub end_cap: Cap,
}

pub fn expand_stroke(path: &Path, stroke: &Stroke, resulting_scale: f32) -> Path {
    let mut stroker = Stroker::new(stroke.clone(), resulting_scale);

    if path.is_empty() {
        return stroker.output;
    }

    let elements = path.elements();
    for element in elements {
        match element {
            &PathElement::MoveTo(position) => {
                stroker.start_pos = position;
                stroker.current_pos = position;
                stroker.finish();
            },
            &PathElement::LineTo(endpoint) => {
                let tangent = endpoint - stroker.current_pos;
                stroker.do_join(tangent);
                stroker.do_line(Line::new(stroker.current_pos, endpoint));
                stroker.current_pos = endpoint;
            },
            &PathElement::QuadTo(control, endpoint) => {
                let quad = Quadratic::new(stroker.current_pos, control, endpoint);
                let (tan0, tan1) = quad.tangents();
                stroker.do_join(tan0);
                stroker.do_cubic(quad.as_cubic());
                stroker.current_pos = endpoint;
                stroker.current_tangent = tan1.norm();
                stroker.current_pos = endpoint;
            },
            &PathElement::CurveTo(control1, control2, endpoint) => {
                let cubic = Cubic::new(stroker.current_pos, control1, control2, endpoint);
                let (tan0, tan1) = cubic.tangents();
                stroker.do_join(tan0);
                stroker.do_cubic(cubic);
                stroker.current_pos = endpoint;
                stroker.current_tangent = tan1.norm();
                stroker.current_pos = endpoint;
            }
            PathElement::Close => {
                let tangent = stroker.start_pos - stroker.current_pos;
                stroker.do_join(tangent);
                stroker.do_line(Line::new(stroker.current_pos, stroker.start_pos));
                stroker.current_pos = stroker.start_pos;
                stroker.finish_closed();
            },
        }
    }

    stroker.finish();


    stroker.output
}

pub struct Stroker {
    stroke: Stroke,
    resulting_scale: f32,

    output: Path,
    working: Path,
    forward: Path,
    backward: Path,
    current_pos: Vec2,
    start_pos: Vec2,
    current_tangent: Vec2,
    start_tangent: Vec2,
}

enum IncompleteConstructor {
    MoveTo,
    LineTo,
    QuadTo(Vec2),
    CurveTo(Vec2, Vec2)
}

impl IncompleteConstructor {
    fn complete_with_endpoint(self, dest: &mut Path, endpoint: Vec2) {
        match self {
            IncompleteConstructor::MoveTo =>
                dest.push(PathElement::MoveTo(endpoint)),
            IncompleteConstructor::LineTo =>
                dest.push(PathElement::LineTo(endpoint)),
            IncompleteConstructor::QuadTo(control) =>
                dest.push(PathElement::QuadTo(control, endpoint)),
            IncompleteConstructor::CurveTo(control1, control2) =>
                dest.push(PathElement::CurveTo(control1, control2, endpoint)),
        }
    }
}

fn circle_at(radius: f32, theta: f32) -> Vec2 {
    Vec2::new(theta.cos(), theta.sin()) * radius
}

struct CircleIter {
    i: u8,
    n: u8,
    current_angle: f32,
    angle_delta: f32,
    radius: f32,
    k: f32,

    center: Vec2,
    p0: Vec2,
}

impl Iterator for CircleIter {
    type Item = (Vec2, Vec2, Vec2);

    fn next(&mut self) -> Option<Self::Item> {
        if self.i >= self.n {
            return None;
        }
        // let sign = sweep_angle.signum();
        // let k = (4.0 / 3.0) * (0.25 * sweep_angle).abs().tan() * sign;

        let next_angle = self.current_angle + self.angle_delta;
        let p0 = circle_at(self.radius, self.current_angle);
        let p1 = p0 + circle_at(self.radius, self.current_angle + FRAC_PI_2) * self.k;
        let p3 = circle_at(self.radius, next_angle);
        let p2 = p3 - circle_at(self.radius, next_angle + FRAC_PI_2) * self.k;

        self.current_angle = next_angle;
        self.p0 = p3;
        self.i += 1;

        Some((
            self.center + p1,
            self.center + p2,
            self.center + p3
        ))
    }
}

fn circle(center: Vec2, radius: f32, start_angle: f32, sweep_angle: f32) -> impl Iterator<Item = (Vec2, Vec2, Vec2)> {
    let sign = sweep_angle.signum();
    let n = (sweep_angle.abs().min(TAU) / FRAC_PI_2).ceil() as u8;
    let angle_delta = sweep_angle / n as f32;

    let k = (4.0 / 3.0) * (0.25 * angle_delta).abs().tan() * sign;
    
    let p0 = circle_at(radius, start_angle);

    return CircleIter {
        i: 0,
        n,
        current_angle: start_angle,
        angle_delta,
        radius,
        k,
        center,
        p0,
    };
}

fn round_join(out: &mut Path, center: Vec2, norm: Vec2, angle: f32) {
    // let a = Affine::new([norm.x, -norm.y, norm.y, norm.x, center.x, center.y]);
    let a = Affine::new([norm.x,  -norm.y, norm.y, norm.x, center.x, center.y]);
    for (p1, p2, p3) in circle(Vec2::ZERO, 1.0, PI - angle, angle) {
        out.curve_to(a * p1, a * p2, a * p3);
    }
}

fn round_join_rev(out: &mut Path, center: Vec2, norm: Vec2, angle: f32) {
    // let a = Affine::new([norm.x, norm.y, norm.y, -norm.x, center.x, center.y]);
    let a = Affine::new([norm.x, norm.y, norm.y, -norm.x, center.x, center.y]);
    for (p1, p2, p3) in circle(Vec2::ZERO, 1.0, PI - angle, angle) {
        out.curve_to(a * p1, a * p2, a * p3);
    }
}

fn round_cap(out: &mut Path, center: Vec2, norm: Vec2) {
    round_join(out, center, norm, PI);
}


fn square_cap(out: &mut Path, close: bool, center: Vec2, norm: Vec2) {
    let a = Affine::new([norm.x, norm.y, -norm.y, norm.x, center.x, center.y]);
    out.line_to(a * Vec2::new(1.0, 1.0));
    out.line_to(a * Vec2::new(-1.0, 1.0));
    if close {
        out.close();
    } else {
        out.line_to(a * Vec2::new(-1.0, 0.0));
    }
}

impl Stroker {
    pub fn new(stroke: Stroke, resulting_scale: f32) -> Stroker {
        Stroker {
            stroke,
            resulting_scale,

            output: Path::new(),
            working: Path::new(),
            forward: Path::new(),
            backward: Path::new(),
            current_pos: Vec2::new(0.0, 0.0),
            start_pos: Vec2::new(0.0, 0.0),
            current_tangent: Vec2::new(0.0, 0.0),
            start_tangent: Vec2::new(0.0, 0.0)
        }
    }

    pub fn output(&self) -> &Path {
        &self.output
    }

    fn finish(&mut self) {
        if self.forward.is_empty() || self.backward.is_empty() {
            return;
        }

        self.output.extend(self.forward.elements().copied());
        let endpoint = self.backward.last_element().unwrap().endpoint().unwrap();
        let diff = self.current_pos - endpoint;
        match self.stroke.end_cap {
            Cap::Butt => self.output.line_to(endpoint),
            Cap::Round => round_cap(&mut self.output, self.current_pos, diff),
            Cap::Square => square_cap(&mut self.output, false, self.current_pos, diff)
        }
        extend_reversed(&mut self.output, &self.backward, IncompleteConstructor::LineTo);
        match self.stroke.start_cap {
            Cap::Butt => self.output.close(),
            Cap::Round => round_cap(&mut self.output, self.start_pos, self.start_tangent.turn90() * self.stroke.width * 0.5),
            Cap::Square => square_cap(&mut self.output, true, self.start_pos, self.start_tangent.turn90() * self.stroke.width * 0.5)
        }

        self.forward.clear();
        self.backward.clear();
    }

    fn finish_closed(&mut self) {
        if self.forward.is_empty() || self.backward.is_empty() {
            return;
        }

        self.do_join(self.start_tangent);

        self.forward.close();

        self.output.extend(self.forward.elements().copied());
        extend_reversed(&mut self.output, &self.backward, IncompleteConstructor::MoveTo);
        self.output.close();

        self.forward.clear();
        self.backward.clear();
    }

    fn do_join(&mut self, mut next_tan: Vec2) {
        if next_tan.length_squared() <= 1e-6 {
            return;
        }
        next_tan = next_tan.norm();

        let curr_tan = self.current_tangent;
        if curr_tan.is_nan() {
            eprintln!("current tangent is nan");
            return;
        }

        let curr_pos = self.current_pos;

        let offset_vec = next_tan.turn90() * self.stroke.width * 0.5;
        let next_fw = curr_pos - offset_vec;
        let next_bw = curr_pos + offset_vec;

        let (Some(curr_fw), Some(curr_bw)) = (self.forward.endpoint(), self.backward.endpoint()) else {
            self.forward.move_to(next_fw);
            self.backward.move_to(next_bw);
            self.start_tangent = next_tan;
            return;
        };

        let cross = curr_tan.cross(next_tan);
        let dot = curr_tan.dot(next_tan);
        let hypot = cross.hypot(dot);

        let join_threshold = 0.5 / (self.resulting_scale * self.stroke.width);
        if dot > 0.0 && cross.abs() < hypot * join_threshold {
            return;
        }

        match self.stroke.join {
            Join::Bevel => {
                self.forward.line_to(next_fw);
                self.backward.line_to(next_bw);
            }
            Join::Miter { miter_limit } => {
                if dot.abs() <= 1.0 - 2. / (miter_limit * miter_limit) {
                    if cross > 0.0 {
                        let lambda = (next_fw - curr_fw).cross(next_tan)/cross;
                        let join = curr_fw + curr_tan * lambda;
                        self.forward.line_to(join);
                        self.backward.line_to(self.current_pos);
                    } else if cross < 0.0 {
                        let lambda = (next_bw - curr_bw).cross(next_tan)/cross;
                        let join = curr_bw + curr_tan * lambda;
                        self.backward.line_to(join);
                        self.forward.line_to(self.current_pos);
                    }
                }

                self.forward.line_to(next_fw);
                self.backward.line_to(next_bw);
            }
            Join::Round => {
                let angle = cross.atan2(dot);
                if angle > 0.0 {
                    self.backward.line_to(next_bw);
                    round_join(&mut self.forward, curr_pos, offset_vec, angle);
                } else {
                    self.forward.line_to(next_fw);
                    round_join_rev(&mut self.backward, curr_pos, -offset_vec, -angle);
                }
            }
        }
    }

    fn do_line(&mut self, line: Line) {
        const EPSILON: f32 = 1e-3;
        if (line.p1 - line.p0).length() <= EPSILON {
            return;
        }

        let tangent = line.tangent().norm();
        let offset_vec = tangent.turn90() * self.stroke.width * 0.5;
        let p1_fw = line.p1 - offset_vec;
        let p1_bw = line.p1 + offset_vec;

        self.forward.line_to(p1_fw);
        self.backward.line_to(p1_bw);
        self.current_pos = line.p1;
        self.current_tangent = tangent;
    }

    fn do_cubic(&mut self, cubic: Cubic) {
        let chord = cubic.p3 - cubic.p0;

        const EPSILON: f32 = 1e-6;
        if chord.cross(cubic.p1 - cubic.p0).abs() < EPSILON && chord.cross(cubic.p2 - cubic.p0).abs() < EPSILON {
            self.do_line(Line::new(cubic.p0, cubic.p1));
            return;
        }

        {
            self.working.clear();
            offset::compute_offset_curve(&mut self.working, cubic, -self.stroke.width * 0.5, self.resulting_scale).unwrap();
            let elements = self.working.elements();
            if self.forward.is_empty() {
                self.forward.extend(elements.copied());
            } else {
                self.forward.extend(elements.skip(1).copied());
            }
        }
        {
            self.working.clear();
            offset::compute_offset_curve(&mut self.working, cubic, self.stroke.width * 0.5, self.resulting_scale).unwrap();
            let elements = self.working.elements();
            if self.backward.is_empty() {
                self.backward.extend(elements.copied());
            } else {
                self.backward.extend(elements.skip(1).copied());
            }
        }

    }
}

fn extend_reversed(dest: &mut Path, src: &Path, mut incomplete_constructor: IncompleteConstructor) {
    for element in src.elements().rev() {
        match element {
            &PathElement::LineTo(endpoint) => {
                let prev = std::mem::replace(&mut incomplete_constructor, IncompleteConstructor::LineTo);
                prev.complete_with_endpoint(dest, endpoint);
            }
            &PathElement::QuadTo(control, endpoint) => {
                let prev = std::mem::replace(&mut incomplete_constructor, IncompleteConstructor::QuadTo(control));
                prev.complete_with_endpoint(dest, endpoint);
            }
            &PathElement::CurveTo(control1, control2, endpoint) => {
                let prev = std::mem::replace(&mut incomplete_constructor, IncompleteConstructor::CurveTo(control2, control1));
                prev.complete_with_endpoint(dest, endpoint);
            },
            &PathElement::MoveTo(endpoint) => {
                incomplete_constructor.complete_with_endpoint(dest, endpoint);
                break;
            },
            PathElement::Close => unreachable!()
        }
    }
}

