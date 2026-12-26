//! Opens one calculator, follows a key script and prints how many instructions each part took.
//!
//! QEMU runs with `-icount shift=0`, so the cycle counter counts instructions exactly. The
//! processor has the instruction set of the ESP32-P4: 32-bit floats in hardware, 64-bit in software.

#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec;
use calc_core::{Calculator, Picture};
use core::{
    alloc::{GlobalAlloc, Layout as Block},
    arch::{asm, global_asm},
    cell::UnsafeCell,
    fmt::Write,
};
use linked_list_allocator::Heap;
use ui::{Canvas, Layout, HEIGHT, WIDTH};

const SCRIPT: usize = 0x8100_0000;
const GUEST: usize = 0x8110_0000;
const HEAP: usize = 0x8200_0000;
/// Far more than the device has. The peak is what counts.
const HEAP_SIZE: usize = 64 << 20;
const TICK: u32 = 16_000;

global_asm!(
    ".section .init, \"ax\"",
    ".globl _start",
    "_start:",
    "li sp, 0x81000000",
    // Floating point on.
    "li t0, 0x6000",
    "csrs mstatus, t0",
    "la t0, fault",
    "csrw mtvec, t0",
    "call rust_main",
    ".align 4",
    "fault:",
    "csrr a0, mcause",
    "csrr a1, mepc",
    "call rust_fault",
);

struct Uart;
impl Write for Uart {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            // SAFETY: the serial port of QEMU's virt machine.
            unsafe { (0x1000_0000 as *mut u8).write_volatile(b) };
        }
        Ok(())
    }
}
macro_rules! say {
    ($($t:tt)*) => { let _ = writeln!(Uart, $($t)*); };
}

fn exit(code: u32) -> ! {
    // SAFETY: the test device of QEMU's virt machine, which ends the emulation.
    unsafe {
        (0x10_0000 as *mut u32).write_volatile(if code == 0 {
            0x5555
        } else {
            code << 16 | 0x3333
        })
    };
    loop {}
}

#[no_mangle]
extern "C" fn rust_fault(cause: usize, pc: usize) -> ! {
    say!("fault {cause} at {pc:x}");
    exit(2)
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    say!("{info}");
    exit(1)
}

struct Counted(UnsafeCell<(Heap, usize)>);
// SAFETY: one processor and no interrupts.
unsafe impl Sync for Counted {}
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, block: Block) -> *mut u8 {
        let (heap, peak) = &mut *self.0.get();
        let at = heap
            .allocate_first_fit(block)
            .map_or(core::ptr::null_mut(), |p| p.as_ptr());
        *peak = (*peak).max(heap.used());
        at
    }
    unsafe fn dealloc(&self, at: *mut u8, block: Block) {
        (*self.0.get())
            .0
            .deallocate(core::ptr::NonNull::new_unchecked(at), block);
    }
}
#[global_allocator]
static ALLOCATOR: Counted = Counted(UnsafeCell::new((Heap::empty(), 0)));

fn heap() -> (usize, usize) {
    // SAFETY: see above; the reference ends here.
    let (heap, peak) = unsafe { &*ALLOCATOR.0.get() };
    (heap.used(), *peak)
}

fn now() -> u64 {
    loop {
        let (high, low, again): (u32, u32, u32);
        // SAFETY: reads counters.
        unsafe {
            asm!("csrr {0}, mcycleh", "csrr {1}, mcycle", "csrr {2}, mcycleh", out(reg) high, out(reg) low, out(reg) again)
        };
        if high == again {
            return u64::from(high) << 32 | u64::from(low);
        }
    }
}

/// Tells the plugin `memory.c` that a measured part begins (0) or ends (1), or that the results of
/// a section are due (2). Without the plugin it only writes to unused memory.
fn mark(what: usize) {
    // SAFETY: nothing else is there.
    unsafe { (0x81ff_0000 as *mut u32).add(what).write_volatile(0) };
}

