//! Super Calculator on the Waveshare ESP32-P4-WIFI6-Touch-LCD-7.
//!
//! It runs in Espressif's emulator (docs/simulation.md), but never ran on a real board. The menu,
//! the calculators and all drawing are the code that the PC tests run; only this crate is specific
//! to the board.

#![no_std]
#![no_main]

extern crate alloc;

mod card;
mod panel;
mod touch;

use alloc::{boxed::Box, format, string::String, vec::Vec};
use card::{Card, NoCard};
use core::alloc::Layout;
use embassy_executor::Spawner;
use embassy_time::Delay as CardDelay;
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{
    clock::{
        ll::{MipiDsiPhyPllRefclkConfig, MipiDsiPhyPllRefclkSclk},
        CpuClock,
    },
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    i2c::master::{Config as I2cConfig, I2c},
    mipi_dsi::{
        dpi::{ColorFormat, DpiClockSource, DpiConfig, FrameTiming},
        Config as DsiConfig, DataLanes, MipiDsi,
    },
    psram,
    sdmmc::{Config as SdConfig, SdHostController, SlotConfig},
    time::{Instant, Rate},
    timer::timg::TimerGroup,
    Blocking,
};
use sdio::{sd::Card as SdCard, BlockDevice};
use touch::Touch;
use ui::{Canvas, Shell, Skin, Storage, HEIGHT, WIDTH};

esp_bootloader_esp_idf::esp_app_desc!();

const PIXELS: usize = WIDTH * HEIGHT;
const CARD_HZ: u32 = 40_000_000;
/// Address of the chip that powers the panel.
const PANEL_POWER: u8 = 0x45;

type AnyStorage = Box<dyn Storage>;

/// Lets the shell use whichever storage the start found.
struct Files(AnyStorage);
impl Storage for Files {
    fn guest(&mut self, id: &str) -> Result<Vec<u8>, String> {
        self.0.guest(id)
    }
    fn skin(&mut self, id: &str) -> Result<Skin, String> {
        self.0.skin(id)
    }
    fn load(&mut self, id: &str) -> Option<Vec<u8>> {
        self.0.load(id)
    }
    fn save(&mut self, id: &str, data: &[u8]) -> Result<(), String> {
        self.0.save(id, data)
    }
}

fn power_panel(bus: &mut I2c<Blocking>, delay: &Delay) {
    let mut send = |bytes: [u8; 2]| {
        if let Err(e) = bus.write(PANEL_POWER, &bytes) {
            log::error!("panel power {bytes:x?}: {e:?}");
        }
    };
    send([0x95, 0x11]);
    send([0x95, 0x17]);
    send([0x96, 0x00]);
    delay.delay_millis(100);
    send([0x96, 0xff]);
    delay.delay_millis(1000);
}

