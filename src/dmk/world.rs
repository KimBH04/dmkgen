use crate::dmk::{bullet::Bullet, viewer::BulletViewer};

const MAX_BULLET_BUFFER: usize = 10000;

pub struct World {
    bullets: Vec<Bullet>,
    viewers: [BulletViewer; MAX_BULLET_BUFFER],
    viewer_length: i32,
}

impl World {
    pub fn new() -> Self {
        Self {
            bullets: vec![],
            viewers: [BulletViewer { x: 0.0, y: 0.0 }; MAX_BULLET_BUFFER],
            viewer_length: 0,
        }
    }

    pub fn update(&mut self) {
        self.bullets.retain(|b| b.is_alive());
        let len = self.bullets.len();
        for i in 0..len {
            let p = self.bullets[i].get_position();
            self.viewers[i] = BulletViewer {
                x: p[0],
                y: p[1]
            };
        }
        self.viewer_length = len as i32;
    }

    pub fn add_bullet(&mut self, b: Bullet) {
        self.bullets.push(b);
    }

    pub fn remove_all_bullets(&mut self) {
        self.bullets.clear();
    }

    pub fn get_viewers(&self) -> (&[BulletViewer; MAX_BULLET_BUFFER], i32) {
        (&self.viewers, self.viewer_length)
    }
}