/// Instructions of the last 0.1 and 1 seconds of calculator time.
struct Meter {
    recent: [u64; 63],
    at: usize,
    ticks: usize,
    tenth: u64,
    second: u64,
    draws: u32,
    draw: u64,
}

impl Meter {
    const fn new() -> Self {
        Self {
            recent: [0; 63],
            at: 0,
            ticks: 0,
            tenth: 0,
            second: 0,
            draws: 0,
            draw: 0,
        }
    }

    fn add(&mut self, cost: u64) {
        mark(1);
        self.recent[self.at] = cost;
        self.at = (self.at + 1) % 63;
        self.ticks += 1;
        let last = |n: usize| {
            (1..=n)
                .map(|i| self.recent[(self.at + 63 - i) % 63])
                .sum::<u64>()
        };
        let (tenth, second) = (last(6), last(63));
        self.tenth = self.tenth.max(tenth);
        self.second = self.second.max(second);
    }
}

fn words(at: usize) -> &'static [u8] {
    // SAFETY: QEMU put a length and that many bytes there before the start.
    unsafe {
        let length = (at as *const u32).read() as usize;
        core::slice::from_raw_parts((at + 4) as *const u8, length)
    }
}

#[no_mangle]
extern "C" fn rust_main() -> ! {
    // SAFETY: this memory is unused and nothing was allocated before.
    unsafe { (*ALLOCATOR.0.get()).0.init(HEAP as *mut u8, HEAP_SIZE) };
    let script = core::str::from_utf8(words(SCRIPT)).unwrap();
    let mut lines = script.lines();
    let id = lines.next().unwrap();
    let start = now();
    let mut c = Calculator::open(id, words(GUEST)).unwrap();
    say!("open {} {} {}", now() - start, heap().0, heap().1);
    let layout = Layout::new(c.model);
    let mut screen = vec![0u16; WIDTH * HEIGHT];
    let mut shown = Picture::default();
    let mut stamp = None;
    // Drawing happens in every second tick at most.
    let mut odd = false;
    let mut meter = Meter::new();
    let mut run = |c: &mut Calculator, meter: &mut Meter, millis: u32| {
        for _ in 0..(millis * 1000).div_ceil(TICK) {
            mark(0);
            let start = now();
            c.run(TICK).unwrap();
            let ran = now();
            // As in the shell of the device.
            odd = !odd;
            let new = if odd { Some(c.stamp()) } else { stamp };
            if new != stamp {
                let picture = c.picture();
                Canvas { px: &mut screen }.picture(&layout, &picture, &shown);
                stamp = new;
                shown = picture;
                meter.draws += 1;
                meter.draw = meter.draw.max(now() - ran);
            }
            meter.add(now() - start);
        }
    };
    for line in lines {
        let mut f = line.split(' ');
        match f.next().unwrap() {
            "run" => run(&mut c, &mut meter, f.next().unwrap().parse().unwrap()),
            "key" => {
                let mut number = || f.next().unwrap().parse::<u32>().unwrap();
                let (code, hold, after) = (number() as u16, number(), number());
                mark(0);
                let start = now();
                c.key(code, true).unwrap();
                // The ES PLUS models calculate inside the key press.
                meter.add(now() - start);
                run(&mut c, &mut meter, hold);
                c.key(code, false).unwrap();
                run(&mut c, &mut meter, after);
            }
            _ => {
                mark(2);
                say!(
                    "part {} {} {} {} {} {}",
                    f.next().unwrap(),
                    meter.ticks,
                    meter.tenth,
                    meter.second,
                    meter.draw,
                    meter.draws
                );
                meter = Meter::new();
            }
        }
    }
    let hash = c
        .picture()
        .px
        .iter()
        .fold(0u32, |h, &p| (h ^ u32::from(p)).wrapping_mul(16_777_619));
    let screen_bytes = WIDTH * HEIGHT * 2;
    say!("end {} {hash:08x}", heap().1 - screen_bytes);
    exit(0)
}
