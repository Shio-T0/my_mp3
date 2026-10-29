// Glue between Slint and the board.
//
// The firmware keeps the SPI bus, the panel and the clock. This module only asks it for
// "the time since boot" and "put these pixels on this row". Rendering goes line by line
// through one 240-pixel buffer (480 bytes), so there is no framebuffer in RAM.

use alloc::boxed::Box;
use alloc::rc::Rc;
use core::ops::Range;
use core::time::Duration;

use slint::platform::software_renderer::{
    LineBufferProvider, MinimalSoftwareWindow, RepaintBufferType, Rgb565BigEndianPixel,
};
use slint::platform::{Key, Platform, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, PhysicalSize, PlatformError};

use crate::AppWindow;

/// Panel width in pixels. Must match `AppWindow`'s `width` in app-window.slint.
pub const WIDTH: usize = 240;
/// Panel height in pixels. Must match `AppWindow`'s `height` in app-window.slint.
pub const HEIGHT: usize = 280;

/// One RGB565 pixel, high byte first: the byte order the ST7789 reads on SPI, so a rendered
/// line can be handed to SPI/DMA as bytes with no swapping.
pub type Pixel = Rgb565BigEndianPixel;

// Upper bound on the redraw rate while something animates (page slide, eq bars, record mark).
// Without it an `animation-tick()` binding redraws as fast as the CPU allows, which would take
// time away from MP3 decoding. ~30 fps is plenty for this UI.
const FRAME: Duration = Duration::from_millis(33);

/// What the firmware implements to get pixels onto the panel.
pub trait LineSink {
    /// Write `pixels` (one per column in `columns`, end exclusive) to panel row `row`.
    ///
    /// Only the parts of the screen that changed are sent, top to bottom; the panel's own
    /// GRAM keeps the rest. Typical ST7789 sequence: CASET `columns`, RASET `row`, RAMWR,
    /// then the pixels as bytes. On 240x280 ST7789V2 modules the controller RAM is 240x320
    /// and the visible area usually starts at row 20, so add that offset in RASET.
    fn write_line(&mut self, row: usize, columns: Range<usize>, pixels: &[Pixel]);
}

/// The hardware buttons, mapped to the keys the .slint screens react to
/// (see `handle-key` in home.slint, now-playing.slint and lists.slint).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    Ok,
    Back,
}

impl Button {
    fn key(self) -> Key {
        match self {
            Button::Up => Key::UpArrow,
            Button::Down => Key::DownArrow,
            Button::Left => Key::LeftArrow,
            Button::Right => Key::RightArrow,
            Button::Ok => Key::Return,
            Button::Back => Key::Escape,
        }
    }
}

// Slint's view of the board: one window, and a clock.
struct Board {
    window: Rc<MinimalSoftwareWindow>,
    clock: fn() -> Duration,
}

impl Platform for Board {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }

    fn duration_since_start(&self) -> Duration {
        (self.clock)()
    }
}

/// The running UI. Create it once, in the task that will keep driving it: Slint is
/// single-threaded, so every call below must come from that same task.
pub struct Ui {
    window: Rc<MinimalSoftwareWindow>,
    app: AppWindow,
    line: [Pixel; WIDTH],
}

impl Ui {
    /// Installs the board as Slint's platform and shows the UI.
    ///
    /// `clock` returns the time since boot, e.g.
    /// `|| Duration::from_micros(embassy_time::Instant::now().as_micros())`.
    pub fn new(clock: fn() -> Duration) -> Result<Self, PlatformError> {
        // ReusedBuffer: the panel keeps the last frame, so Slint only re-renders what changed.
        let window = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
        window.set_size(PhysicalSize::new(WIDTH as u32, HEIGHT as u32));

        slint::platform::set_platform(Box::new(Board { window: window.clone(), clock }))
            .map_err(PlatformError::SetPlatformError)?;

        let app = AppWindow::new()?;
        app.show()?;

        Ok(Self { window, app, line: [Pixel::default(); WIDTH] })
    }

    /// The generated component. The backend wires itself in through its globals, e.g.
    /// `ui.app().global::<Player>().on_next(...)` or `.set_progress(...)`.
    pub fn app(&self) -> &AppWindow {
        &self.app
    }

    pub fn press(&self, button: Button) {
        self.window.dispatch_event(WindowEvent::KeyPressed { text: button.key().into() });
    }

    pub fn release(&self, button: Button) {
        self.window.dispatch_event(WindowEvent::KeyReleased { text: button.key().into() });
    }

    /// Runs Slint's timers and animations, then sends whatever changed to `sink`.
    ///
    /// Returns how long the caller can wait before calling again. `None` means nothing is
    /// scheduled: wait for the next button press or backend update (call `update` after
    /// changing any property from the firmware side).
    pub fn update(&mut self, sink: &mut impl LineSink) -> Option<Duration> {
        slint::platform::update_timers_and_animations();

        let line = &mut self.line;
        self.window.draw_if_needed(|renderer| {
            renderer.render_by_line(Lines { line, sink });
        });

        if self.window.has_active_animations() {
            return Some(FRAME);
        }
        slint::platform::duration_until_next_timer_update()
    }
}

// Hands Slint the line buffer for each dirty row, then passes the result to the firmware.
struct Lines<'a, S> {
    line: &'a mut [Pixel; WIDTH],
    sink: &'a mut S,
}

impl<S: LineSink> LineBufferProvider for Lines<'_, S> {
    type TargetPixel = Pixel;

    fn process_line(
        &mut self,
        line: usize,
        range: Range<usize>,
        render_fn: impl FnOnce(&mut [Pixel]),
    ) {
        let pixels = &mut self.line[range.clone()];
        render_fn(pixels);
        self.sink.write_line(line, range, pixels);
    }
}
