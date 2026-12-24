use crate::dmk::{viewer::BulletViewer, world::World};

#[unsafe(no_mangle)]
pub extern "C" fn new_world() -> Option<Box<World>> {
    Some(Box::new(World::new()))
}

#[unsafe(no_mangle)]
pub extern "C" fn delete_world(_: Option<Box<World>>) {
    // auto drop
}

#[unsafe(no_mangle)]
pub extern "C" fn update_world(w: Option<&mut World>) {
    if let Some(w) = w {
        w.update();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn get_bullet_viewers(w: Option<&mut World>, viewers: *mut BulletViewer, len: i32) -> i32 {
    let Some(w) = w else { return -1 };
    if viewers.is_null() { return -1 };
    let (arr, l) = w.get_viewers();
    let len = l.min(len) as usize;
    for i in 0..len {
        unsafe {
            viewers.add(i).write(arr[i]);
        }
    }
    len as i32
}