#[esp_hal::main]
async fn main(_spawner: Spawner) {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    esp_log::init_uart!(p);
    // Small blocks go to the fast internal memory while it lasts.
    esp_alloc::heap_allocator!(size: 128 * 1024);
    esp_alloc::psram_allocator!(p.PSRAM, esp_hal::psram, psram::PsramConfig::default());
    let timers = TimerGroup::new(p.TIMG0);
    esp_rtos::start(timers.timer0);
    let delay = Delay::new();

    let config = I2cConfig::default().with_frequency(Rate::from_khz(100));
    let mut i2c = I2c::new(p.I2C0, config)
        .expect("I2C")
        .with_sda(p.GPIO7)
        .with_scl(p.GPIO8);
    power_panel(&mut i2c, &delay);

    let mut reset = Output::new(p.GPIO27, Level::High, OutputConfig::default());
    delay.delay_millis(10);
    reset.set_low();
    delay.delay_millis(10);
    reset.set_high();
    delay.delay_millis(120);

    let crystal = MipiDsiPhyPllRefclkConfig::new(MipiDsiPhyPllRefclkSclk::Xtal, 0);
    let config = DsiConfig::default()
        .with_num_data_lanes(DataLanes::_2)
        .with_lane_bit_rate_mbps(1000.0)
        .with_phy_pll_refclk(crystal);
    let mut bus = MipiDsi::new(p.MIPI_DSI, p.VDMA_CH0, config).expect("display bus");
    {
        let mut commands = bus.dbi(0);
        for &(command, parameters, pause) in panel::SETUP {
            if let Err(e) = commands.write_cmd(command, parameters) {
                log::error!("panel command {command:#x}: {e:?}");
            }
            delay.delay_millis(pause);
        }
    }

    // The display reads this memory all the time, so it is never given back.
    let block = Layout::from_size_align(PIXELS * 2, 64).unwrap();
    // SAFETY: the block is new, zeroed, aligned and large enough, and nothing else uses it.
    let frame = unsafe {
        let at = alloc::alloc::alloc_zeroed(block);
        assert!(!at.is_null(), "no memory for the screen");
        core::slice::from_raw_parts_mut(at, PIXELS * 2)
    };
    let config = DpiConfig {
        virtual_channel: 0,
        pixel_clock_mhz: 80.0,
        dpi_clk_src: DpiClockSource::PllF240m,
        in_color_format: ColorFormat::Rgb565,
        out_color_format: ColorFormat::Rgb565,
        timing: FrameTiming {
            h_active: WIDTH as u32,
            hsw: 50,
            hbp: 239,
            hfp: 33,
            v_active: HEIGHT as u32,
            vsw: 30,
            vbp: 20,
            vfp: 2,
        },
    };
    // SAFETY: sets one bit while only this core runs. ESP-IDF switches on both clocks of the DMA
    // controller that feeds the display; esp-hal 1.3.0 leaves out the one for the processor side.
    unsafe {
        const SOC_CLK_CTRL0: *mut u32 = 0x500e_6014 as *mut u32;
        const GDMA_CPU_CLK_EN: u32 = 1 << 13;
        SOC_CLK_CTRL0.write_volatile(SOC_CLK_CTRL0.read_volatile() | GDMA_CPU_CLK_EN);
    }
    let mut display = bus.dpi(config, &[frame]).expect("display");
    let _light = Output::new(p.GPIO26, Level::High, OutputConfig::default());

    // The slot borrows its host for as long as the device runs.
    let host = SdHostController::new(p.SDHOST, SdConfig::default()).expect("card host");
    let host: &'static SdHostController = Box::leak(Box::new(host));
    let slot = host
        .slot::<0>(SlotConfig::default())
        .expect("card slot")
        .with_clk(p.GPIO43)
        .with_cmd(p.GPIO44)
        .with_data0(p.GPIO39)
        .with_data1(p.GPIO40)
        .with_data2(p.GPIO41)
        .with_data3(p.GPIO42)
        .into_async();
    let card: Result<BlockDevice<SdCard, _, _, 512>, _> =
        BlockDevice::new_sd_card(slot, CARD_HZ, CardDelay).await;
    let files: AnyStorage = match card {
        Ok(card) => Box::new(Card(card)),
        Err(e) => {
            log::error!("card: {e:?}");
            Box::new(NoCard(format!("No memory card: {e:?}")))
        }
    };

    let mut touch = Touch::find(&mut i2c);
    if touch.is_none() {
        log::error!("no touch controller");
    }
    let mut shell = Shell::new(Files(files));
    let mut last = Instant::now();
    loop {
        // shortcut: one core does everything; move the calculator to the second core if the
        // speed test shows that drawing and running together take too long.
        let finger = touch.as_mut().and_then(|t| t.read(&mut i2c));
        let now = Instant::now();
        let elapsed = (now - last).as_micros().min(100_000) as u32;
        last = now;
        let buffer = display.framebuffer_mut();
        // SAFETY: the buffer is aligned to 64 bytes and any bit pattern is a valid pixel.
        let px =
            unsafe { core::slice::from_raw_parts_mut(buffer.as_mut_ptr().cast::<u16>(), PIXELS) };
        let mut canvas = Canvas { px };
        let pressed = shell.touch(finger, &mut canvas);
        if shell.tick(elapsed, &mut canvas) | pressed {
            // Sends the drawn pixels from the cache to the memory that the display reads.
            display.commit();
        }
        let spent = last.elapsed().as_micros();
        if spent < 16_000 {
            embassy_time::Timer::after_micros(16_000 - spent).await;
        }
    }
}
