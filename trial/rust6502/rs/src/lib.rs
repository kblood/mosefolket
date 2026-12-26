//! Reglerne fra `../../../rules` bag den samme grænseflade som C-udgaven (`rules.h`). Samme kilde bygger til PC og 6502.
// På PC bruges std kun, fordi prøveprogrammet skal have et færdigt bibliotek at samle med.
#![cfg_attr(target_arch = "mos", no_std)]

use mose_rules::{World, LEVELS, SKILLS};

static mut WORLD: World = World::EMPTY;

#[inline(always)]
fn world() -> &'static mut World {
    // Sikkert: der er én tråd, og ingen beholder henvisningen efter kaldet.
    unsafe { &mut *core::ptr::addr_of_mut!(WORLD) }
}

macro_rules! export {
    ($($name:ident($($a:ident: $t:ty),*) $(-> $r:ty)? = |$w:ident| $body:expr;)*) => {
        $(#[no_mangle] pub extern "C" fn $name($($a: $t),*) $(-> $r)? { let $w = world(); $body })*
    };
}
export! {
    r_reset(level: u8) = |w| w.reset(&LEVELS[level as usize]);
    r_bench(kind: u8) = |w| w.bench(kind);
    r_refill() = |w| w.refill();
    r_give(i: u8, sk: u8) -> u8 = |w| w.give(i as usize, SKILLS[sk as usize]) as u8;
    r_step() = |w| w.step();
    r_hash() -> u32 = |w| w.hash();
    r_hash_ground() -> u32 = |w| w.hash_ground();
    r_st(i: u8) -> u8 = |w| w.figure(i as usize).state as u8;
    r_x(i: u8) -> u8 = |w| w.figure(i as usize).x;
    r_y(i: u8) -> u8 = |w| w.figure(i as usize).y;
    r_left(i: u8) -> u8 = |w| w.figure(i as usize).left as u8;
    r_out() -> u8 = |w| w.out();
    r_saved() -> u8 = |w| w.saved();
    r_need() -> u8 = |w| w.level().need;
    r_over() -> u8 = |w| w.over() as u8;
}

#[cfg(target_arch = "mos")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
