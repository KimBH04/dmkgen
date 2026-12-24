#[derive(Clone, Copy)]
pub enum BulletShape {
    Circle { radius: f32 },
    Rect { width: f32, height: f32 },
}

#[derive(Copy, Clone)]
pub struct Bullet {
    shape: BulletShape,
    x: f32,
    y: f32,
    radian: f32,
    alive: bool,
}

impl Bullet {
    pub fn new(shape: BulletShape, x: f32,  y: f32, radian: f32) -> Self {
        Self {
            shape: match shape {
                BulletShape::Circle { radius } => BulletShape::Circle {
                    radius: radius.abs(),
                },
                BulletShape::Rect { width, height } => BulletShape::Rect {
                    width: width.abs(),
                    height: height.abs(),
                },
            },
            x,
            y,
            radian: radian.rem_euclid(std::f32::consts::TAU),
            alive: true,
        }
    }

    pub fn get_position(&self) -> [f32; 2] {
        [self.x, self.y]
    }

    pub fn collision(&self, x: f32, y: f32, radius: f32) -> bool {
        match self.shape {
            BulletShape::Circle { radius: r } => {
                return (self.x - x).powi(2) + (self.y - y).powi(2) < (r + radius).powi(2)
            },
            BulletShape::Rect { width, height } => {
                let (s, c) = self.radian.sin_cos();
                let dx = x - self.x;
                let dy = y - self.y;
                let rx = dx * c + dy * s;
                let ry = dy * c - dx * s;
                let px = rx.clamp(-width * 0.5, width * 0.5);
                let py = ry.clamp(-height * 0.5, height * 0.5);
                return (rx - px).powi(2) + (ry - py).powi(2) < radius * radius;
            }
        }
    }

    pub fn is_alive(&self) -> bool {
        self.alive
    }
}