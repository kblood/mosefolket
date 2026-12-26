//! Reglerne fra `../../rules`, set fra C-programmet. Der er netop én verden.
#![no_std]

use mose_rules::{solutions, World, LEVELS, SKILLS, SLOTS};

static mut WORLD: World = World::EMPTY;
/// Hvor mange gange hvert træk i løsningen er brugt: til den selvkørende udgave.
static mut USED: [u8; solutions::MOVES] = [0; solutions::MOVES];
static mut LEVEL: u8 = 0;

#[inline(always)]
fn world() -> &'static mut World {
    // Sikkert: der er én tråd, og ingen beholder henvisningen efter kaldet.
    unsafe { &mut *core::ptr::addr_of_mut!(WORLD) }
}

/// Alt, C-programmet viser om én figur.
#[repr(C)]
pub struct Figure {
    state: u8,
    x: u8,
    y: u8,
    left: u8,
    count: u8,
    going: u8,
    leaf: u8,
}

macro_rules! export {
    ($($name:ident($($a:ident: $t:ty),*) $(-> $r:ty)? = |$w:ident| $body:expr;)*) => {
        $(#[no_mangle] pub extern "C" fn $name($($a: $t),*) $(-> $r)? { let $w = world(); $body })*
    };
}
export! {
    r_reset(level: u8) = |w| {
        w.reset(&LEVELS[level as usize]);
        unsafe {
            LEVEL = level;
            USED = [0; solutions::MOVES];
        }
    };
    r_step() = |w| w.step();
    r_give(i: u8, skill: u8) -> u8 = |w| w.give(i as usize, SKILLS[skill as usize]) as u8;
    r_autoplay() = |w| {
        unsafe { solutions::play(w, LEVEL as usize, &mut *core::ptr::addr_of_mut!(USED)) }
    };
    r_ground() -> *const u8 = |w| w.ground().as_ptr();
    r_out() -> u8 = |w| w.out();
    r_saved() -> u8 = |w| w.saved();
    r_total() -> u8 = |w| w.level().total;
    r_need() -> u8 = |w| w.level().need;
    r_secs() -> u16 = |w| w.secs();
    r_over() -> u8 = |w| w.over() as u8;
    r_won() -> u8 = |w| w.won() as u8;
    r_happened() -> u8 = |w| w.take_happened();
    r_entrance_x() -> u8 = |w| w.level().ex;
    r_entrance_y() -> u8 = |w| w.level().ey;
    r_goal_x() -> u8 = |w| w.level().gx;
    r_goal_y() -> u8 = |w| w.level().gy;
    r_slot_skill(k: u8) -> u8 = |w| w.level().slots[k as usize % SLOTS].0 as u8;
    r_slot_given(k: u8) -> u8 = |w| w.level().slots[k as usize % SLOTS].1;
    r_have(skill: u8) -> u8 = |w| w.have(SKILLS[skill as usize]);
}

#[no_mangle]
pub extern "C" fn r_figure(i: u8, out: &mut Figure) {
    let f = world().figure(i as usize);
    *out = Figure {
        state: f.state as u8,
        x: f.x,
        y: f.y,
        left: f.left as u8,
        count: f.count,
        going: f.going,
        leaf: f.leaf as u8,
    };
}

#[no_mangle]
pub extern "C" fn r_levels() -> u8 {
    LEVELS.len() as u8
}

/// Tegn `k` i banens navn; 0 efter det sidste.
#[no_mangle]
pub extern "C" fn r_name(level: u8, k: u8) -> u8 {
    LEVELS[level as usize].name.as_bytes().get(k as usize).copied().unwrap_or(0)
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
