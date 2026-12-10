//! supernova: stars rush past, collapse into one point, and burst. Any key
//! skips to the end, space plays it again, and q, Esc or Ctrl+C quits.

use std::f64::consts::TAU;
use std::ops::ControlFlow;
use std::io::{self, BufWriter, Stdout, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::{Color, Print, ResetColor, SetForegroundColor};
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{execute, queue};

/// Time between frames, about 30 a second.
const FRAME: Duration = Duration::from_millis(33);
const WARP_FRAMES: u32 = 150;
const COLLAPSE_FRAMES: u32 = 36;
const BURST_FRAMES: u32 = 80;
const STAR_COUNT: usize = 260;
const DEBRIS_COUNT: usize = 160;
/// Stars are born this deep and reborn once they come nearer than `NEAREST`.
const FARTHEST: f64 = 1.0;
const NEAREST: f64 = 0.04;
/// How wide the field of view is: at depth 1 a star sits within a quarter of
/// the way from the centre to the edge.
const FOCAL: f64 = 0.25;
/// A terminal cell is about twice as tall as it is wide.
const CELL_HEIGHT_IN_WIDTHS: f64 = 2.0;

type Rgb = (u8, u8, u8);

/// The colours of cooling gas, from white hot to a fading purple.
const HEAT: [Rgb; 5] = [
    (255, 255, 255),
    (255, 230, 120),
    (255, 140, 40),
    (200, 40, 40),
    (80, 20, 110),
];

fn heat(fraction: f64) -> Rgb {
    let scaled = fraction.clamp(0.0, 1.0) * (HEAT.len() - 1) as f64;
    let index = (scaled.floor() as usize).min(HEAT.len() - 2);
    let t = scaled - index as f64;
    let (from, to) = (HEAT[index], HEAT[index + 1]);
    let mix = |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * t).round() as u8;
    (mix(from.0, to.0), mix(from.1, to.1), mix(from.2, to.2))
}

fn dim((r, g, b): Rgb, factor: f64) -> Rgb {
    let scale = |c: u8| (f64::from(c) * factor).round() as u8;
    (scale(r), scale(g), scale(b))
}

/// xorshift64, seeded from the clock: enough for scattering stars.
struct Rng(u64);

impl Rng {
    fn seeded() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos() as u64);
        Rng(nanos | 1)
    }

    /// A value in [0, 1).
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }
}

struct Star {
    x: f64,
    y: f64,
    z: f64,
}

impl Star {
    fn born(rng: &mut Rng, z: f64) -> Self {
        Star { x: rng.between(-1.0, 1.0), y: rng.between(-1.0, 1.0), z }
    }

    /// Where the star appears, with -1 and 1 the edges of the screen.
    fn projected(&self, depth: f64) -> (f64, f64) {
        (self.x * FOCAL / depth, self.y * FOCAL / depth)
    }

    fn look(&self) -> (char, Rgb) {
        let near = (1.0 - self.z).clamp(0.0, 1.0);
        let glyph = match near {
            n if n < 0.35 => '.',
            n if n < 0.6 => '\u{b7}',
            n if n < 0.8 => '+',
            _ => '*',
        };
        let v = 70.0 + 185.0 * near;
        (glyph, ((v * 0.85) as u8, (v * 0.92) as u8, v as u8))
    }
}

struct Debris {
    angle: f64,
    speed: f64,
    glyph: char,
}

struct Canvas {
    width: usize,
    height: usize,
    /// Height over width of the drawing in real proportions, so that a
    /// circle given in screen units comes out round.
    aspect: f64,
    cells: Vec<Option<(char, Rgb)>>,
}

impl Canvas {
    /// A canvas one column and one row short of the terminal, so that
    /// drawing the last cell never scrolls it.
    fn fitting(columns: u16, rows: u16) -> Self {
        Canvas::new(usize::from(columns.saturating_sub(1).max(1)), usize::from(rows.saturating_sub(1).max(1)))
    }

    fn new(width: usize, height: usize) -> Self {
        Canvas {
            width,
            height,
            aspect: height as f64 * CELL_HEIGHT_IN_WIDTHS / width as f64,
            cells: vec![None; width * height],
        }
    }

    fn clear(&mut self) {
        self.cells.fill(None);
    }

    /// Puts a glyph at a point given in screen units, -1 to 1 on each axis.
    fn plot(&mut self, x: f64, y: f64, glyph: char, color: Rgb) {
        let col = ((x + 1.0) * 0.5 * self.width as f64).floor();
        let row = ((y + 1.0) * 0.5 * self.height as f64).floor();
        if (0.0..self.width as f64).contains(&col) && (0.0..self.height as f64).contains(&row) {
            self.cells[row as usize * self.width + col as usize] = Some((glyph, color));
        }
    }

