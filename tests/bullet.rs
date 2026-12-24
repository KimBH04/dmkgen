use dmkgen::dmk::bullet::{Bullet, BulletShape};
use std::f32::consts::FRAC_PI_2;

#[test]
fn position() {
    let b = Bullet::new(BulletShape::Circle { radius: 1.0 }, 3.0, -4.0, 0.0);
    assert_eq!(b.get_position(), [3.0, -4.0]);
}

#[test]
fn circle_hit() {
    let b = Bullet::new(BulletShape::Circle { radius: 1.0 }, 0.0, 0.0, 0.0);
    assert!(b.collision(0.0, 0.0, 0.5));
    assert!(b.collision(1.4, 0.0, 0.5));
}

#[test]
fn circle_miss() {
    let b = Bullet::new(BulletShape::Circle { radius: 1.0 }, 0.0, 0.0, 0.0);
    assert!(!b.collision(1.5, 0.0, 0.5)); // 경계에 정확히 닿으면 충돌 아님
    assert!(!b.collision(2.0, 2.0, 0.5));
}

#[test]
fn rect_axis_aligned() {
    let b = Bullet::new(BulletShape::Rect { width: 4.0, height: 2.0 }, 0.0, 0.0, 0.0);
    assert!(b.collision(0.0, 0.0, 0.1));
    assert!(b.collision(2.3, 0.0, 0.5));
    assert!(!b.collision(2.6, 0.0, 0.5));
    assert!(!b.collision(0.0, 1.6, 0.5));
}

#[test]
fn rect_rotated() {
    // 90도 회전하면 가로/세로가 뒤바뀜
    let b = Bullet::new(BulletShape::Rect { width: 4.0, height: 2.0 }, 0.0, 0.0, FRAC_PI_2);
    assert!(b.collision(0.0, 2.3, 0.5));
    assert!(!b.collision(2.3, 0.0, 0.5));
}

#[test]
fn rect_corner() {
    let b = Bullet::new(BulletShape::Rect { width: 2.0, height: 2.0 }, 0.0, 0.0, 0.0);
    // 모서리 (1,1)에서 대각선으로 0.5 떨어진 점
    let d = 0.5 / 2f32.sqrt();
    assert!(b.collision(1.0 + d * 0.9, 1.0 + d * 0.9, 0.5));
    assert!(!b.collision(1.0 + d * 1.1, 1.0 + d * 1.1, 0.5));
}

#[test]
fn rect_negative_size_is_abs() {
    let b = Bullet::new(BulletShape::Rect { width: -4.0, height: -2.0 }, 0.0, 0.0, 0.0);
    assert!(b.collision(1.9, 0.0, 0.05));
}
