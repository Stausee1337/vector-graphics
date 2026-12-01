use crate::vec::Vec2;


#[derive(Clone, Copy)]
pub struct Rect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Rect {
    pub fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect { x0, y0, x1, y1 }
    }

    pub fn from_points(p0: Vec2, p1: Vec2) -> Rect {
        Rect { x0: p0.x, y0: p0.y, x1: p1.x, y1: p1.y }
    }

    pub fn width(self) -> f32 {
        self.x1 - self.x0
    }

    pub fn height(self) -> f32 {
        self.y1 - self.y0
    }

    pub fn inflate(self, dx: f32, dy: f32) -> Rect {
        let dx2 = dx * 0.5;
        let dy2 = dy * 0.5;

        Rect {
            x0: self.x0 - dx2,
            y0: self.y0 - dy2,
            x1: self.x1 + dx2,
            y1: self.y1 + dy2
        }
    }

    pub fn union_pt(self, p: Vec2) -> Rect {
        Rect::new(
            self.x0.min(p.x),
            self.y0.min(p.y),
            self.x1.max(p.x),
            self.y1.max(p.y),
        )
    }


   pub fn union(self, other: Rect) -> Rect {
        Rect::new(
            self.x0.min(other.x0),
            self.y0.min(other.y0),
            self.x1.max(other.x1),
            self.y1.max(other.y1),
        )
    }
}