    /// Calls `paint` for every cell with its distance from the centre, in
    /// units of the screen's half width, measured in real proportions.
    fn each_distance(&mut self, mut paint: impl FnMut(f64) -> Option<(char, Rgb)>) {
        for row in 0..self.height {
            for col in 0..self.width {
                let dx = (col as f64 + 0.5) / self.width as f64 * 2.0 - 1.0;
                let dy = ((row as f64 + 0.5) / self.height as f64 * 2.0 - 1.0) * self.aspect;
                if let Some(cell) = paint(dx.hypot(dy)) {
                    self.cells[row * self.width + col] = Some(cell);
                }
            }
        }
    }

    fn text(&mut self, row: usize, line: &str, color: impl Fn(usize) -> Rgb) {
        let length = line.chars().count();
        let start = self.width.saturating_sub(length) / 2;
        for (offset, glyph) in line.chars().enumerate() {
            let col = start + offset;
            if col < self.width && row < self.height && glyph != ' ' {
                self.cells[row * self.width + col] = Some((glyph, color(offset)));
            }
        }
    }

    fn render(&self, out: &mut impl Write) -> io::Result<()> {
        for (index, row) in self.cells.chunks(self.width).enumerate() {
            // The canvas is never taller than the terminal, which is u16.
            queue!(out, MoveTo(0, u16::try_from(index).unwrap_or(u16::MAX)))?;
            for cell in row {
                match cell {
                    Some((glyph, (r, g, b))) => {
                        queue!(out, SetForegroundColor(Color::Rgb { r: *r, g: *g, b: *b }), Print(glyph))?;
                    }
                    None => queue!(out, Print(' '))?,
                }
            }
        }
        queue!(out, ResetColor)?;
        out.flush()
    }
}

/// What the viewer asked for while a frame was on screen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Input {
    Nothing,
    Skip,
    Again,
    Quit,
}

fn input_of(key: KeyEvent) -> Input {
    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Input::Quit,
        KeyCode::Char('q') | KeyCode::Esc => Input::Quit,
        KeyCode::Char(' ') | KeyCode::Enter => Input::Again,
        _ => Input::Skip,
    }
}

/// Waits for a key, up to `timeout` if one is given, resizing the canvas
/// when the terminal is resized meanwhile.
fn next_input(canvas: &mut Canvas, timeout: Option<Duration>) -> io::Result<Input> {
    if let Some(timeout) = timeout
        && !event::poll(timeout)?
    {
        return Ok(Input::Nothing);
    }
    Ok(match event::read()? {
        Event::Key(key) if key.kind == KeyEventKind::Press => input_of(key),
        Event::Resize(columns, rows) => {
            *canvas = Canvas::fitting(columns, rows);
            Input::Nothing
        }
        _ => Input::Nothing,
    })
}

/// The terminal in the state the animation needs: raw input, the alternate
/// screen and a hidden cursor, each put back when this is dropped, whether
/// the program ends normally or with an error.
struct Screen {
    out: BufWriter<Stdout>,
}

