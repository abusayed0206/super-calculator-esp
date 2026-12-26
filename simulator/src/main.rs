//! The handheld in a window. The menu, calculators, drawing and touch are the firmware's own code.
#![windows_subsystem = "windows"]

mod files;
mod view;

use files::Files;
use minifb::{MouseButton, MouseMode, ScaleMode, Window, WindowOptions};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    time::Instant,
};
use ui::{Canvas, Shell, HEIGHT, WIDTH};
use view::View;

#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> i32;
    fn GetAsyncKeyState(key: i32) -> i16;
}

/// Whether the left button is down or was pressed since the last call. The window library misses
/// a tap that begins and ends between two frames.
fn clicked() -> bool {
    const LEFT_BUTTON: i32 = 1;
    // SAFETY: only reads the state of a key.
    unsafe { GetAsyncKeyState(LEFT_BUTTON) & 1 != 0 }
}

/// `SUPERCALC_ROMS`, or the ROM folder nearest to the program.
fn find_roms(home: &Path) -> PathBuf {
    env::var_os("SUPERCALC_ROMS")
        .map(PathBuf::from)
        .or_else(|| {
            home.ancestors()
                .flat_map(|d| [d.join("roms"), d.join("super-calculator/roms")])
                .find(|d| d.is_dir())
        })
        .unwrap_or_else(|| home.join("roms"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // SAFETY: takes no arguments. Without it, Windows blurs the window.
    unsafe { SetProcessDPIAware() };
    let program = env::current_exe()?;
    let home = program.parent().ok_or("no program folder")?.to_path_buf();
    // There is no console to print to.
    let report = home.join("errors.txt");
    std::panic::set_hook(Box::new(move |info| {
        if let Ok(mut file) = fs::File::options().create(true).append(true).open(&report) {
            let _ = writeln!(file, "{info}");
        }
    }));
    env::set_var("SUPERCALC_ROMS", find_roms(&home));

    let options = WindowOptions {
        resize: true,
        scale_mode: ScaleMode::Stretch,
        ..WindowOptions::default()
    };
    // Fits a screen of 1080 lines.
    let mut window = Window::new("Super Calculator simulator", 522, 928, options)?;
    window.set_position(700, 0);
    window.set_target_fps(60);

    let mut shell = Shell::new(Files(home.join("saves")));
    let mut px = vec![0; WIDTH * HEIGHT];
    let mut view = View::default();
    let mut last = Instant::now();
    while window.is_open() {
        let tapped = clicked() && window.is_active();
        let finger = window
            .get_unscaled_mouse_pos(MouseMode::Discard)
            .filter(|_| tapped || window.get_mouse_down(MouseButton::Left))
            .and_then(|at| view.point(at));
        // As on the board, a long pause is not caught up.
        let elapsed = last.elapsed().as_micros().min(100_000) as u32;
        last = Instant::now();
        let mut canvas = Canvas { px: &mut px };
        let pressed = shell.touch(finger, &mut canvas);
        let drew = shell.tick(elapsed, &mut canvas) | pressed;
        let (w, h) = window.get_size();
        // A minimised window has no size.
        view.show(&px, (w.max(1), h.max(1)), drew);
        window.update_with_buffer(&view.out, view.size.0, view.size.1)?;
    }
    shell.close();
    match shell.message() {
        "" => Ok(()),
        lost => panic!("{lost}"),
    }
}