impl Screen {
    fn open() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let mut out = BufWriter::new(io::stdout());
        execute!(out, EnterAlternateScreen, Hide, Clear(ClearType::All))?;
        Ok(Screen { out })
    }

    /// Shows a frame of the animation, and stops it if a key was pressed.
    fn frame(&mut self, canvas: &mut Canvas) -> io::Result<ControlFlow<Input>> {
        canvas.render(&mut self.out)?;
        Ok(match next_input(canvas, Some(FRAME))? {
            Input::Nothing => ControlFlow::Continue(()),
            pressed => ControlFlow::Break(pressed),
        })
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        // Nothing can be done about a failure to restore the terminal while
        // the program is ending, so it is not reported.
        let _ = execute!(self.out, ResetColor, Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

fn ease_out(fraction: f64) -> f64 {
    1.0 - (1.0 - fraction).powi(2)
}

fn warp(screen: &mut Screen, canvas: &mut Canvas, rng: &mut Rng) -> io::Result<ControlFlow<Input, Vec<Star>>> {
    let mut stars: Vec<Star> = (0..STAR_COUNT)
        .map(|_| {
            let depth = rng.between(NEAREST, FARTHEST);
            Star::born(rng, depth)
        })
        .collect();
    for frame in 0..WARP_FRAMES {
        let progress = f64::from(frame) / f64::from(WARP_FRAMES);
        let speed = 0.004 + 0.03 * progress * progress;
        canvas.clear();
        for star in &mut stars {
            star.z -= speed;
            let (x, y) = star.projected(star.z.max(NEAREST));
            if star.z < NEAREST || x.abs() > 1.0 || y.abs() > 1.0 {
                *star = Star::born(rng, FARTHEST);
                continue;
            }
            let (glyph, color) = star.look();
            let (tx, ty) = star.projected(star.z + speed * 3.0);
            canvas.plot(tx, ty, '.', dim(color, 0.45));
            canvas.plot(x, y, glyph, color);
        }
        if let ControlFlow::Break(pressed) = screen.frame(canvas)? {
            return Ok(ControlFlow::Break(pressed));
        }
    }
    Ok(ControlFlow::Continue(stars))
}

fn collapse(screen: &mut Screen, canvas: &mut Canvas, stars: &[Star]) -> io::Result<ControlFlow<Input>> {
    for frame in 0..COLLAPSE_FRAMES {
        let progress = f64::from(frame) / f64::from(COLLAPSE_FRAMES);
        let pull = (1.0 - progress).powi(2);
        canvas.clear();
        for star in stars {
            let (x, y) = star.projected(star.z.max(NEAREST));
            canvas.plot(x * pull, y * pull, '*', heat(0.35 * (1.0 - progress)));
        }
        let core = 0.02 + 0.07 * progress;
        canvas.each_distance(|distance| (distance < core).then(|| ('\u{2588}', heat(0.1 * distance / core))));
        if let ControlFlow::Break(pressed) = screen.frame(canvas)? {
            return Ok(ControlFlow::Break(pressed));
        }
    }
    Ok(ControlFlow::Continue(()))
}

fn burst(screen: &mut Screen, canvas: &mut Canvas, rng: &mut Rng) -> io::Result<ControlFlow<Input>> {
    let glyphs = ['*', '+', '\u{b7}'];
    let debris: Vec<Debris> = (0..DEBRIS_COUNT)
        .map(|index| Debris {
            angle: rng.between(0.0, TAU),
            speed: rng.between(0.5, 1.9),
            glyph: glyphs[index % glyphs.len()],
        })
        .collect();
    for frame in 0..BURST_FRAMES {
        let progress = f64::from(frame) / f64::from(BURST_FRAMES);
        let radius = 1.25 * ease_out(progress);
        let thickness = 0.05 + 0.12 * progress;
        let core = 0.12 * (1.0 - progress).powi(3);
        let ember_chance = 0.04 * (1.0 - progress);
        canvas.clear();
        canvas.each_distance(|distance| {
            let from_shell = (distance - radius).abs() / thickness;
            if distance < core {
                Some(('\u{2588}', heat(0.05)))
            } else if from_shell < 1.0 {
                let glyph = match from_shell {
                    f if f < 0.35 => '\u{2588}',
                    f if f < 0.7 => '\u{2593}',
                    _ => '\u{2592}',
                };
                Some((glyph, heat(progress * 0.85 + from_shell * 0.15)))
            } else if distance < radius && rng.unit() < ember_chance {
                Some(('\u{b7}', dim(heat(0.5 + 0.5 * progress), 0.7)))
            } else {
                None
            }
        });
        let travelled = ease_out(progress);
        let aspect = canvas.aspect;
        for piece in &debris {
            let reach = piece.speed * travelled;
            canvas.plot(
                piece.angle.cos() * reach,
                piece.angle.sin() * reach / aspect,
                piece.glyph,
                heat(progress + 0.1),
            );
        }
        if let ControlFlow::Break(pressed) = screen.frame(canvas)? {
            return Ok(ControlFlow::Break(pressed));
        }
    }
    Ok(ControlFlow::Continue(()))
}

fn credits(canvas: &mut Canvas) {
    let title = "s u p e r n o v a";
    let length = title.chars().count().max(2);
    let middle = canvas.height / 2;
    canvas.clear();
    canvas.text(middle.saturating_sub(1), title, |offset| heat(offset as f64 / (length - 1) as f64 * 0.8));
    canvas.text(middle + 1, "built from source by nova-nix", |_| (150, 150, 165));
    canvas.text(middle + 3, "space: again    q: quit", |_| (90, 90, 105));
}

/// Plays the animation once, or until a key cuts it short.
fn play(screen: &mut Screen, canvas: &mut Canvas, rng: &mut Rng) -> io::Result<ControlFlow<Input>> {
    let stars = match warp(screen, canvas, rng)? {
        ControlFlow::Continue(stars) => stars,
        ControlFlow::Break(pressed) => return Ok(ControlFlow::Break(pressed)),
    };
    if let ControlFlow::Break(pressed) = collapse(screen, canvas, &stars)? {
        return Ok(ControlFlow::Break(pressed));
    }
    burst(screen, canvas, rng)
}

fn main() -> io::Result<()> {
    let (columns, rows) = terminal::size()?;
    let mut canvas = Canvas::fitting(columns, rows);
    let mut rng = Rng::seeded();
    let mut screen = Screen::open()?;
    loop {
        if let ControlFlow::Break(Input::Quit) = play(&mut screen, &mut canvas, &mut rng)? {
            return Ok(());
        }
        loop {
            credits(&mut canvas);
            canvas.render(&mut screen.out)?;
            match next_input(&mut canvas, None)? {
                Input::Quit => return Ok(()),
                Input::Again => break,
                Input::Nothing | Input::Skip => {}
            }
        }
    }
}
