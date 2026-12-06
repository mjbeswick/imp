//! Terminal interface: raw ANSI, colours by role, one chat column.
//!
//! The worker thread owns the session; the UI thread owns the screen.
//! They talk over two channels, and confirmations block the worker until
//! the user answers.

use crate::agent::{Answer, Hooks, Session, Ui};
use crate::config::{ColorMode, Config, Verbosity};
use std::ffi::{c_int, c_ulong};
use std::io::Write;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

const ALT_ON: &str = "\x1b[?1049h\x1b[?25l\x1b[>1u\x1b[?2004h";
const ALT_OFF: &str = "\x1b[?1006l\x1b[?1002l\x1b[?1000l\x1b[?2004l\x1b[<u\x1b[?25h\x1b[?1049l";
/// SGR mouse reports, so the wheel reaches imp instead of the scrollback.
const MOUSE_ON: &str = "\x1b[?1000h\x1b[?1002h\x1b[?1006h";
/// How long a toast stays on screen once it is shown.
const TOAST: Duration = Duration::from_secs(5);

/// The variant of a toast: its background takes the colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastVariant {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl ToastVariant {
    /// The variant's name, the toast frame's title.
    fn name(self) -> &'static str {
        match self {
            ToastVariant::Info => "info",
            ToastVariant::Success => "success",
            ToastVariant::Warning => "warning",
            ToastVariant::Error => "error",
        }
    }

    /// The theme slot of the toast's colour. Matches `Palette::paint`'s
    /// mapping of the roles: info paints the accent.
    fn slot(self) -> crate::theme::Slot {
        use crate::theme::Slot;
        match self {
            ToastVariant::Info => Slot::Accent,
            ToastVariant::Success => Slot::Success,
            ToastVariant::Warning => Slot::Warning,
            ToastVariant::Error => Slot::Error,
        }
    }
}
const MOUSE_OFF: &str = "\x1b[?1006l\x1b[?1002l\x1b[?1000l";
/// Set from the `mouse` setting before raw mode starts.
static MOUSE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What raw mode writes on entry: the alternate screen, then the mouse if on.
fn enter_sequence(mouse: bool) -> String {
    if mouse {
        format!("{ALT_ON}{MOUSE_ON}")
    } else {
        ALT_ON.to_string()
    }
}

#[repr(C)]
struct Winsize {
    rows: u16,
    cols: u16,
    x: u16,
    y: u16,
}

extern "C" {
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
}

#[cfg(target_os = "macos")]
const TIOCGWINSZ: c_ulong = 0x4008_7468;
#[cfg(not(target_os = "macos"))]
const TIOCGWINSZ: c_ulong = 0x5413;

/// The chat screen as `cols << 16 | rows`, 0 until the first frame.
// ponytail: one global, as a process has one screen.
pub static SCREEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The chat screen's columns and rows, or None before the first frame.
pub fn screen() -> Option<(u16, u16)> {
    let v = SCREEN.load(Ordering::Relaxed);
    (v != 0).then(|| ((v >> 16) as u16, v as u16))
}

/// Give an agent command `COLUMNS` and `LINES` for the screen, when known,
/// and `IMP_TMP` for the scratch folder.
pub fn agent_env(cmd: &mut std::process::Command) {
    if let Some((cols, rows)) = screen() {
        cmd.env("COLUMNS", cols.to_string()).env("LINES", rows.to_string());
    }
    if let Some(dir) = crate::tools::scratch() {
        cmd.env("IMP_TMP", dir);
    }
}

fn size() -> (usize, usize) {
    let mut ws = Winsize {
        rows: 0,
        cols: 0,
        x: 0,
        y: 0,
    };
    let ok = unsafe { ioctl(1, TIOCGWINSZ, &mut ws as *mut Winsize) } == 0;
    if ok && ws.cols > 0 && ws.rows > 0 {
        (ws.cols as usize, ws.rows as usize)
    } else {
        (80, 24)
    }
}

/// The platform's `struct termios`, field for field.
///
/// glibc uses 32-bit flags, a `c_line` byte, and 32 control bytes; Darwin uses
/// 64-bit flags and 20 control bytes with no `c_line`. Getting this wrong makes
/// `tcsetattr` apply garbage, which is why raw mode silently failed on Linux.
#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Termios {
    iflag: u64,
    oflag: u64,
    cflag: u64,
    lflag: u64,
    cc: [u8; 20],
    ispeed: u64,
    ospeed: u64,
}

#[cfg(not(target_os = "macos"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Termios {
    iflag: u32,
    oflag: u32,
    cflag: u32,
    lflag: u32,
    line: u8,
    cc: [u8; 32],
    ispeed: u32,
    ospeed: u32,
}

#[cfg(target_os = "macos")]
type Flag = u64;
#[cfg(not(target_os = "macos"))]
type Flag = u32;

/// The flags `stty raw -echo` clears, by platform.
mod flags {
    #[cfg(target_os = "macos")]
    pub const IFLAGS: super::Flag = 0x1 | 0x2 | 0x8 | 0x20 | 0x40 | 0x80 | 0x100 | 0x200;
    #[cfg(not(target_os = "macos"))]
    pub const IFLAGS: super::Flag = 0x1 | 0x2 | 0x8 | 0x20 | 0x40 | 0x80 | 0x100 | 0x400;

    #[cfg(target_os = "macos")]
    pub const LFLAGS: super::Flag = 0x8 | 0x10 | 0x100 | 0x80 | 0x400;
    #[cfg(not(target_os = "macos"))]
    pub const LFLAGS: super::Flag = 0x8 | 0x40 | 0x2 | 0x1 | 0x8000;

    #[cfg(target_os = "macos")]
    pub const CSIZE: super::Flag = 0x300;
    #[cfg(not(target_os = "macos"))]
    pub const CSIZE: super::Flag = 0x30;

    #[cfg(target_os = "macos")]
    pub const CS8: super::Flag = 0x300;
    #[cfg(not(target_os = "macos"))]
    pub const CS8: super::Flag = 0x30;

    #[cfg(target_os = "macos")]
    pub const PARENB: super::Flag = 0x1000;
    #[cfg(not(target_os = "macos"))]
    pub const PARENB: super::Flag = 0x100;

    #[cfg(target_os = "macos")]
    pub const VMIN: usize = 16;
    #[cfg(not(target_os = "macos"))]
    pub const VMIN: usize = 6;

    #[cfg(target_os = "macos")]
    pub const VTIME: usize = 17;
    #[cfg(not(target_os = "macos"))]
    pub const VTIME: usize = 5;
}

const OPOST: Flag = 0x1;
const TCSANOW: c_int = 0;

static SAVED: std::sync::Mutex<Option<Termios>> = std::sync::Mutex::new(None);
const RESTORE: &str = "\x1b[?1006l\x1b[?1002l\x1b[?1000l\x1b[?2004l\x1b[<u\x1b[?25h\x1b[?1049l";

extern "C" {
    fn write(fd: std::ffi::c_int, buf: *const std::ffi::c_void, len: usize) -> isize;
    fn _exit(code: std::ffi::c_int) -> !;
    fn signal(sig: std::ffi::c_int, handler: usize) -> usize;
    fn tcgetattr(fd: c_int, termios: *mut Termios) -> c_int;
    fn tcsetattr(fd: c_int, action: c_int, termios: *const Termios) -> c_int;
    fn read(fd: c_int, buf: *mut std::ffi::c_void, len: usize) -> isize;
    fn pipe(fds: *mut c_int) -> c_int;
    fn poll(fds: *mut PollFd, n: Nfds, timeout: c_int) -> c_int;
}

#[repr(C)]
struct PollFd {
    fd: c_int,
    events: i16,
    revents: i16,
}

#[cfg(target_os = "linux")]
type Nfds = std::ffi::c_ulong;
#[cfg(not(target_os = "linux"))]
type Nfds = std::ffi::c_uint;

/// A command, such as `/shell` or a password prompt, owns the terminal. The
/// key reader must not read then: a read from the background stops imp, which
/// ends the user's own shell, or fails and leaves imp deaf.
static ATTACHED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The key reader has seen `ATTACHED` and stopped reading.
static PARKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Read keys from `fd` and send them on, never reading while `attached` is
/// set. Waits in `poll` so the flag is checked at least every 50 ms.
fn read_keys(fd: c_int, tx: Sender<Vec<u8>>, attached: &std::sync::atomic::AtomicBool, parked: &std::sync::atomic::AtomicBool) {
    use std::sync::atomic::Ordering::SeqCst;
    let mut buf = [0u8; 64];
    loop {
        if attached.load(SeqCst) {
            parked.store(true, SeqCst);
            std::thread::sleep(Duration::from_millis(10));
            continue;
        }
        parked.store(false, SeqCst);
        let mut p = PollFd { fd, events: 1, revents: 0 };
        // A timeout or a signal: look at the flag again.
        if unsafe { poll(&mut p, 1, 50) } <= 0 || attached.load(SeqCst) {
            continue;
        }
        let n = unsafe { read(fd, buf.as_mut_ptr().cast(), buf.len()) };
        if n == 0 {
            break;
        }
        if n < 0 {
            // ponytail: a failed read is retried, not fatal; SIGHUP still ends imp.
            std::thread::sleep(Duration::from_millis(50));
            continue;
        }
        if tx.send(buf[..n as usize].to_vec()).is_err() {
            break;
        }
    }
}

/// Cut the OSC 11 answer out of what was read during the query. The rest is
/// keys the user typed meanwhile, in order.
fn split_osc_reply(read: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let Some(start) = read.windows(5).position(|w| w == b"\x1b]11;") else {
        return (Vec::new(), read.to_vec());
    };
    let body = &read[start..];
    let end = body
        .iter()
        .enumerate()
        .find_map(|(i, &b)| match b {
            0x07 => Some(i + 1),
            b'\\' if i > 0 && body[i - 1] == 0x1b => Some(i + 1),
            _ => None,
        })
        .unwrap_or(body.len());
    let mut rest = read[..start].to_vec();
    rest.extend_from_slice(&body[end..]);
    (body[..end].to_vec(), rest)
}

/// Ask the terminal for its background with OSC 11, waiting at most about
/// 100 ms. Runs in raw mode, before the input thread starts. Also returns the
/// keys typed while it waited, for the key reader.
fn query_light() -> (Option<bool>, Vec<u8>) {
    let mut saved = std::mem::MaybeUninit::<Termios>::uninit();
    if unsafe { tcgetattr(0, saved.as_mut_ptr()) } != 0 {
        return (None, Vec::new());
    }
    let saved = unsafe { saved.assume_init() };
    let mut timed = saved;
    timed.cc[flags::VMIN] = 0;
    timed.cc[flags::VTIME] = 1;
    unsafe { tcsetattr(0, TCSANOW, &timed) };
    let ask = b"\x1b]11;?\x07";
    unsafe { write(1, ask.as_ptr().cast(), ask.len()) };
    let start = Instant::now();
    let mut reply = Vec::new();
    let mut buf = [0u8; 64];
    while start.elapsed() < Duration::from_millis(100) {
        let n = unsafe { read(0, buf.as_mut_ptr().cast(), buf.len()) };
        if n <= 0 {
            break;
        }
        reply.extend_from_slice(&buf[..n as usize]);
        if reply.ends_with(b"\x07") || reply.ends_with(b"\x1b\\") {
            break;
        }
    }
    unsafe { tcsetattr(0, TCSANOW, &saved) };
    let (answer, typed) = split_osc_reply(&reply);
    (crate::theme::light_from_osc(&answer), typed)
}

/// Put the terminal back the way it was found. Safe to call more than once.
fn restore_terminal() {
    if let Ok(mut slot) = SAVED.lock() {
        if let Some(saved) = slot.take() {
            unsafe {
                tcsetattr(0, TCSANOW, &saved);
            }
        }
    }
}

/// The write end of the watchdog pipe, for the signal handler.
static QUIT_FD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

extern "C" fn on_signal(_: std::ffi::c_int) {
    // If the reset below blocks on a terminal that stopped reading, the
    // watchdog ends the process anyway.
    let fd = QUIT_FD.load(Ordering::Relaxed);
    if fd >= 0 {
        unsafe {
            write(fd, [1u8].as_ptr().cast(), 1);
        }
    }
    if let Ok(mut slot) = SAVED.try_lock() {
        if let Some(saved) = slot.take() {
            unsafe {
                tcsetattr(0, TCSANOW, &saved);
            }
        }
    }
    unsafe {
        write(1, RESTORE.as_ptr().cast(), RESTORE.len());
        _exit(1);
    }
}

/// Restore on panic and on SIGTERM/SIGINT, not only on a clean drop.
/// The write end of the resize pipe, for the signal handler.
static WINCH_FD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

extern "C" fn on_winch(_: std::ffi::c_int) {
    let fd = WINCH_FD.load(Ordering::Relaxed);
    if fd >= 0 {
        // write(2) is async-signal-safe; a full pipe already means "wake".
        unsafe {
            write(fd, [1u8].as_ptr().cast(), 1);
        }
    }
}

/// Turn SIGWINCH into an empty message on the key channel, so a resize wakes
/// an idle loop at once.
fn wake_on_resize(tx: Sender<Vec<u8>>) {
    let mut fds = [0 as c_int; 2];
    if unsafe { pipe(fds.as_mut_ptr()) } != 0 {
        return;
    }
    WINCH_FD.store(fds[1], Ordering::Relaxed);
    unsafe {
        signal(SIGWINCH, on_winch as *const () as usize);
    }
    std::thread::spawn(move || {
        let mut byte = [0u8; 1];
        while unsafe { read(fds[0], byte.as_mut_ptr().cast(), 1) } > 0 {
            if tx.send(Vec::new()).is_err() {
                break;
            }
        }
    });
}

/// SIGWINCH is 28 on macOS and Linux.
const SIGWINCH: c_int = 28;

fn install_guards() {
    std::panic::set_hook(Box::new(|info| {
        restore_terminal();
        unsafe {
            write(1, RESTORE.as_ptr().cast(), RESTORE.len());
        }
        eprintln!("{info}");
    }));
    unsafe {
        signal(15, on_signal as *const () as usize);
        signal(2, on_signal as *const () as usize);
        signal(1, on_signal as *const () as usize);
    }
    let mut fds = [0 as c_int; 2];
    if unsafe { pipe(fds.as_mut_ptr()) } == 0 {
        QUIT_FD.store(fds[1], Ordering::Relaxed);
        std::thread::spawn(move || {
            let mut byte = [0u8; 1];
            if unsafe { read(fds[0], byte.as_mut_ptr().cast(), 1) } > 0 {
                std::thread::sleep(Duration::from_secs(1));
                unsafe { _exit(1) };
            }
        });
    }
}

/// Raw mode through termios, so imp owns the mode it changed.
struct RawMode;

fn raw_of(saved: Termios) -> Termios {
    let mut raw = saved;
    raw.iflag &= !flags::IFLAGS;
    raw.oflag &= !OPOST;
    raw.lflag &= !flags::LFLAGS;
    raw.cflag &= !(flags::CSIZE | flags::PARENB);
    raw.cflag |= flags::CS8;
    raw.cc[flags::VMIN] = 1;
    raw.cc[flags::VTIME] = 0;
    raw
}

impl RawMode {
    fn enter() -> Self {
        // Plain old data, so zeroing is a valid starting point for tcgetattr.
        let mut saved: Termios = unsafe { std::mem::zeroed() };
        if unsafe { tcgetattr(0, &mut saved) } == 0 {
            unsafe {
                tcsetattr(0, TCSANOW, &raw_of(saved));
            }
            if let Ok(mut slot) = SAVED.lock() {
                *slot = Some(saved);
            }
        }
        print!("{}", enter_sequence(MOUSE.load(Ordering::Relaxed)));
        std::io::stdout().flush().ok();
        Self
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        restore_terminal();
        print!("{ALT_OFF}");
        std::io::stdout().flush().ok();
    }
}

/// Keep Enter readable in line mode.
///
/// Canonical mode holds input until it sees a line delimiter, so a terminal
/// with its CR-to-NL mapping off never delivers a typed Enter. Turn the
/// mapping on for the session and put the original mode back on exit.
pub struct LineMode {
    saved: Option<Termios>,
}

const ICRNL: Flag = 0x100;
const IGNCR: Flag = 0x80;

impl LineMode {
    pub fn enter() -> Self {
        // Plain old data, so zeroing is a valid starting point for tcgetattr.
        let mut saved: Termios = unsafe { std::mem::zeroed() };
        if unsafe { tcgetattr(0, &mut saved) } != 0 {
            return Self { saved: None };
        }
        let mut tuned = saved;
        tuned.iflag |= ICRNL;
        tuned.iflag &= !IGNCR;
        unsafe {
            tcsetattr(0, TCSANOW, &tuned);
        }
        Self { saved: Some(saved) }
    }
}

impl Drop for LineMode {
    fn drop(&mut self) {
        if let Some(saved) = self.saved {
            unsafe {
                tcsetattr(0, TCSANOW, &saved);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
    Thinking,
    Tool,
    Error,
    Info,
    Add,
    Delete,
    /// Diff context and notes under a step: muted, without thinking's `~`.
    Context,
    Border,
    Success,
    Code,
    Link,
}

pub(crate) struct Palette {
    pub(crate) on: bool,
    /// Colour as the terminal and settings allow it, before `mono` turns it off.
    allowed: bool,
    truecolor: bool,
    theme: &'static crate::theme::Theme,
}

impl Palette {
    pub(crate) fn detect(cfg: &Config) -> Self {
        let tty = unsafe { isatty(1) } != 0;
        let theme = crate::theme::load();
        let mut on = match cfg.color {
            ColorMode::Never => false,
            ColorMode::Always => true,
            ColorMode::Auto => tty && std::env::var_os("NO_COLOR").is_none(),
        };
        let allowed = on;
        if theme.name == "mono" {
            on = false;
        }
        let truecolor = std::env::var("COLORTERM")
            .map(|v| v.contains("truecolor") || v.contains("24bit"))
            .unwrap_or(false);
        Self {
            on,
            allowed,
            truecolor,
            theme,
        }
    }

    /// The same terminal and settings, painting with another theme.
    pub(crate) fn with_theme(&self, theme: &'static crate::theme::Theme) -> Self {
        Self {
            on: self.allowed && theme.name != "mono",
            allowed: self.allowed,
            truecolor: self.truecolor,
            theme,
        }
    }

    /// The highlighted picker row: user text on the select background.
    /// `text` already styled, on the select background. Every reset inside it
    /// brings the background back, so the highlight holds across the row.
    pub(crate) fn select_styled(&self, text: &str) -> String {
        if !self.on {
            return self.styled("7", text.to_string());
        }
        let bg = self.background(self.theme.rgb(crate::theme::Slot::Select));
        format!("{bg}{}\x1b[0m", text.replace("\x1b[0m", &format!("\x1b[0m{bg}")))
    }

    pub(crate) fn select(&self, text: &str) -> String {
        if !self.on {
            // Mono: no background, so the row is reversed.
            return self.styled("7", text.to_string());
        }
        let bg = self.background(self.theme.rgb(crate::theme::Slot::Select));
        // The fg reset inside `paint` keeps the background until the end.
        format!("{bg}{}\x1b[0m", self.paint(Role::User, text).replace("\x1b[0m", "\x1b[39m"))
    }

    /// The background escape for one colour: truecolour, or the 256-colour fallback.
    fn background(&self, rgb: [u8; 3]) -> String {
        if self.truecolor {
            format!("\x1b[48;2;{};{};{}m", rgb[0], rgb[1], rgb[2])
        } else {
            format!("\x1b[48;5;{}m", crate::theme::to_256(rgb))
        }
    }

    /// The panel colour: derived from the theme's text colour, so the picker
    /// and the composer share one fill.
    fn panel_rgb(&self) -> [u8; 3] {
        self.theme.panel()
    }

    /// A run of a diff row: text colour on the row's tint, or on a tint
    /// twice as strong and bold when the words changed.
    pub(crate) fn diff_run(&self, role: Role, text: &str, mark: u8) -> String {
        use crate::syntax::{COMMENT, KEYWORD, NUMBER, STRING};
        use crate::theme::{strong_text, tint_256, tint_256_strong, tint_by, to_256, Slot};
        let band = self.theme.rgb(if role == Role::Add { Slot::Success } else { Slot::Error });
        let fg = self.theme.rgb(Slot::Text);
        let changed = mark & CHANGED != 0;
        let kind = mark & !CHANGED;
        // Changed words take white or black for contrast; otherwise strings,
        // numbers, and comments take their colours.
        let colour = match kind {
            _ if changed => None,
            STRING => Some(Slot::Success),
            NUMBER => Some(Slot::Accent),
            COMMENT => Some(Slot::Muted),
            _ => None,
        };
        let mut attrs = String::new();
        if changed || kind == KEYWORD {
            attrs.push_str("\x1b[1m");
        }
        if kind == COMMENT {
            attrs.push_str("\x1b[3m");
        }
        // A syntax colour too faint on this tint gives way to the text colour;
        // the bold or italic stays.
        use crate::theme::{contrast, from_256};
        if self.truecolor {
            let bg = tint_by(band, fg, if changed { 2 } else { 1 });
            let [x, y, z] = match colour.map(|slot| self.theme.rgb(slot)) {
                Some(c) if contrast(c, bg) >= 4.5 => c,
                _ if changed => strong_text(fg),
                _ => fg,
            };
            let [r, g, b] = bg;
            format!("\x1b[48;2;{r};{g};{b}m\x1b[38;2;{x};{y};{z}m{attrs}{text}\x1b[0m")
        } else {
            let (bg, f) = if changed { tint_256_strong(band, fg) } else { tint_256(band, fg) };
            let f = match colour.map(|slot| to_256(self.theme.rgb(slot))) {
                Some(c) if contrast(from_256(c), from_256(bg)) >= 4.5 => c,
                _ => f,
            };
            format!("\x1b[48;5;{bg}m\x1b[38;5;{f}m{attrs}{text}\x1b[0m")
        }
    }

    /// SGR attributes ahead of painted text. `mono` keeps them; `NO_COLOR`
    /// and `never` drop them with every other escape.
    pub(crate) fn styled(&self, codes: &str, painted: String) -> String {
        match (self.allowed && !codes.is_empty(), self.on) {
            (false, _) => painted,
            // `paint` already ends in a full reset.
            (true, true) => format!("\x1b[{codes}m{painted}"),
            (true, false) => format!("\x1b[{codes}m{painted}\x1b[0m"),
        }
    }

    /// Inline code: text on a tint of the code colour, as diff rows are,
    /// since the code colour on its own tint is too faint in some themes.
    /// Reversed under mono.
    pub(crate) fn code(&self, text: &str) -> String {
        if !self.on {
            return self.styled("7", text.to_string());
        }
        use crate::theme::{tint, tint_256, Slot};
        let (c, fg) = (self.theme.rgb(Slot::Code), self.theme.rgb(Slot::Text));
        if self.truecolor {
            let ([r, g, b], [x, y, z]) = (tint(c, fg), fg);
            format!("\x1b[48;2;{r};{g};{b}m\x1b[38;2;{x};{y};{z}m{text}\x1b[0m")
        } else {
            let (bg, fg) = tint_256(c, fg);
            format!("\x1b[48;5;{bg}m\x1b[38;5;{fg}m{text}\x1b[0m")
        }
    }

    /// The composer block's fill: the same panel as the picker. Empty with
    /// colour off, so the block draws no fill.
    pub(crate) fn panel_bg(&self) -> String {
        if !self.on {
            return String::new();
        }
        self.background(self.panel_rgb())
    }

    pub(crate) fn theme_name(&self) -> &'static str {
        self.theme.name
    }

    pub(crate) fn paint(&self, role: Role, text: &str) -> String {
        if !self.on {
            return text.to_string();
        }
        use crate::theme::Slot;
        let slot = match role {
            Role::User => Slot::User,
            Role::Assistant => Slot::Text,
            Role::Thinking | Role::Context => Slot::Muted,
            Role::Tool => Slot::Tool,
            Role::Error | Role::Delete => Slot::Error,
            Role::Info => Slot::Accent,
            Role::Add | Role::Success => Slot::Success,
            Role::Border => Slot::Border,
            Role::Code => Slot::Code,
            Role::Link => Slot::Link,
        };
        let [r, g, b] = self.theme.rgb(slot);
        let fallback = crate::theme::to_256([r, g, b]);
        // Diff lines: plain text on a tint, so they never read as a ✓.
        if matches!(role, Role::Add | Role::Delete) {
            // The indent stays on the terminal background; the tint starts at the sign.
            let body = text.trim_start_matches(' ');
            let lead = &text[..text.len() - body.len()];
            let text = body;
            let fg = self.theme.rgb(Slot::Text);
            let bg = crate::theme::tint([r, g, b], fg);
            return if self.truecolor {
                format!(
                    "{lead}\x1b[48;2;{};{};{}m\x1b[38;2;{};{};{}m{text}\x1b[0m",
                    bg[0], bg[1], bg[2], fg[0], fg[1], fg[2]
                )
            } else {
                let (bg, fg) = crate::theme::tint_256([r, g, b], fg);
                format!("{lead}\x1b[48;5;{bg}m\x1b[38;5;{fg}m{text}\x1b[0m")
            };
        }
        if self.truecolor {
            format!("\x1b[38;2;{r};{g};{b}m{text}\x1b[0m")
        } else {
            format!("\x1b[38;5;{fallback}m{text}\x1b[0m")
        }
    }

    /// Text in a theme slot, as an agent's colour names it. Plain with colour off.
    pub(crate) fn paint_slot(&self, slot: crate::theme::Slot, text: &str) -> String {
        if !self.on {
            return text.to_string();
        }
        let [r, g, b] = self.theme.rgb(slot);
        if self.truecolor {
            format!("\x1b[38;2;{r};{g};{b}m{text}\x1b[0m")
        } else {
            format!("\x1b[38;5;{}m{text}\x1b[0m", crate::theme::to_256([r, g, b]))
        }
    }
}

/// The slot a shell draft's bar and footer name take, whichever agent is active.
/// Success: distinct from the agent accents and from yolo's error red.
fn shell_slot() -> crate::theme::Slot {
    crate::theme::Slot::Success
}

/// The theme slot an agent colour name stands for. A name is one of
/// `store::COLOURS`; anything else reads as the accent. The theme has no info
/// slot (`Role::Info` paints the accent), so `info` takes the code slot, the
/// most distinct of the rest.
fn colour_slot(name: &str) -> crate::theme::Slot {
    use crate::theme::Slot;
    match name {
        "user" => Slot::User,
        "success" => Slot::Success,
        "tool" => Slot::Tool,
        "info" => Slot::Code,
        _ => Slot::Accent,
    }
}

extern "C" {
    fn isatty(fd: c_int) -> c_int;
}

/// What a click does: replay a key, or choose a picker match by index.
#[derive(Debug, Clone, PartialEq)]
enum Target {
    Key(Key),
    Row(usize),
    /// Copy entry `0`, or its fenced block `1` when set.
    Copy(usize, Option<usize>),
    /// Expand or collapse the latest turn's tool row at this entry.
    Tool(usize),
    /// A sent message at this entry: its actions open on a click.
    Message(usize),
    /// The running count above the prompt: a click opens the Background list.
    Background,
}

/// A child agent the Background modal lists while it runs: its `task` call, its name, its current step, when it
/// started, and its output so far.
#[derive(Clone, Debug)]
pub struct ChildRow {
    pub call: String,
    pub name: String,
    pub step: String,
    pub started: std::time::Instant,
    pub lines: Vec<String>,
}

/// A job's last non-empty output line, cut to fit a Background row.
fn last_line(path: &std::path::Path) -> String {
    let Ok(text) = std::fs::read_to_string(path) else {
        return String::new();
    };
    text.lines().rev().find(|l| !l.trim().is_empty()).map(|l| fit(l, 80)).unwrap_or_default()
}

/// The last `max` lines of a text file, joined, or nothing when it cannot be read.
fn tail_text(path: &std::path::Path, max: usize) -> String {
    let Ok(text) = std::fs::read_to_string(path) else {
        return String::new();
    };
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(max)..].join("\n")
}

/// A background job the Background modal lists: its command, its elapsed seconds, its last output line, and
/// its log file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobRow {
    pub id: u64,
    pub command: String,
    pub elapsed: u64,
    pub last: String,
    pub log: std::path::PathBuf,
}

/// The copy label at a reply's or code block's right edge.
const COPY: char = '⧉';

/// Text without colour codes or control bytes, so columns match the screen.
/// Rows as terminal bytes inside one synchronised update. With `before`,
/// rows equal to it are skipped and the rest are placed by cursor moves;
/// without it every row is written from the top.
///
/// A row is written first and then erased to its end, so it is never blank
/// on screen. A row that fills the width is not erased: with wrap off, the
/// cursor rests on its last cell and the erase would take that cell.
fn paint_rows(screen: &[String], before: Option<&[String]>, cols: usize, tail: &str) -> String {
    let mut out = String::from("\x1b[?2026h\x1b[?25l\x1b[?7l");
    let last = screen.len().saturating_sub(1);
    if before.is_none() {
        out.push_str("\x1b[H");
    }
    for (i, row) in screen.iter().enumerate() {
        match before {
            Some(b) if b.get(i) == Some(row) => continue,
            Some(_) => out.push_str(&format!("\x1b[{};1H", i + 1)),
            // A full frame clears from the status row down, leftovers of a resize included.
            None if i == last => out.push_str("\x1b[J"),
            None => {}
        }
        out.push_str(row);
        if unpaint(row).chars().count() < cols {
            out.push_str("\x1b[K");
        }
        if before.is_none() && i < last {
            out.push_str("\r\n");
        }
    }
    out.push_str("\x1b[?7h");
    out.push_str(tail);
    out.push_str("\x1b[?2026l");
    out
}

fn unpaint(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\x1b' {
            for n in it.by_ref() {
                if n.is_ascii_alphabetic() {
                    break;
                }
            }
        } else if !c.is_control() {
            out.push(c);
        }
    }
    out
}

/// `y` and `n` pick only when the choices are Yes and No; elsewhere they type.
fn yes_no(opts: &[String]) -> bool {
    matches!(opts, [y, n] if y.trim_end_matches(" (Recommended)").eq_ignore_ascii_case("yes")
        && n.trim_end_matches(" (Recommended)").eq_ignore_ascii_case("no"))
}

/// Click targets in one drawn row: each `[k] label` chip replays `k`, and
/// `Esc stop` replays Esc. A chip runs to the next double space.
fn chip_targets(row: usize, text: &str) -> Vec<(usize, usize, usize, Target)> {
    let chars: Vec<char> = text.chars().collect();
    let end_of = |from: usize| {
        let mut j = from;
        while j < chars.len() && !(chars[j] == ' ' && chars.get(j + 1) == Some(&' ')) {
            j += 1;
        }
        j
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' && chars.get(i + 2) == Some(&']') && chars[i + 1].is_ascii_alphanumeric() {
            let end = end_of(i);
            out.push((row, i + 1, end, Target::Key(Key::Char(chars[i + 1]))));
            i = end;
        } else if chars[i..].starts_with(&['E', 's', 'c', ' ']) {
            let end = end_of(i);
            out.push((row, i + 1, end, Target::Key(Key::Esc)));
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
pub enum Key {
    Char(char),
    Enter,
    Newline,
    Tab,
    BackTab,
    Backspace,
    Esc,
    Up,
    Down,
    /// Ctrl with Up or Down: step through the sent messages.
    CtrlUp,
    CtrlDown,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    /// Forward delete; Shift+Delete too.
    Delete,
    /// Shift with Up, Down, Left, Right, Home, or End: extend the selection.
    Select(Move),
    /// Option or Alt with ←/→ (or Alt+B/F): move by word.
    Word(Move),
    /// Shift+Option with ←/→: extend the selection by word.
    SelectWord(Move),
    /// Delete a word: after the caret when true, before it otherwise.
    DeleteWord(bool),
    Ctrl(char),
    WheelUp,
    WheelDown,
    /// A left-button press at a 1-based column and row.
    Click(u16, u16),
    /// Text the terminal marked as pasted, line breaks as `\n`.
    Paste(String),
    /// The pointer moved with the left button held, and where it let go.
    Drag(u16, u16),
    Release(u16, u16),
    Unknown,
}

/// A caret move that a Shift turns into a selection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Move {
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
}

pub fn decode(buf: &mut Vec<u8>) -> Vec<Key> {
    let mut keys = Vec::new();
    while !buf.is_empty() {
        let b = buf[0];
        if b == 0x1b {
            if buf.starts_with(b"\x1b[200~") {
                // A paste may span reads: wait for its end marker.
                let Some(end) = buf.windows(6).position(|w| w == b"\x1b[201~") else { break };
                let text = String::from_utf8_lossy(&buf[6..end]).replace("\r\n", "\n").replace('\r', "\n");
                buf.drain(..end + 6);
                keys.push(Key::Paste(text));
                continue;
            }
            if buf.len() >= 2 && buf[1] == b'[' {
                if let Some((len, key)) = control_sequence(buf) {
                    buf.drain(..len);
                    keys.push(key);
                    continue;
                }
            }
            if buf.len() >= 2 && buf[1] == b'\r' {
                buf.drain(..2);
                keys.push(Key::Newline);
                continue;
            }
            // Alt sends ESC and the key in one write; a lone Esc arrives alone.
            let alt = match buf.get(1) {
                Some(b'b') => Some(Key::Word(Move::Left)),
                Some(b'f') => Some(Key::Word(Move::Right)),
                Some(b'd') => Some(Key::DeleteWord(true)),
                Some(0x7f) | Some(0x08) => Some(Key::DeleteWord(false)),
                _ => None,
            };
            if let Some(key) = alt {
                buf.drain(..2);
                keys.push(key);
                continue;
            }
            buf.remove(0);
            keys.push(Key::Esc);
            continue;
        }
        buf.remove(0);
        keys.push(match b {
            b'\r' => Key::Enter,
            b'\n' => Key::Newline,
            b'\t' => Key::Tab,
            0x7f | 0x08 => Key::Backspace,
            0x01..=0x1a => Key::Ctrl((b - 1 + b'a') as char),
            0x00 => Key::Unknown,
            _ => {
                // Multi-byte UTF-8: collect continuation bytes.
                let need = utf8_len(b);
                let mut bytes = vec![b];
                while bytes.len() < need && !buf.is_empty() {
                    bytes.push(buf.remove(0));
                }
                match std::str::from_utf8(&bytes) {
                    Ok(s) => Key::Char(s.chars().next().unwrap_or('?')),
                    Err(_) => Key::Unknown,
                }
            }
        });
    }
    keys
}

/// One complete `ESC [ ... <final>` sequence: its length and the key it means.
///
/// Scanning to the final byte keeps longer forms working, such as
/// `CSI 1 ; 2 A` for a modified arrow, instead of leaking the parameters as
/// typed characters.
fn control_sequence(buf: &[u8]) -> Option<(usize, Key)> {
    let mut i = 2;
    while i < buf.len() {
        let b = buf[i];
        if (0x40..=0x7e).contains(&b) {
            let params = &buf[2..i];
            if let (Some(sgr), b'M' | b'm') = (params.strip_prefix(b"<"), b) {
                return Some((i + 1, mouse(sgr, b == b'M')));
            }
            // `1;2` is Shift, `1;3` Alt, `1;4` Shift+Alt; other modifiers
            // keep the plain key.
            let shift = params == b"1;2";
            let (alt, shift_alt) = (params == b"1;3", params == b"1;4");
            let ctrl = params == b"1;5";
            let key = match b {
                b'A' if ctrl => Key::CtrlUp,
                b'B' if ctrl => Key::CtrlDown,
                b'C' if alt => Key::Word(Move::Right),
                b'D' if alt => Key::Word(Move::Left),
                b'C' if shift_alt => Key::SelectWord(Move::Right),
                b'D' if shift_alt => Key::SelectWord(Move::Left),
                b'A' if shift => Key::Select(Move::Up),
                b'B' if shift => Key::Select(Move::Down),
                b'C' if shift => Key::Select(Move::Right),
                b'D' if shift => Key::Select(Move::Left),
                b'H' if shift => Key::Select(Move::Home),
                b'F' if shift => Key::Select(Move::End),
                b'A' => Key::Up,
                b'B' => Key::Down,
                b'C' => Key::Right,
                b'D' => Key::Left,
                b'H' => Key::Home,
                b'F' => Key::End,
                b'Z' => Key::BackTab,
                b'~' => match params {
                    b"5" => Key::PageUp,
                    b"6" => Key::PageDown,
                    b"3" | b"3;2" => Key::Delete,
                    b"3;3" => Key::DeleteWord(true),
                    // tmux, screen, and rxvt send Home and End this way.
                    b"1" | b"7" => Key::Home,
                    b"4" | b"8" => Key::End,
                    b"1;2" | b"7;2" => Key::Select(Move::Home),
                    b"4;2" | b"8;2" => Key::Select(Move::End),
                    _ => Key::Unknown,
                },
                b'u' => disambiguated(params),
                _ => Key::Unknown,
            };
            return Some((i + 1, key));
        }
        i += 1;
    }
    None
}

/// An SGR mouse report `b;x;y`, ending `M` for a press and `m` for a release.
/// The wheel and a left press matter; releases, drags, and other buttons do not.
fn mouse(params: &[u8], press: bool) -> Key {
    let text = std::str::from_utf8(params).unwrap_or("");
    let mut parts = text.split(';').map(|p| p.parse::<u32>().ok());
    let button = parts.next().flatten().unwrap_or(0);
    let x = parts.next().flatten().unwrap_or(0) as u16;
    let y = parts.next().flatten().unwrap_or(0) as u16;
    // Bits 4, 8, and 16 are shift, alt, and ctrl held during the event.
    match button & !0b11100 {
        64 => Key::WheelUp,
        65 => Key::WheelDown,
        0 if press && x > 0 && y > 0 => Key::Click(x, y),
        32 if press => Key::Drag(x, y),
        0 if x > 0 && y > 0 => Key::Release(x, y),
        _ => Key::Unknown,
    }
}

/// `CSI <codepoint> ; <modifier> u`, the disambiguated form of a key.
///
/// The modifier is one plus a bit set: 1 shift, 2 alt, 4 ctrl.
fn disambiguated(params: &[u8]) -> Key {
    let text = std::str::from_utf8(params).unwrap_or("");
    let mut parts = text.split(';');
    let code: u32 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let modifiers: u32 = parts.next().and_then(|p| p.parse().ok()).unwrap_or(1);
    let bits = modifiers.saturating_sub(1);
    let shift = bits & 1 == 1;
    // Ctrl is bit 4 of the modifier set; the terminal reports it as the letter's
    // codepoint, so map it back to the control key the handler knows.
    if bits & 4 == 4 {
        if let Some(c) = char::from_u32(code) {
            let lower = c.to_ascii_lowercase();
            if lower.is_ascii_lowercase() {
                return Key::Ctrl(lower);
            }
        }
    }
    match code {
        13 if shift => Key::Newline,
        13 => Key::Enter,
        9 => Key::Tab,
        27 => Key::Esc,
        127 => Key::Backspace,
        // A printable codepoint with no Ctrl (bit 4) or Alt (bit 2) is typed text;
        // Shift (bit 1) selects its capital.
        _ => match char::from_u32(code) {
            Some(c) if !c.is_control() && bits & 6 == 0 => {
                let c = if shift { c.to_uppercase().next().unwrap_or(c) } else { c };
                Key::Char(c)
            }
            _ => Key::Unknown,
        },
    }
}

fn utf8_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else {
        4
    }
}

pub enum Cmd {
    /// `/edit`: run this argument list in the foreground.
    Edit(Vec<String>),
    /// `/editor`: start this argument list detached, without waiting.
    Open(Vec<String>),
    Prompt(String),
    /// Send this typed message again, dropping what followed it.
    Retry(String),
    Attach(Vec<crate::api::Image>),
    /// Drop the last unsent attachment.
    Detach,
    /// `/skill <name>`: send this skill's instructions with the next message only.
    LoadSkill(String),
    /// `/diff` with its arguments.
    Diff(String),
    /// Fork the session cut before the user message with this ordinal, and show the cut transcript.
    ForkAt(usize),
    /// Revert the files edited from the user message with this ordinal onward, and cut the messages there.
    Revert(usize),
    SetThinking(bool),
    SetEffort(Option<String>),
    SetAgent(String),
    /// A setting changed in the `/settings` form, applied to the session.
    SetConfig(String, String),
    SetModel(String),
    ListModels,
    ShowAgent,
    Fork,
    Shell,
    RenameCurrent(String),
    UseProvider {
        name: String,
        dialect: String,
        base: String,
        model: String,
        key_env: String,
    },
    RevokeAllow { shape: String, always: bool },
    AllowAlways(String),
    SetRoot(std::path::PathBuf),
    /// Summarise now, with the optional focus text the user typed after `/compact`.
    Compact(Option<String>),
    /// Work across turns until the goal is met.
    Goal(String),
    GoalOff,
    /// `/change`: record this OpenSpec change name on the session, or clear it with `None`.
    Change(Option<String>),
    /// `/todo`: change the session's to-do list.
    Todo(crate::store::TodoOp),
    /// Pause the goal after its current round.
    GoalPause,
    /// Change the goal's text; the round stays.
    GoalEdit(String),
    Resume(String),
    Reload,
    SetPermissions(crate::config::Permissions),
    Rename(String, String),
    Delete(String),
    NewSession,
    Reset,
    Quit,
}

/// The state of a to-do item as the list shows it.
fn todo_mark(t: &crate::store::Todo) -> &'static str {
    if t.done { "[x]" } else { "[ ]" }
}

pub enum Ev {
    /// The session's to-do list and the number its next item takes.
    Todos(Vec<crate::store::Todo>, u64),
    Token(String),
    /// A turn the session started on its own, with a one-line summary.
    Woke(String),
    /// Output for the user, with its colours.
    Show(String),
    /// A restored conversation, drawn in place of the transcript.
    Replay(Vec<(Role, String)>),
    Root(std::path::PathBuf),
    Think(String),
    ToolStart {
        name: String,
        summary: String,
        args: String,
    },
    ToolEnd {
        ok: bool,
        preview: String,
        output: String,
        detail: String,
        ms: u128,
    },
    Info(String),
    /// Background commands running, as the worker last counted them.
    Jobs(usize),
    /// A child agent's life, from the worker.
    Child(crate::agent::ChildEvent),
    /// The background jobs running now, with their time and last line. Sent when they change.
    JobRows(Vec<JobRow>),
    /// The session's history as of the last change, for a `/btw` side question.
    Context(Vec<crate::api::Message>),
    /// A `/btw` side question's answer, or why it failed.
    Side(Result<String, String>),
    Error(String),
    Models(Vec<String>),
    /// A command shape the user allowed, for this session or for good.
    Allow { shape: String, always: bool },
    /// A command shape a confirmation was shown for, and how it was answered.
    ShapeAsked { shape: String, allowed: bool },
    Usage {
        /// The context estimate, when this event carries one.
        tokens: Option<u64>,
        hit: u64,
        miss: u64,
        output: u64,
        model: Option<String>,
    },
    Confirm {
        what: String,
        reply: Sender<Answer>,
        /// Whether `a` (always) is offered.
        always: bool,
    },
    Question {
        q: String,
        opts: Vec<String>,
        /// One per option; empty when it has none.
        descs: Vec<String>,
        multiple: bool,
        reply: Sender<Option<Vec<String>>>,
    },
    Done(Option<String>),
    /// A failed request waits `secs` before retry `attempt` of `of`.
    Retry { secs: u64, attempt: u32, of: u32 },
    /// The config as re-read by `/reload`; the chat applies what changed.
    Config(Box<Config>),
    /// The user's likely next message, drawn greyed out in an empty input.
    Suggest(String),
    /// A summary of a long first message, as the session title. Ignored when
    /// the user has renamed the session.
    Title(String),
    /// A `/rename` the worker saved: the title bar takes it.
    Renamed(String),
    /// A notice from a session's work: a finished job. The chat shows it as an
    /// info row, and a background session shows it as a toast.
    Notice(String),
    /// Changed files for `/diff`; true for `/diff git`.
    Diff(Vec<crate::agent::FileDiff>, bool),
    /// A revert finished: the messages from user message `from` are gone, `files` files were restored, and
    /// a shell command ran in the reverted turns, which a revert does not undo.
    Reverted { from: usize, files: usize, shell: bool },
    /// A goal round begins.
    GoalRound { text: String, round: u32, rounds: u32 },
    /// The goal ended, and why.
    GoalEnd(String),
    /// The goal stopped at a round boundary because it was paused.
    GoalPaused,
}

struct WorkerHooks {
    tx: Sender<Ev>,
    waited: Duration,
}

impl Hooks for WorkerHooks {
    fn allowed(&mut self, shape: &str, always: bool) {
        let _ = self.tx.send(Ev::Allow {
            shape: shape.to_string(),
            always,
        });
    }

    fn answered(&mut self, shape: &str, answer: Answer) {
        let _ = self.tx.send(Ev::ShapeAsked {
            shape: shape.to_string(),
            allowed: matches!(answer, Answer::Yes | Answer::Session | Answer::Always),
        });
    }

    fn ui(&mut self, event: Ui) {
        let ev = match event {
            Ui::Child(child) => Ev::Child(child),
            Ui::Content(t) => Ev::Token(t),
            Ui::Reasoning(t) => Ev::Think(t),
            Ui::ToolStart {
                name,
                summary,
                args,
            } => Ev::ToolStart {
                name,
                summary,
                args,
            },
            Ui::ToolEnd {
                ok,
                preview,
                output,
                detail,
                ms,
            } => Ev::ToolEnd {
                ok,
                preview,
                output,
                detail,
                ms,
            },
            Ui::Info(t) => Ev::Info(t),
            Ui::Notice(t) => Ev::Notice(t),
            Ui::Retry { secs, attempt, of } => Ev::Retry { secs, attempt, of },
            Ui::Error(t) => Ev::Error(t),
            Ui::Show(t) => Ev::Show(t),
            Ui::Usage { hit, miss, output, model, context } => Ev::Usage { tokens: Some(context), hit, miss, output, model },
        };
        let _ = self.tx.send(ev);
    }

    fn last_wait(&self) -> Duration {
        self.waited
    }

    fn confirm(&mut self, what: &str) -> bool {
        self.answer(what, false) == Answer::Yes
    }

    fn confirm_always(&mut self, what: &str) -> Answer {
        self.answer(what, true)
    }

    fn run_attached(&mut self, command: &str) -> Option<i32> {
        attach(|| std::process::Command::new("sh").arg("-c").arg(command).status())
    }

    fn ask(&mut self, question: &str, options: &[String]) -> Option<String> {
        let plain: Vec<(String, String)> = options.iter().map(|o| (o.clone(), String::new())).collect();
        self.ask_choices(question, &plain, false)
    }

    fn can_foreground(&self) -> bool {
        true
    }

    fn ask_choices(&mut self, question: &str, options: &[(String, String)], multiple: bool) -> Option<String> {
        self.ask_selected(question, options, multiple).map(|labels| labels.join(", "))
    }

    fn ask_many(&mut self, questions: &[crate::agent::AskQuestion]) -> Option<Vec<Vec<String>>> {
        questions.iter().enumerate().map(|(i, q)| {
            let title = if q.header.is_empty() {
                format!("{}/{} · {}", i + 1, questions.len(), q.question)
            } else {
                format!("{}/{} · {}\n{}", i + 1, questions.len(), q.header, q.question)
            };
            self.ask_selected(&title, &q.options, q.multiple)
        }).collect()
    }
}

impl WorkerHooks {
    fn ask_selected(&mut self, question: &str, options: &[(String, String)], multiple: bool) -> Option<Vec<String>> {
        let (tx, rx) = channel();
        if self
            .tx
            .send(Ev::Question {
                q: question.to_string(),
                opts: options.iter().map(|(l, _)| l.clone()).collect(),
                descs: options.iter().map(|(_, d)| d.clone()).collect(),
                multiple,
                reply: tx,
            })
            .is_err()
        {
            return None;
        }
        // A question waits until answered, as a confirmation does.
        rx.recv().ok().flatten()
    }
}

impl WorkerHooks {
    fn answer(&mut self, what: &str, always: bool) -> Answer {
        self.waited = Duration::ZERO;
        let opened = Instant::now();
        let (tx, rx) = channel();
        if self
            .tx
            .send(Ev::Confirm {
                what: what.to_string(),
                reply: tx,
                always,
            })
            .is_err()
        {
            return Answer::No;
        }
        // The deadline is the UI's: it counts only while the prompt is in view.
        let answered = rx.recv().unwrap_or(Answer::No);
        self.waited = opened.elapsed();
        answered
    }
}


struct Entry {
    role: Role,
    text: String,
    /// For a diff row, one mark per character of `text`: its syntax kind in
    /// the low bits and `CHANGED` for a word that differs from its pair.
    marks: Vec<u8>,
}

/// The mark bit for a word that differs between a removed and an added line.
const CHANGED: u8 = 0x80;

/// One drawn row: plain text, or styled spans from the markdown renderer.
enum Line {
    Text(String),
    /// A tool row's last summary line, with its duration for the right edge.
    Timed(String, String),
    Spans(Vec<crate::render::Span>),
    /// A diff row and its marks, one per character.
    Diff(String, Vec<u8>),
    /// A row already painted by the box function, drawn as it is.
    Boxed(String),
}

/// One entry's rows at `cols`, led by a blank row when `gap` opens a turn. A user message is drawn in
/// the shared box, without a prompt prefix.
fn entry_lines(entry: &Entry, cols: usize, markdown: bool, gap: bool, palette: &Palette, marked: bool) -> Vec<(Role, Line)> {
    if !entry.marks.is_empty() {
        return diff_rows(entry, cols);
    }
    let mut lines = Vec::new();
    if gap {
        lines.push((Role::User, Line::Text(String::new())));
    }
    if let Some(shown) = entry.text.strip_prefix(RAW) {
        // Info text lays itself out, as `/help` does, so it stays flush left.
        let indent = if entry.role == Role::Info { "" } else { "  " };
        for row in crate::render::raw_rows(shown, cols.saturating_sub(indent.len())) {
            let mut row = row;
            row.insert(0, crate::render::Span::styled(indent, crate::render::Style::default()));
            lines.push((entry.role, Line::Spans(row)));
        }
        return lines;
    }
    if entry.role == Role::Assistant {
        for row in crate::render::lines(&entry.text, cols, markdown) {
            lines.push((entry.role, Line::Spans(row)));
        }
        return lines;
    }
    // A user message: its text wrapped inside the prompt box's padding, in the text colour, with no prefix.
    if entry.role == Role::User {
        let text = crate::render::clean(&entry.text).replace('\t', "    ");
        // The message Ctrl+Up is on carries an accent bar in its padding column.
        let lead = if marked { format!("{}{}", palette.paint_slot(crate::theme::Slot::Accent, "▌"), " ".repeat(boxes::PAD - 1)) } else { boxes::indent() };
        let body: Vec<String> = wrap(&text, cols.saturating_sub(2 * boxes::PAD).max(1))
            .into_iter()
            .map(|part| format!("{lead}{}", palette.paint(Role::Assistant, &part)))
            .collect();
        lines.extend(boxes::draw_box(palette, &body, cols, false).into_iter().map(|row| (entry.role, Line::Boxed(row))));
        return lines;
    }
    // A finished tool row: wrap the summary, then set its duration
    // at the right edge of the last summary line, or under it.
    let mut timed: Option<String> = None;
    // Tool output and thinking never drive the terminal; TIME stays.
    let mut text: String = entry
        .text
        .split(TIME)
        .map(|part| crate::render::clean(part).replace('\t', "    "))
        .collect::<Vec<_>>()
        .join(&TIME.to_string());
    let mut head_rows = 0;
    if let Some(at) = text.find(TIME) {
        let end = text[at..].find('\n').map_or(text.len(), |n| at + n);
        timed = Some(text[at + TIME.len_utf8()..end].to_string());
        text.replace_range(at..end, "");
        // The summary may span lines, as a heredoc does.
        head_rows = wrap(&text[..at], cols.saturating_sub(2)).len();
    }
    for (i, part) in wrap(&text, cols.saturating_sub(2))
        .into_iter()
        .enumerate()
    {
        let prefix = if i == 0 {
            match entry.role {
                Role::Thinking => "~ ",
                _ => "",
            }
        } else if entry.role == Role::Info {
            // Info text lays itself out, as `/help` does.
            ""
        } else {
            "  "
        };
        let row = format!("{prefix}{part}");
        match &timed {
            Some(time) if i + 1 == head_rows => {
                if row.chars().count() + 2 + time.chars().count() <= cols {
                    lines.push((entry.role, Line::Timed(row, time.clone())));
                } else {
                    lines.push((entry.role, Line::Text(row)));
                    lines.push((entry.role, Line::Timed(String::new(), time.clone())));
                }
            }
            _ => lines.push((entry.role, Line::Text(row))),
        }
    }
    lines
}

/// A diff entry cut into rows by character, so the marks stay aligned.
/// Continuations start under the code, past the indent and the sign.
/// Diffs go side by side from this many columns; narrower stays inline.
const SIDE_BY_SIDE_COLS: usize = 120;

/// Width of a centred modal. Two-fifths of the screen on wide terminals, capped at
/// 72. Narrow terminals give the modal nearly the whole width, minus a 4-column margin.
fn modal_width(cols: usize, wanted: usize) -> usize {
    if cols < 60 {
        return cols.saturating_sub(4).max(40).min(cols);
    }
    // The 90% margin wins over the 72-column floor on terminals narrower than 80.
    let cap = (cols * 90 / 100).min(120);
    let floor = 72.min(cap);
    wanted.clamp(floor, cap)
}

/// Whether a diff is drawn side by side at this terminal width.
pub(crate) fn side_by_side(cols: usize) -> bool {
    cols >= SIDE_BY_SIDE_COLS
}

/// One cell of a side-by-side row: padded when short, cut with an ellipsis when long.
pub(crate) fn fit_cell(text: &str, width: usize) -> String {
    if text.chars().count() > width {
        let mut cut: String = text.chars().take(width.saturating_sub(1)).collect();
        cut.push('…');
        cut
    } else {
        format!("{text:<width$}")
    }
}

/// A side-by-side row for `cols` columns: old text, a divider, new text.
pub(crate) fn sbs_line(left: &str, right: &str, cols: usize) -> String {
    let left_w = cols.saturating_sub(3) / 2;
    let right_w = cols.saturating_sub(3 + left_w);
    format!("{} │ {}", fit_cell(left, left_w), fit_cell(right, right_w))
}

fn diff_rows(entry: &Entry, cols: usize) -> Vec<(Role, Line)> {
    let chars: Vec<char> = entry.text.chars().collect();
    let cols = cols.max(8);
    let mut rows = Vec::new();
    let mut at = 0;
    while at < chars.len() || rows.is_empty() {
        let lead = if at == 0 { 0 } else { 3 };
        let end = (at + cols - lead).min(chars.len());
        let text: String = " ".repeat(lead) + &chars[at..end].iter().collect::<String>();
        let mut marks = vec![0u8; lead];
        marks.extend((at..end).map(|i| entry.marks.get(i).copied().unwrap_or(0)));
        rows.push((entry.role, Line::Diff(text, marks)));
        at = end;
    }
    rows
}

/// Marks for diff lines: syntax kinds by extension, and the words that
/// differ in each removed line paired, by position, with an added line in
/// the run that follows it. One mark per character, the sign included.
fn diff_marks(lines: &[String], ext: &str) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = lines
        .iter()
        .map(|l| {
            let mut m = vec![0u8];
            m.extend(crate::syntax::kinds(ext, l.get(1..).unwrap_or("")));
            m.resize(l.chars().count().max(1), 0);
            m
        })
        .collect();
    let sign = |i: usize, c: char| lines.get(i).is_some_and(|l| l.starts_with(c));
    let mut i = 0;
    while i < lines.len() {
        let dels = (i..lines.len()).take_while(|&j| sign(j, '-')).count();
        let adds = (i + dels..lines.len()).take_while(|&j| sign(j, '+')).count();
        for k in 0..dels.min(adds) {
            let (a, b) = (i + k, i + dels + k);
            let (old, new) = (&lines[a][1..], &lines[b][1..]);
            // ponytail: O(n·m) on tokens; lines over 200 characters keep the plain tint.
            if old.chars().count() <= 200 && new.chars().count() <= 200 {
                let (gone, came) = changed_words(old, new);
                for c in gone {
                    out[a][c + 1] |= CHANGED;
                }
                for c in came {
                    out[b][c + 1] |= CHANGED;
                }
            }
        }
        i += (dels + adds).max(1);
    }
    out
}

/// The character positions of words in `old` and `new` outside their
/// longest common run of tokens: words, single punctuation, and spaces.
fn changed_words(old: &str, new: &str) -> (Vec<usize>, Vec<usize>) {
    fn tokens(s: &str) -> Vec<(usize, String)> {
        let mut out: Vec<(usize, String)> = Vec::new();
        for (i, c) in s.chars().enumerate() {
            let word = |c: char| c.is_alphanumeric() || c == '_';
            match out.last_mut() {
                Some((_, t)) if word(c) && t.chars().all(word) => t.push(c),
                Some((_, t)) if c == ' ' && t.chars().all(|x| x == ' ') => t.push(c),
                _ => out.push((i, c.to_string())),
            }
        }
        out
    }
    let (a, b) = (tokens(old), tokens(new));
    let mut dp = vec![vec![0u16; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            dp[i][j] = if a[i].1 == b[j].1 { dp[i + 1][j + 1] + 1 } else { dp[i + 1][j].max(dp[i][j + 1]) };
        }
    }
    let (mut i, mut j) = (0, 0);
    let (mut gone, mut came) = (Vec::new(), Vec::new());
    let spread = |t: &(usize, String), out: &mut Vec<usize>| {
        if !t.1.starts_with(' ') {
            out.extend(t.0..t.0 + t.1.chars().count());
        }
    };
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i].1 == b[j].1 {
            i += 1;
            j += 1;
        } else if j < b.len() && (i == a.len() || dp[i][j + 1] >= dp[i + 1][j]) {
            spread(&b[j], &mut came);
            j += 1;
        } else {
            spread(&a[i], &mut gone);
            i += 1;
        }
    }
    (gone, came)
}

/// The extension of the `path` in a tool call's arguments, lower case.
fn args_ext(args: &str) -> String {
    let path = serde_json::from_str::<serde_json::Value>(args)
        .ok()
        .and_then(|v| v.get("path").and_then(|p| p.as_str()).map(str::to_string))
        .unwrap_or_default();
    path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default()
}

/// Starts an entry whose text is shown output with its own colours.
const RAW: char = '\u{2}';

/// Separates a tool summary from its duration in the stored row text.
const TIME: char = '\u{1}';

/// The configured spinner, as an index into `SPINNERS`.
// ponytail: global so every free function can read it; one choice per process.
static SPIN: AtomicUsize = AtomicUsize::new(0);

fn spinner() -> (&'static str, &'static str) {
    crate::config::SPINNERS[SPIN.load(Ordering::Relaxed) % crate::config::SPINNERS.len()]
}

/// The frames of the configured spinner.
fn spinner_frames() -> &'static str {
    spinner().1
}

fn spinner_frame(tick: usize) -> char {
    let (name, frames) = spinner();
    let n = frames.chars().count();
    // A cheap scramble of the tick keeps `random` stable within a frame.
    let i = if name == "random" { ((tick as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as usize } else { tick };
    frames.chars().nth(i % n).unwrap_or(' ')
}

/// Put a spinner frame before the count of each working session's row, and
/// two spaces before the rest, so titles keep their width.
/// An editable text row for a form: `prefix`, the text, and a caret bar at byte
/// `caret` when the field is active. Returns the row and the caret's column.
fn text_row(prefix: &str, text: &str, caret: Option<usize>) -> (String, usize) {
    let Some(caret) = caret else {
        return (format!("{prefix}{text}"), prefix.chars().count());
    };
    let split = caret.min(text.len());
    let (before, after) = text.split_at(split);
    let col = prefix.chars().count() + before.chars().count();
    (format!("{prefix}{before}▏{after}"), col)
}

/// A select row for a form: `prefix` then the current choice between arrows.
fn select_row(prefix: &str, value: &str) -> String {
    format!("{prefix}‹ {value} ›")
}

/// The mark for one session, by priority: waiting for the user, running (the
/// spinner frame), failed, then a reply not yet viewed. `None` when idle.
fn state_mark(waiting: bool, streaming: bool, failed: bool, replied: bool, frame: char) -> Option<char> {
    if waiting {
        Some('?')
    } else if streaming {
        Some(frame)
    } else if failed {
        Some('!')
    } else if replied {
        Some('•')
    } else {
        None
    }
}

/// The text a turn sends: the queued skill instructions, each followed by a blank
/// line, then the message. The queue is emptied, so a skill goes with one message.
fn compose_turn(queue: &mut Vec<String>, text: &str) -> String {
    let mut out = String::new();
    for body in queue.drain(..) {
        out.push_str(&body);
        out.push_str("\n\n");
    }
    out.push_str(text);
    out
}

/// The instructions of an enabled skill, or the reason it cannot be loaded.
fn skill_body(skills: &[crate::store::Skill], disabled: &[String], name: &str) -> Result<String, String> {
    if disabled.iter().any(|d| d == name) {
        return Err(format!("skill {name} is switched off; turn it on with /skills"));
    }
    skills
        .iter()
        .find(|s| s.name == name)
        .map(|s| s.body.clone())
        .ok_or_else(|| format!("no skill called {name}; see /skills"))
}

/// How long a held chord key waits for its second key.
const CHORD_WAIT: Duration = Duration::from_millis(1500);

/// The config form of a key as the second key of a chord: `ctrl-x`, or a lower
/// case letter or digit.
fn key_token(key: &Key) -> Option<String> {
    match key {
        Key::Ctrl(c) if c.is_ascii_lowercase() => Some(format!("ctrl-{c}")),
        Key::Char(c) if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase().to_string()),
        _ => None,
    }
}

/// Whether some bound chord has `first` as its first key and a second key after it.
fn starts_chord(bindings: &[(String, String)], first: &str) -> bool {
    bindings.iter().any(|(c, _)| {
        c.strip_prefix(first).and_then(|rest| rest.strip_prefix('-')).is_some()
            && crate::config::parse_chord(c).is_ok_and(|keys| keys.len() == 2)
    })
}

/// The config form of a single key that can be bound: `ctrl-x` for Ctrl+X. A
/// printable key is not bound yet, because binding it would stop it being typed.
fn key_chord(key: &Key) -> Option<String> {
    match key {
        Key::Ctrl(c) if c.is_ascii_lowercase() => Some(format!("ctrl-{c}")),
        _ => None,
    }
}

/// One captured key in display form: `ctrl+x` for Ctrl+X, or a letter or digit
/// for a second key. A first key must be Ctrl.
fn capture_token(key: &Key, first: bool) -> Option<String> {
    match key {
        Key::Ctrl(c) if c.is_ascii_lowercase() => Some(format!("ctrl+{c}")),
        Key::Char(c) if !first && c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase().to_string()),
        _ => None,
    }
}

/// A chord as the user types it (`ctrl+x n`) in config form (`ctrl-x-n`): lower
/// case, with `+` and spaces between keys written as `-`.
fn normalize_chord(text: &str) -> String {
    text.trim()
        .to_ascii_lowercase()
        .split(|c: char| c == '+' || c == '-' || c.is_whitespace())
        .filter(|k| !k.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// A session's saved marks: `(waiting, unread)`. A session is waiting while a
/// question or permission is pending. Its reply is unread when it finished
/// out of view.
fn mark_flags(asking: bool, replied: bool, in_view: bool) -> (bool, bool) {
    (asking, replied && !in_view)
}

/// Whether a character is one of the marks a session row can start with.
fn is_mark(c: char) -> bool {
    matches!(c, '?' | '!' | '•') || spinner_frames().contains(c)
}

/// The description without a leading mark, so a repaint never stacks marks.
fn strip_mark(desc: &str) -> &str {
    let desc = desc.trim_start();
    let mut chars = desc.chars();
    match (chars.next(), chars.next()) {
        (Some(c), Some(' ')) if is_mark(c) => desc[c.len_utf8() + 1..].trim_start(),
        _ => desc,
    }
}

/// One session as a picker row: its title with two columns before it for the
/// state mark, and its directory as the description the highlight shows.
fn session_item(meta: &crate::store::Meta, now: u64) -> PickItem {
    let (title, _) = crate::store::session_row(meta, now);
    PickItem {
        label: format!("  {title}"),
        value: meta.id.clone(),
        actions: Vec::new(),
        desc: tilde(std::path::Path::new(&meta.cwd)),
    }
}

/// The current time in whole seconds since the Unix epoch.
fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Write each session row's state mark in front of its title. A session
/// without a mark keeps two spaces, so the titles line up. Headings take none.
/// A row's label always starts with those two columns.
fn mark_rows(items: &mut [PickItem], marks: &[(String, char)]) {
    for item in items.iter_mut().filter(|item| !is_heading(item)) {
        let plain: String = item.label.chars().skip(2).collect();
        item.label = match marks.iter().find(|(id, _)| *id == item.value) {
            Some((_, mark)) => format!("{mark} {plain}"),
            None => format!("  {plain}"),
        };
    }
}

/// The tool call on screen: one row, updated in place when it finishes.
struct ToolRow {
    index: usize,
    summary: String,
    args: String,
    preview: String,
    output: String,
    detail: String,
    detail_start: Option<usize>,
    detail_count: usize,
    finish: Finish,
    ms: u128,
    running: bool,
    expanded: bool,
    started: Instant,
}

fn preview_detail(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().take(12).map(str::to_string).collect();
    let total = text.lines().count();
    if total > 12 {
        lines.push(format!("… +{} lines (Ctrl+E)", total - 12));
    }
    lines
}

/// A result that only restates the step past tense, word for word after the verb.
fn echoes(summary: &str, preview: &str) -> bool {
    matches!((summary.split_once(' '), preview.split_once(' ')), (Some((_, a)), Some((_, b))) if a == b)
}

/// A call's arguments as a person reads them: `$ command` for a shell call,
/// then `key: value` lines, strings unquoted. The description is the row
/// itself, so it is left out. Anything but an object stays as it came.
fn readable_args(args: &str) -> Vec<String> {
    let Ok(serde_json::Value::Object(map)) = serde_json::from_str(args) else {
        return vec![args.to_string()];
    };
    let mut lines = Vec::new();
    if let Some(cmd) = map.get("command").and_then(|v| v.as_str()) {
        lines.push(format!("$ {cmd}"));
    }
    // The path says where; the rest follow in key order.
    if let Some(path) = map.get("path").and_then(|v| v.as_str()) {
        lines.push(format!("path: {path}"));
    }
    for (key, value) in &map {
        let shown = matches!(key.as_str(), "command" | "path") && value.is_string();
        if key == "description" || shown {
            continue;
        }
        match value.as_str() {
            Some(text) => lines.push(format!("{key}: {text}")),
            None => lines.push(format!("{key}: {value}")),
        }
    }
    lines
}

/// How a tool step ended, shared by both front-ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Finish {
    Done,
    /// A command ran and exited non-zero: a result, not a breakage.
    Exited,
    Declined,
    Failed,
}

impl Finish {
    /// Every command result starts `exit N`, so one reading serves both
    /// front-ends; every decline starts `refused: the user declined`.
    pub(crate) fn of(ok: bool, output: &str) -> Self {
        let code = output.lines().next().and_then(|l| l.strip_prefix("exit ")?.trim().parse::<i32>().ok());
        if ok {
            Self::Done
        } else if output.starts_with("refused: the user declined") {
            Self::Declined
        } else if code.is_some_and(|n| n > 0) {
            Self::Exited
        } else {
            Self::Failed
        }
    }

    pub(crate) fn mark(self) -> &'static str {
        match self {
            Self::Done => "✓",
            Self::Exited => "!",
            Self::Declined | Self::Failed => "✗",
        }
    }

    pub(crate) fn role(self) -> Role {
        match self {
            Self::Done | Self::Exited => Role::Tool,
            Self::Declined => Role::Context,
            Self::Failed => Role::Error,
        }
    }
}

fn tool_row_text(row: &ToolRow, level: Verbosity) -> String {
    let mark = row.finish.mark();
    let ok = row.finish == Finish::Done;
    // At medium a success says what came back, on the same line.
    let result = match level {
        // `edit x (1 change)` → `edited x (1 change)` says it twice.
        Verbosity::Medium if ok && !row.preview.is_empty() && !row.expanded && !echoes(&row.summary, &row.preview) => {
            format!(" → {}", row.preview)
        }
        _ => String::new(),
    };
    let mut text = format!("{mark} {}{result}{TIME}{}", row.summary, duration(row.ms));
    if row.expanded || level == Verbosity::High {
        // Capped like the output, so a `write` row is not the whole file.
        let args = readable_args(&row.args).join("\n");
        let total = args.lines().count();
        for line in args.lines().take(20) {
            text.push_str("\n  ");
            text.push_str(line);
        }
        if total > 20 {
            text.push_str(&format!("\n  … +{} lines", total - 20));
        }
        if !row.output.is_empty() {
            text.push_str("\n  ");
            text.push_str(&row.output.lines().take(20).collect::<Vec<_>>().join("\n  "));
        }
    } else if row.finish == Finish::Declined {
        // The model reads why; the user knows, so one word is enough.
        text.push_str("\ndeclined");
    } else if row.finish == Finish::Exited {
        // Errors come last, so the tail says more than the head.
        let mut lines = row.output.lines();
        let code = lines.next().unwrap_or("");
        let body: Vec<&str> = lines.filter(|l| !l.trim().is_empty()).collect();
        let hidden = body.len().saturating_sub(3);
        text.push('\n');
        text.push_str(code);
        if hidden > 0 {
            text.push_str(&format!(" · {hidden} more above (Ctrl+E)"));
        }
        for line in &body[hidden..] {
            text.push('\n');
            text.push_str(line);
        }
    } else if !row.preview.is_empty() && !ok {
        text.push('\n');
        text.push_str(&row.preview);
    }
    text
}


pub struct App {
    cfg: Config,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    cols: std::sync::Arc<std::sync::atomic::AtomicU16>,
    palette: Palette,
    entries: Vec<Entry>,
    input: String,
    cursor: usize,
    /// Where a Shift move began; the selection runs from here to the caret.
    anchor: Option<usize>,
    /// The open question's option descriptions, whether it takes several
    /// picks, and which are marked.
    ask_descs: Vec<String>,
    ask_multiple: bool,
    ask_marked: Vec<bool>,
    /// The caret in a typed answer to the open question.
    ask_caret: usize,
    /// Messages waiting for the running turn to end, oldest first.
    queued: Vec<String>,
    /// The session's to-do list, as the worker last saved it.
    todos: Vec<crate::store::Todo>,
    next_todo: u64,
    /// The queued message open in the composer, while one is.
    queue_at: Option<usize>,
    /// The stored title: set by `/rename`, or cut from the first message.
    title: String,
    /// Where the caret sits in the provider form's active field, in bytes.
    form_caret: usize,
    /// The last turn ended with an error, until the next one finishes.
    failed: bool,
    /// The turn ended while a queued message was open; send on close.
    queue_due: bool,
    /// Shared with the session: messages that join the running turn, and
    /// the flag that holds it while a queued message is edited.
    steer: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    hold: std::sync::Arc<std::sync::atomic::AtomicBool>,
    history: Vec<String>,
    hist_pos: Option<usize>,
    follow: bool,
    top: usize,
    body_rows: usize,
    max_top: usize,
    /// The provider-has-no-effort note was shown this run.
    effort_noted: bool,
    /// The title last written to the terminal, so an unchanged frame writes none.
    term_title: String,
    unseen: usize,
    pending: Option<Pending>,
    /// The theme active when the theme picker opened, while it previews.
    preview_from: Option<&'static crate::theme::Theme>,
    /// Where managed provider profiles are written.
    config_path: std::path::PathBuf,
    /// Where recently chosen models are remembered.
    models_path: std::path::PathBuf,
    /// The first key of a chord, held until a second key arrives or the wait ends.
    chord_first: Option<(String, Key, Instant)>,
    /// Keys captured by a bare `/bind`, in display form (`ctrl+x`, `n`), until Enter or Esc.
    capturing: Option<Vec<String>>,
    /// An `/edit` or `/editor` waiting on the user's yes: GUI or not, the argument
    /// list, and a file to create first when the target is missing.
    confirm_open: Option<(bool, Vec<String>, Option<std::path::PathBuf>)>,
    /// The sent message whose actions are open, by its entry index.
    message_at: Option<usize>,
    /// The sent message Ctrl+Up or Ctrl+Down is on, by its entry index.
    prompt_nav: Option<usize>,
    /// The child agents running now, as the Background list shows them.
    children_run: Vec<ChildRow>,
    /// The background jobs running now.
    job_rows: Vec<JobRow>,
    /// Whether the open viewer came from the Background list, so Escape returns to it.
    bg_back: bool,
    /// Sends a side question's answer back, from its own thread.
    side_tx: Option<Sender<Ev>>,
    /// The session's history as of its last change: the context a side question carries.
    context: Vec<crate::api::Message>,
    /// The provider's models, catalog first and then whatever it reported.
    available_models: Vec<String>,
    /// Messages parked for this session, never persisted.
    bell_pending: bool,
    status: Status,
    verbosity: Verbosity,
    root: std::path::PathBuf,
    agent: String,
    /// The agent Tab chose during a turn, applied when it ends.
    agent_next: Option<String>,
    /// Agent profiles as name and description.
    agents: Vec<(String, String)>,
    /// Each loaded agent's colour name, as name and `store::COLOURS` entry.
    agent_colours: Vec<(String, String)>,
    sessions_dir: std::path::PathBuf,
    last_redraw: Instant,
    /// The rows last written, the size they were written at, and whether an
    /// overlay was drawn over them.
    shown: Vec<String>,
    shown_size: (usize, usize),
    shown_overlay: bool,
    last_size: (usize, usize),
    dirty: bool,
    quit: bool,
    /// When the first Ctrl+D asked for a second press to quit a running turn.
    quit_d_armed: Option<Instant>,
    spinner: usize,
    /// Rendered rows per entry, keyed by a hash of what shapes them.
    drawn: Vec<(u64, Vec<(Role, Line)>)>,
    /// What a click on the last frame lands on: row, first and last column
    /// (1-based, inclusive), and the target.
    targets: Vec<(usize, usize, usize, Target)>,
    /// `[a] always` was clicked once; a second click on it applies.
    armed: bool,
    /// Command shapes allowed here, with whether each is saved for good.
    allows: Vec<(String, bool)>,
    /// Shapes a confirmation was shown for, with whether they were allowed.
    recent: Vec<(String, bool)>,
    /// First run: a missing key is being entered, so Esc quits.
    onboard: bool,
    /// The latest copy, pasted by Ctrl+V.
    clip: String,
    /// The command that prints a clipboard image, if this session has one.
    paste_cmd: Option<String>,
    /// The "cannot paste images here" note has been shown.
    paste_noted: bool,
    /// An OSC 52 sequence for the terminal clipboard, written after the next frame.
    osc52: Option<String>,
    /// Ctrl+G handed the mouse to the terminal until the next key.
    released: bool,
    /// A drag selection: where the press began and where the pointer is.
    drag: Option<(u16, u16, u16, u16)>,
    /// Mouse reporting to switch on or off with the next frame.
    mouse_seq: Option<&'static str>,
    /// Where the shown toast was drawn last frame: row, first and last column, 1-based.
    toast_rect: Option<(usize, usize, usize)>,
    /// The newest tool row; `done` holds the latest turn's earlier ones.
    tool: Option<ToolRow>,
    done: Vec<ToolRow>,
    /// The worker for the session in view; `None` in tests.
    worker: Option<Worker>,
    /// When the session in view last did anything, to pick one to close.
    touched: Instant,
    /// The session in view finished a turn while out of view.
    replied: bool,
    /// When this session started waiting on the user; orders the queue.
    since: Instant,
    /// Every live session in order; the one in view is `None` at `at`.
    panes: Vec<Option<Pane>>,
    at: usize,
    /// Builds a further live session; `None` keeps `/new` in one session.
    fresh: Option<Fresh>,
}

/// Builds a session for a working directory, for another live session.
pub type Fresh = Box<dyn Fn(&std::path::Path) -> Session>;

/// The most live sessions at once; the Pi Zero has 512 MB.
const MAX_PANES: usize = 4;

/// A live session out of view: the fields `App` holds for the one in view.
struct Pane {
    cfg: Config,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    entries: Vec<Entry>,
    input: String,
    cursor: usize,
    /// Where a Shift move began; the selection runs from here to the caret.
    anchor: Option<usize>,
    /// The open question's option descriptions, whether it takes several
    /// picks, and which are marked.
    ask_descs: Vec<String>,
    ask_multiple: bool,
    ask_marked: Vec<bool>,
    ask_caret: usize,
    /// Messages waiting for the running turn to end, oldest first.
    queued: Vec<String>,
    /// The session's to-do list, as the worker last saved it.
    todos: Vec<crate::store::Todo>,
    next_todo: u64,
    /// The queued message open in the composer, while one is.
    queue_at: Option<usize>,
    /// The stored title: set by `/rename`, or cut from the first message.
    title: String,
    /// The last turn ended with an error, until the next one finishes.
    failed: bool,
    /// The turn ended while a queued message was open; send on close.
    queue_due: bool,
    /// Shared with the session: messages that join the running turn, and
    /// the flag that holds it while a queued message is edited.
    steer: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    hold: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// The sent message Ctrl+Up / Ctrl+Down is on, as a transcript index.
    prompt_nav: Option<usize>,
    hist_pos: Option<usize>,
    follow: bool,
    top: usize,
    max_top: usize,
    unseen: usize,
    pending: Option<Pending>,
    bell_pending: bool,
    status: Status,
    tool: Option<ToolRow>,
    done: Vec<ToolRow>,
    root: std::path::PathBuf,
    agent: String,
    /// The agent Tab chose during a turn, applied when it ends.
    agent_next: Option<String>,
    worker: Option<Worker>,
    touched: Instant,
    replied: bool,
    since: Instant,
    allows: Vec<(String, bool)>,
    recent: Vec<(String, bool)>,
}

impl Pane {
    fn new(session: &Session, worker: Option<Worker>) -> Self {
        let (session_steer, session_hold) = (session.steer.clone(), session.hold.clone());
        let allows = session.cfg.always_allows().into_iter().map(|s| (s, true)).collect();
        Self {
            cfg: session.cfg.clone(),
            cancel: session.cancel.clone(),
            entries: Vec::new(),
            input: String::new(),
            cursor: 0,
            anchor: None,
            ask_descs: Vec::new(),
            ask_multiple: false,
            ask_marked: Vec::new(),
            ask_caret: 0,
            queued: Vec::new(),
            todos: Vec::new(),
            next_todo: 1,
            queue_at: None,
            title: session.log.as_ref().map(|log| log.meta().title).unwrap_or_default(),
            failed: false,
            queue_due: false,
            steer: session_steer.clone(),
            hold: session_hold.clone(),
            prompt_nav: None,
            hist_pos: None,
            follow: true,
            top: 0,
            max_top: 0,
            unseen: 0,
            pending: None,
            bell_pending: false,
            status: Status::default(),
            tool: None,
            done: Vec::new(),
            root: session.tools.root.clone(),
            agent: session.agent.name.clone(),
            agent_next: None,
            worker,
            touched: Instant::now(),
            replied: false,
            since: Instant::now(),
            allows,
            recent: Vec::new(),
        }
    }

    fn idle(&self) -> bool {
        !self.status.streaming && self.pending.is_none()
    }

    /// Waiting on the user: a reply not yet seen, or an open prompt.
    fn waits(&self) -> bool {
        self.replied || matches!(self.pending, Some(Pending::Confirm { .. } | Pending::Question { .. }))
    }
}

enum Pending {
    Pick(Picker),
    Confirm {
        what: String,
        reply: Sender<Answer>,
        /// Whether `a` (always) is offered.
        always: bool,
    },
    Prompt {
        label: String,
        value: String,
        rename_id: String,
    },
    RenameCurrent {
        value: String,
    },
    ProviderForm {
        name: String,
        fields: Vec<(String, String)>,
        at: usize,
    },
    /// One text or number setting, typed in the settings modal. `error` holds the
    /// reason the config refused the last value.
    SettingField {
        key: String,
        value: String,
        error: String,
    },
    /// `/goal <text>` while a goal runs: replace it only after a yes.
    GoalReplace {
        text: String,
    },
    /// A typed command shape for an `allow` line.
    AllowRule {
        value: String,
    },
    /// A first-run key: masked while typed, then checked before it is saved.
    KeyEntry {
        provider: String,
        var: String,
        value: String,
        /// A check result or error, shown beside the field.
        status: String,
    },
    ConfirmDelete {
        id: String,
        title: String,
        /// The session list, drawn behind the question and reopened after.
        picker: Box<Picker>,
    },
    Question {
        q: String,
        opts: Vec<String>,
        reply: Sender<Option<Vec<String>>>,
        mode: AskMode,
        typed: String,
    },
}

enum AskMode {
    Choose,
    Custom,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum PickKind {
    /// `/todo`: the session's to-do items; Enter shows the chosen one.
    Todo,
    Agent,
    Session,
    Verbosity,
    Dir,
    Image,
    Editor,
    Command,
    Model,
    Theme,
    Provider,
    Mode,
    Keys,
    /// The `/settings` form: each row steps its own value.
    Settings,
    /// The models offered for a provider's model field.
    ProviderModel,
    /// `/skills`: each skill on or off; a choice flips it and saves the config.
    Skill,
    /// `/edit` or `/editor` on a target outside the session, or missing: "No" first.
    Confirm,
    /// The `@` menu: skills, then files and folders under the session root.
    Mention,
    /// `/effort` with its argument: the effort levels, each chosen as a command.
    Effort,
    /// `/change` with its argument: the OpenSpec change folders, each chosen as a command.
    Change,
    /// `/skill` with its argument: the skills, each queued as a command.
    SkillName,
    /// A scrollable viewer of lines, for `/help` and a long `/diff`: Enter and Esc close it.
    Help,
    /// The actions of a sent message: Jump, Revert, Copy, and Fork.
    Message,
    /// `/background`: the running child agents and jobs, each row drilling into its transcript or log.
    Background,
    /// The confirmation of Revert: No first, then Yes.
    Revert,
}

#[derive(Clone)]
struct PickItem {
    label: String,
    value: String,
    /// A one-line description drawn in the right column.
    desc: String,
    /// Ctrl-key actions for this row, shown in the footer bar and run with
    /// the Ctrl letter; letters always type into the filter.
    actions: Vec<(char, &'static str)>,
}

/// The value prefix of a day heading row in the session picker. Headings are
/// drawn in the window but the highlight never rests on them.
const HEADING: &str = "::day";

/// Whether an item is a day heading rather than a row that can be chosen.
fn is_heading(item: &PickItem) -> bool {
    item.value.starts_with(HEADING)
}

/// The session picker's title. The title row draws it as the `search sessions`
/// prompt, so the name stays `sessions` for the rest of the code.
const SESSION_TITLE: &str = "sessions";

/// The session picker's row actions, in footer order: the first sits at the left.
/// `new` is not listed: Ctrl+N still starts a session from the picker, but the
/// footer keeps three actions, as the sessions modal layout asks.
const SESSION_ACTIONS: &[(char, &'static str)] = &[('a', "current directory"), ('x', "delete"), ('r', "rename")];

/// The one picker: a title, a filter, a scrolling list, and a selection.
struct Picker {
    /// The provider form to return to when this picker closes, as
    /// `(name, fields, at)`. Set only by the model picker of a provider form.
    form: Option<Box<(String, Vec<(String, String)>, usize)>>,
    title: String,
    filter: String,
    items: Vec<PickItem>,
    index: usize,
    offset: usize,
    /// Item rows the box shows, set from the terminal height on each frame.
    window: usize,
    kind: PickKind,
    /// Text before the filter that the composer should show, when typed
    /// characters belong to a command line.
    prefix: Option<String>,
    current: std::path::PathBuf,
    root: std::path::PathBuf,
    /// Row actions for the whole picker, shown in its footer bar. Empty means
    /// the highlighted row's own actions are shown.
    shared: Vec<(char, &'static str)>,
    /// Ctrl+A is on: the session list shows only this directory's sessions.
    here: bool,
    /// Each session row's change name, as `(session id, change)`. Only rows with
    /// a change name appear here; the row draws it muted at its right edge.
    tags: Vec<(String, String)>,
    /// The byte index of the `@` that opened an `@` menu in the draft.
    at: Option<usize>,
    /// The skill rows an `@` menu lists first, shown at the session root only.
    skills: Vec<PickItem>,
}

/// Recently chosen models, newest first.
fn load_models(path: &std::path::Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .take(8)
        .map(str::to_string)
        .collect()
}

/// Move a model to the front of the recents file.
fn record_model(path: &std::path::Path, name: &str) {
    let mut names: Vec<String> = load_models(path)
        .into_iter()
        .filter(|old| old != name)
        .collect();
    names.insert(0, name.to_string());
    names.truncate(8);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, names.join("\n"));
}

/// The favourite models, one `provider::model` value per line, in file order.
fn load_favourites(path: &std::path::Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

/// Add a favourite, or remove it when it is already one. Returns true when
/// the value is a favourite afterwards.
fn toggle_favourite(path: &std::path::Path, value: &str) -> std::io::Result<bool> {
    let mut values = load_favourites(path);
    let now = match values.iter().position(|v| v == value) {
        Some(at) => {
            values.remove(at);
            false
        }
        None => {
            values.push(value.to_string());
            true
        }
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, values.join("\n"))?;
    Ok(now)
}

/// The rows of the `/settings` form: config key and label.
const SETTING_ROWS: &[(&str, &str)] = &[
    ("permissions", "start mode"),
    ("thinking", "thinking"),
    ("effort", "effort"),
    ("verbosity", "verbosity"),
    ("mouse", "mouse"),
    ("suggest", "suggestions"),
    ("diffs", "diffs"),
    ("auto_next", "next waiting session"),
    ("spinner", "spinner"),
    ("allow_sudo", "allow sudo"),
    ("color", "colour"),
    ("links", "links"),
    ("title_summary", "title summary"),
    ("api_key", "API key"),
    ("model", "model"),
    ("base_url", "base URL"),
    ("context_window", "context window"),
    ("max_tokens", "max tokens"),
    ("max_steps", "max steps"),
    ("goal_rounds", "goal rounds"),
    ("compact_at", "compact at"),
    ("prune_at", "prune at"),
    ("skills_dir", "skills folder"),
];

/// The stream dialects a provider form offers, in the order they step.
const DIALECTS: &[&str] = &["deepseek", "openai", "anthropic", "gemini", "ollama", "custom"];

/// The row of the model picker that types a name instead of choosing one.
const TYPE_ANOTHER: &str = "::type-another";

/// Settings a row edits in a one-field form rather than stepping.
fn is_text_setting(key: &str) -> bool {
    matches!(
        key,
        "model" | "base_url" | "context_window" | "max_tokens" | "max_steps" | "goal_rounds" | "compact_at" | "prune_at" | "skills_dir"
    )
}

/// Every slash command as a picker row.
/// The slash command rows. A command with a binding shows its key or chord after
/// its description, as typed (`ctrl+x n`).
fn command_items(bindings: &[(String, String)]) -> Vec<PickItem> {
    COMMANDS
        .iter()
        .map(|(name, desc, _)| {
            let keys: Vec<String> = bindings
                .iter()
                .filter(|(_, command)| command == name)
                .filter_map(|(chord, _)| crate::config::parse_chord(chord).ok())
                .map(|keys| keys.join(" "))
                .collect();
            let desc = if keys.is_empty() { desc.to_string() } else { format!("{desc} · {}", keys.join(", ")) };
            PickItem { label: name.to_string(), value: name.to_string(), desc, actions: Vec::new() }
        })
        .collect()
}

/// One list row: mark, label, and an aligned description when the picker has
/// any.
/// The right column of a picker row, led by `current` for the active entry.
/// Hand the terminal to a foreground child, then take it back. `launch` runs the
/// child; the caller decides whether it is a shell or an argument list.
fn attach(launch: impl FnOnce() -> std::io::Result<std::process::ExitStatus>) -> Option<i32> {
    // Stop the key reader before the command takes the terminal.
    ATTACHED.store(true, std::sync::atomic::Ordering::SeqCst);
    let asked = Instant::now();
    while !PARKED.load(std::sync::atomic::Ordering::SeqCst) && asked.elapsed() < Duration::from_millis(500) {
        std::thread::sleep(Duration::from_millis(5));
    }
    // The child gets the mouse back, and imp takes it again after.
    print!("{MOUSE_OFF}\x1b[?2004l\x1b[?25h\x1b[?1049l");
    std::io::stdout().flush().ok();
    let saved = SAVED.lock().ok().and_then(|slot| *slot);
    if let Some(saved) = saved {
        unsafe {
            tcsetattr(0, TCSANOW, &saved);
        }
    }
    let status = launch();
    if let Some(saved) = saved {
        unsafe {
            tcsetattr(0, TCSANOW, &raw_of(saved));
        }
    }
    print!("{}", enter_sequence(MOUSE.load(Ordering::Relaxed)).replace("\x1b[>1u", ""));
    std::io::stdout().flush().ok();
    ATTACHED.store(false, std::sync::atomic::Ordering::SeqCst);
    Some(status.ok().and_then(|s| s.code()).unwrap_or(-1))
}

/// Whether an editor target may open: it must exist, and lie inside the session
/// directory. Refused otherwise, rather than asked, for now.
pub(crate) fn check_target(root: &std::path::Path, target: &str) -> Result<(), String> {
    let Ok(path) = root.join(target).canonicalize() else {
        return Err(format!("{target} does not exist"));
    };
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    if path.starts_with(&root) {
        Ok(())
    } else {
        Err(format!("{target} is outside the session directory"))
    }
}

/// Run an argument list in the foreground, without a shell: the first entry is
/// the program, the rest its arguments.
fn attach_argv(argv: &[String]) -> Option<i32> {
    let (program, args) = argv.split_first()?;
    attach(|| std::process::Command::new(program).args(args).status())
}

/// The argument list for `/edit` (terminal) or `/editor` (GUI): the configured
/// editor, else the environment's, else for `/editor` the OS opener. The target is
/// one argument; nothing goes through a shell.
pub(crate) fn editor_argv_for(
    cfg: &crate::config::Config,
    lookup: impl Fn(&str) -> Option<String>,
    gui: bool,
    target: &str,
) -> Result<Vec<String>, String> {
    let argv = match cfg.editor_argv(&lookup, gui) {
        Some(argv) => argv,
        None if gui => vec![if cfg!(target_os = "macos") { "open" } else { "xdg-open" }.to_string()],
        None => return Err("no editor set: set editor in the config or $EDITOR".into()),
    };
    Ok(crate::config::editor_launch(argv, target))
}

fn mark_current(current: bool, about: &str) -> String {
    match (current, about.is_empty()) {
        (true, true) => "current".into(),
        (true, false) => format!("current · {about}"),
        (false, _) => about.to_string(),
    }
}

/// One list row as drawn lines: mark, label, and an aligned description when
/// the picker has any, cut with `…` when it does not fit. A row is always one line.
fn picker_row(picker: &Picker, at: usize, index: usize, inner: usize) -> Vec<String> {
    let item = &picker.items[index];
    let Some(tag) = session_tag(picker, item) else {
        return picker_row_text(picker, at, index, inner);
    };
    let tag_w = tag.chars().count();
    // The name is dropped first: a row keeps its whole label or loses the name.
    let label_w = 3 + shown_label(picker, item).chars().count() + 2;
    if label_w + tag_w + 2 > inner {
        return picker_row_text(picker, at, index, inner);
    }
    let room = inner - tag_w - 2;
    let text = picker_row_text(picker, at, index, room).remove(0);
    let base = fit(&text, room);
    let pad = room.saturating_sub(base.chars().count());
    vec![format!("{base}{}  {tag}", " ".repeat(pad))]
}

/// The character positions in a painted-free row `plain` of the letters that `query` matches in `label`: the
/// first case-insensitive occurrence of the query in the label, found where the label sits in the row.
fn match_marks(plain: &str, label: &str, query: &str) -> Vec<usize> {
    let row: Vec<char> = plain.chars().collect();
    let lab: Vec<char> = label.chars().collect();
    let q: Vec<char> = query.chars().map(|c| c.to_ascii_lowercase()).collect();
    if lab.is_empty() || q.is_empty() || lab.len() > row.len() {
        return Vec::new();
    }
    let at_label = (0..=row.len() - lab.len()).find(|&i| row[i..i + lab.len()] == lab[..]);
    let Some(start) = at_label else { return Vec::new() };
    let lower: Vec<char> = lab.iter().map(|c| c.to_ascii_lowercase()).collect();
    let Some(from) = (0..=lower.len().saturating_sub(q.len())).find(|&i| lower[i..].starts_with(&q[..])) else {
        return Vec::new();
    };
    (from..from + q.len()).map(|i| start + i).collect()
}

/// A session row's change name, when the row has one. Headings never do.
fn session_tag(picker: &Picker, item: &PickItem) -> Option<String> {
    if picker.kind != PickKind::Session || is_heading(item) {
        return None;
    }
    picker.tags.iter().find(|(id, _)| *id == item.value).map(|(_, change)| change.clone())
}

/// The refusal for `/change <name>`: `None` when `name` is one of the project's
/// change folders, otherwise the reply that lists the names it could take.
fn unknown_change(name: &str, names: &[String]) -> Option<String> {
    if names.iter().any(|n| n == name) {
        return None;
    }
    let listed = if names.is_empty() { "none".to_string() } else { names.join(", ") };
    Some(format!("no change named {name}; changes here: {listed}"))
}

/// Each session's change name as `(id, change)`, for the sessions that name one.
fn change_tags(metas: &[crate::store::Meta]) -> Vec<(String, String)> {
    metas
        .iter()
        .filter_map(|m| m.change.as_ref().filter(|c| !c.trim().is_empty()).map(|c| (m.id.clone(), c.clone())))
        .collect()
}

/// The text of one picker row, without any change name at its right edge.
fn picker_row_text(picker: &Picker, at: usize, index: usize, inner: usize) -> Vec<String> {
    let item = &picker.items[index];
    if is_heading(item) {
        // A day heading is one plain row; the highlight never reaches it.
        return vec![fit(&format!(" {}", item.label), inner)];
    }
    // The command and `@` menus start each name one column in, with no gutter.
    // They have no side line or bar, so the text keeps a blank in that column. Other pickers keep a three-column
    // gutter: a blank where a marker would be, then the `■` on the current
    // entry, then a space. The highlighted row is marked by its select
    // background alone, in every picker.
    let bare = matches!(picker.kind, PickKind::Command | PickKind::Mention | PickKind::Editor);
    let accent = if at == picker.index && bare { ">" } else { " " };
    // The provider picker has no current entry, so its rows never get the `■`.
    let square = if picker.kind != PickKind::Provider && item.desc.starts_with("current") { "■" } else { " " };
    let marker = if bare { accent.to_string() } else { format!("{accent}{square} ") };
    let Some(start) = desc_column(picker, inner) else {
        return vec![format!("{marker}{}", shown_label(picker, item))];
    };
    // A bare row gives the two columns it saved to its name, so the description
    // column stays where it was.
    let left = if bare { start - 3 } else { start - 5 };
    let whole = is_mention_skill(picker, item);
    let mut label = shown_label(picker, item);
    let mut desc = item.desc.clone();
    if picker.kind == PickKind::Session {
        // Only the highlighted session shows its directory, cut from the left.
        desc = if at == picker.index { tail(&desc, inner.saturating_sub(start)) } else { String::new() };
    }
    // A skill's name is never cut: its column always fits it (see `desc_column`).
    if picker.kind != PickKind::Command && !whole {
        label = fit(&label, left);
    }
    // No row wraps: a description that does not fit is cut with `…`.
    vec![fit(&format!("{marker}{label:<left$}  {desc}"), inner)]
}

/// A provider row's state, from its description: switched off is struck
/// through, and unconfigured is dimmed. Other rows keep their plain text.
fn styled_state(desc: &str, row: String) -> String {
    let code = if desc.ends_with("· off") {
        "9"
    } else if desc.ends_with("· no key") {
        "2"
    } else {
        return row;
    };
    // A reset inside the row also ends the state, so the state opens again after each one.
    format!("\x1b[{code}m{}\x1b[0m", row.replace("\x1b[0m", &format!("\x1b[0m\x1b[{code}m")))
}

/// The column a picker's descriptions start at, or `None` when it has none.
fn desc_column(picker: &Picker, inner: usize) -> Option<usize> {
    if !picker.items.iter().any(|item| !item.desc.is_empty()) {
        return None;
    }
    let longest = picker.items.iter().map(|item| item.label.chars().count()).max().unwrap_or(0);
    // Names are identifiers: the label column fits the longest one, and the
    // description gives way instead.
    let names = matches!(picker.kind, PickKind::Provider | PickKind::Model | PickKind::Agent | PickKind::Theme | PickKind::Mode);
    let mut left = if names { longest + 2 } else { longest.max(10) + 2 };
    if !names && !matches!(picker.kind, PickKind::Command | PickKind::Keys) {
        // The right column stays whole, one space off the wall; the
        // label gives way.
        let mut wide = picker.items.iter().map(|i| i.desc.chars().count()).max().unwrap_or(0);
        if picker.kind == PickKind::Session {
            // A session's directory is cut from the left past half the box.
            wide = wide.min(inner / 2);
        }
        left = left.min(inner.saturating_sub(3 + 2 + wide + 1)).max(4);
    }
    if picker.kind == PickKind::Keys {
        // The keys are cut before their meaning: the key column takes at most
        // two fifths of the box, so the description keeps its room when narrow.
        left = left.min((inner * 2 / 5).max(8));
    }
    if picker.kind == PickKind::Mention {
        // Skill names are whole: the label column fits the longest `@name`,
        // and the description gives way instead.
        let longest_skill = picker.items.iter().filter(|i| is_mention_skill(picker, i)).map(|i| shown_label(picker, i).chars().count()).max().unwrap_or(0);
        left = left.max(longest_skill + 2);
    }
    Some(3 + left + 2)
}

/// Whether a row is a skill in the `@` menu.
fn is_mention_skill(picker: &Picker, item: &PickItem) -> bool {
    picker.kind == PickKind::Mention && item.value.starts_with(SKILL_PREFIX)
}

/// The text a row draws as its label: a skill in the `@` menu reads `@name`.
/// The item keeps the bare name, so filtering and sorting are unchanged.
fn shown_label(picker: &Picker, item: &PickItem) -> String {
    if is_mention_skill(picker, item) { format!("@{}", item.label) } else { item.label.clone() }
}

/// The visible list as drawn lines, each with its item index and highlight.
fn picker_lines(picker: &Picker, matches: &[usize], visible: usize, inner: usize) -> Vec<(String, usize, bool)> {
    picker_lines_from(picker, picker.offset, matches, visible, inner)
}

/// `picker_lines` from the match at `top`, for a caller that scrolls its own window.
fn picker_lines_from(picker: &Picker, top: usize, matches: &[usize], visible: usize, inner: usize) -> Vec<(String, usize, bool)> {
    if matches.is_empty() {
        // A title filter that finds nothing can still search what the sessions said.
        let text = if picker.kind == PickKind::Session && !picker.title.starts_with("search") && !picker.filter.trim().is_empty() {
            "  no titles match · Enter searches text"
        } else {
            "  no matches"
        };
        return vec![(text.into(), 0, false)];
    }
    // Items are added while they fit in `visible`, the box's item rows.
    let mut out = Vec::new();
    let mut at = top;
    while out.len() < visible {
        let Some(&index) = matches.get(at) else { break };
        let selected = at == picker.index;
        let lines = picker_row(picker, at, index, inner);
        if out.len() + lines.len() > visible {
            break;
        }
        for line in lines {
            out.push((line, at, selected));
        }
        at += 1;
    }
    out
}

/// A first-run check's verdict.
#[derive(Debug, PartialEq)]
enum KeyOutcome {
    /// Save the key; a warning means the check itself did not run.
    Save(Option<String>),
    /// The provider refused the key, so the row stays open.
    Retry(String),
}

/// A refused key is a 4xx; anything else is the network, which must not lock
/// anyone out of their own machine.
fn first_run_outcome(result: Result<(), String>) -> KeyOutcome {
    match result {
        Ok(()) => KeyOutcome::Save(None),
        Err(e) if e.contains("HTTP 4") => KeyOutcome::Retry(e),
        Err(e) => KeyOutcome::Save(Some(format!("key saved; the check did not run ({e})"))),
    }
}

/// Commands whose argument is typed rather than picked.
const FREE_TEXT: &[&str] = &["queue", "rename", "diff"];

/// Item rows a picker shows before its terminal is known. Paging moves by the window.
const PICK_ROWS: usize = 8;

/// The item rows a picker box shows on a terminal of this height: three fifths
/// of the rows less one, between five and twenty, and never more than the rows
/// less four, so the box always fits.
fn picker_window(rows: usize) -> usize {
    (rows * 3 / 5).saturating_sub(1).clamp(5, 20).min(rows.saturating_sub(5).max(1))
}

/// The first match a command menu draws: its scroll offset, moved only as far as
/// needed to keep the highlight inside `window` rows, and never past the last row.
fn menu_top(picker: &Picker, window: usize, count: usize) -> usize {
    let mut top = picker.offset;
    if picker.index < top {
        top = picker.index;
    }
    if picker.index >= top + window {
        top = picker.index + 1 - window;
    }
    top.min(count.saturating_sub(window))
}

impl Picker {
    fn new(title: impl Into<String>, items: Vec<PickItem>, kind: PickKind) -> Self {
        // Every session row offers the same list actions.
        let shared = if kind == PickKind::Session { SESSION_ACTIONS.to_vec() } else { Vec::new() };
        let mut picker = Self {
            shared,
            here: false,
            tags: Vec::new(),
            form: None,
            title: title.into(),
            filter: String::new(),
            items,
            index: 0,
            offset: 0,
            window: PICK_ROWS,
            kind,
            prefix: None,
            current: std::path::PathBuf::new(),
            root: std::path::PathBuf::new(),
            at: None,
            skills: Vec::new(),
        };
        // The highlight starts on the first row that can be chosen.
        picker.reset();
        picker
    }

    /// A browser start at the session root, never above it.
    fn browse(title: impl Into<String>, kind: PickKind, root: &std::path::Path) -> Self {
        let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let mut picker = Self::new(title, Vec::new(), kind);
        picker.current = root.clone();
        picker.root = root;
        picker.reload();
        picker
    }

    fn reload(&mut self) {
        self.items = match self.kind {
            PickKind::Dir => browse_items(&self.current, &self.current, Listing::Dirs),
            PickKind::Image => browse_items(&self.current, &self.root, Listing::Images),
            PickKind::Mention => {
                let at_root = self.current == self.root;
                let mut items = if at_root { self.skills.clone() } else { Vec::new() };
                items.extend(browse_items(&self.current, &self.mention_bound(), Listing::Paths));
                // The row that climbs one level sits last, so Enter still picks the first skill.
                if let (true, Some(up)) = (at_root, self.root.parent()) {
                    items.push(PickItem {
                        label: "../".into(),
                        value: up.display().to_string(),
                        actions: Vec::new(),
                        desc: String::new(),
                    });
                }
                items
            }
            _ => Vec::new(),
        };
        if self.kind == PickKind::Dir {
            // `./` makes the folder on screen choosable; `../` sits under it.
            let row = |label: &str, path: &std::path::Path| PickItem {
                label: label.into(),
                value: path.display().to_string(),
                actions: Vec::new(),
                desc: String::new(),
            };
            let mut fixed = vec![row("./", &self.current)];
            if let Some(up) = self.current.parent() {
                fixed.push(row("../", up));
            }
            self.items.splice(0..0, fixed);
        }
        // An `@` menu keeps the text the draft holds after its `@`.
        if self.kind != PickKind::Mention {
            self.filter.clear();
        }
        self.reset();
    }

    /// Move one directory up. A directory browser may climb above the session
    /// root; the image browser stays inside it; an `@` menu reaches one level
    /// above the root and no higher.
    fn parent(&mut self) -> bool {
        let Some(parent) = self.current.parent() else {
            return false;
        };
        let parent = parent
            .canonicalize()
            .unwrap_or_else(|_| parent.to_path_buf());
        let allowed = match self.kind {
            PickKind::Dir => true,
            PickKind::Mention => self.root.parent().is_some_and(|up| parent.starts_with(up)),
            _ => parent.starts_with(&self.root),
        };
        if !allowed {
            return false;
        }
        self.current = parent;
        self.reload();
        true
    }

    /// The folder an `@` listing reads and the root its entries must stay under:
    /// the session root, or one level above it for a folder outside the root.
    fn mention_bound(&self) -> std::path::PathBuf {
        if self.current.starts_with(&self.root) {
            return self.root.clone();
        }
        self.root.parent().map_or_else(|| self.root.clone(), std::path::Path::to_path_buf)
    }

    /// Point an `@` menu at the folder a typed path names. A path that leaves
    /// the reach names nothing, so the listing stays where it is. Returns
    /// whether the path named a folder.
    fn go_to(&mut self, typed: &str) -> bool {
        let Some(path) = mention_dir(&self.root, typed) else {
            return false;
        };
        if path != self.current {
            self.current = path;
            self.reload();
        }
        true
    }

    /// Indices of the items matching the filter, prefix matches first. A day
    /// heading is kept only when a session under it matches, and grouped lists
    /// keep their day order.
    fn matches(&self) -> Vec<usize> {
        let editor = self.kind == PickKind::Editor;
        let needle = self.match_filter().to_lowercase();
        let mut out: Vec<usize> = Vec::new();
        let mut heading: Option<usize> = None;
        for (i, item) in self.items.iter().enumerate() {
            if is_heading(item) {
                heading = Some(i);
            } else if needle.is_empty() || item.label.to_lowercase().contains(&needle) {
                out.extend(heading.take());
                out.push(i);
            }
        }
        if self.items.iter().any(is_heading) {
            return out;
        }
        let session = self.kind == PickKind::Session;
        out.sort_by_key(|&i| {
            let label = if session { strip_mark(&self.items[i].label) } else { self.items[i].label.as_str() };
            let label = label.trim_start_matches('/').to_lowercase();
            (editor && label.trim_end_matches('/') != needle, !label.starts_with(&needle))
        });
        out
    }

    fn match_filter(&self) -> &str {
        if self.kind == PickKind::Editor {
            editor_path_parts(&self.filter).1
        } else {
            &self.filter
        }
    }

    /// The first row the highlight may rest on: the first one that is not a heading.
    fn first_selectable(&self, matches: &[usize]) -> usize {
        matches.iter().position(|&i| !is_heading(&self.items[i])).unwrap_or(0)
    }

    /// The row actions this picker offers now, as Ctrl letters and labels, in
    /// footer order.
    fn row_actions(&self) -> Vec<(char, &'static str)> {
        // A typed `/provider` filters with letters, so only its Ctrl actions show.
        if self.kind == PickKind::Provider && self.prefix.is_some() {
            return if self.selected().is_some() { vec![('u', "use"), ('e', "configure")] } else { Vec::new() };
        }
        if !self.shared.is_empty() {
            return self.shared.clone();
        }
        self.selected()
            .or_else(|| self.items.first())
            .map(|item| item.actions.clone())
            .unwrap_or_default()
    }

    /// The action this Ctrl letter runs here, if the picker offers it.
    fn action(&self, key: char) -> Option<&'static str> {
        self.row_actions().into_iter().find(|(k, _)| *k == key).map(|(_, label)| label)
    }

    /// The title row's note: a plain line that names no key.
    fn note(&self) -> String {
        if self.kind == PickKind::Settings {
            return "more in the config file".into();
        }
        String::new()
    }

    fn selected(&self) -> Option<&PickItem> {
        let matches = self.matches();
        matches.get(self.index).map(|&i| &self.items[i])
    }

    fn reset(&mut self) {
        self.index = self.first_selectable(&self.matches());
        self.offset = 0;
    }

    fn move_by(&mut self, delta: isize) {
        let matches = self.matches();
        let count = matches.len();
        if count == 0 {
            self.reset();
            return;
        }
        let target = (self.index as isize + delta).clamp(0, count as isize - 1);
        // The highlight steps past headings in the direction of the move, and
        // back the other way at the end of the list.
        let step = if delta < 0 { -1 } else { 1 };
        let find = |from: isize, step: isize| {
            let mut at = from;
            while at >= 0 && (at as usize) < count {
                if !is_heading(&self.items[matches[at as usize]]) {
                    return Some(at as usize);
                }
                at += step;
            }
            None
        };
        let Some(at) = find(target, step).or_else(|| find(target, -step)) else {
            return;
        };
        self.index = at;
        if self.index < self.offset {
            self.offset = self.index;
        }
        if self.index >= self.offset + self.window {
            self.offset = self.index + 1 - self.window;
        }
        if self.offset + self.window > count {
            self.offset = count.saturating_sub(self.window);
        }
    }

    /// Size the window to the terminal and scroll until the highlight is drawn.
    fn fit(&mut self, inner: usize, rows: usize) {
        self.window = picker_window(rows);
        let matches = self.matches();
        while self.offset < self.index {
            let shown = picker_lines(self, &matches, self.window, inner);
            if shown.iter().any(|(_, at, _)| *at == self.index) {
                break;
            }
            self.offset += 1;
        }
    }

    fn filter_push(&mut self, c: char) {
        self.filter.push(c);
        self.reset();
    }

    fn filter_pop(&mut self) {
        self.filter.pop();
        self.reset();
    }
}

/// The `@` the caret is in, and the text typed after it. An `@` counts only at
/// the start of the draft or after a space, so an address does not open the menu.
fn mention_at(input: &str, cursor: usize) -> Option<(usize, String)> {
    let head = input.get(..cursor)?;
    let at = head.rfind('@')?;
    if head[at + 1..].contains(char::is_whitespace) {
        return None;
    }
    if at > 0 && !head[..at].chars().next_back().is_some_and(char::is_whitespace) {
        return None;
    }
    Some((at, head[at + 1..].to_string()))
}

/// The text a menu row inserts: a skill's name, or a reference relative to the
/// session root (`./src/main.rs`), with a trailing `/` for a folder.
fn mention_text(picker: &Picker, choice: &PickItem) -> String {
    if let Some(name) = choice.value.strip_prefix(SKILL_PREFIX) {
        return name.to_string();
    }
    let path = std::path::Path::new(&choice.value);
    let rel = path.strip_prefix(&picker.root).unwrap_or(path).display().to_string();
    if rel.is_empty() {
        // The session root itself, listed one level up.
        return "./".into();
    }
    if choice.label.ends_with('/') {
        format!("./{rel}/")
    } else {
        format!("./{rel}")
    }
}

/// The folder and the filter a typed `@` path names: the text before its last
/// `/` is the folder (`./` is the session root, `src/` a folder under it, `../`
/// a climb), and the text after it filters that folder's entries. Text with no
/// `/` is a search of the session root.
fn mention_folder(text: &str) -> Option<(&str, &str)> {
    if text == ".." || text.ends_with("/..") {
        return Some((text, ""));
    }
    let slash = text.rfind('/')?;
    Some((&text[..slash], &text[slash + 1..]))
}

/// Whether a typed folder path climbs with `..`, which may name a folder one
/// level above the session root.
fn climbs(dir: &str) -> bool {
    dir.split('/').any(|part| part == "..")
}

/// The folder a typed path names, from the session root. It must exist and
/// lie under the parent of the root, which is the furthest an `@` menu reaches.
fn mention_dir(root: &std::path::Path, typed: &str) -> Option<std::path::PathBuf> {
    let up = root.parent()?;
    let mut path = root.to_path_buf();
    for part in typed.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                path.pop();
            }
            name => path.push(name),
        }
    }
    let path = path.canonicalize().ok()?;
    (path.starts_with(up) && path.is_dir()).then_some(path)
}

/// A path outside the session root, named from the parent of the root.
fn outside_name(picker: &Picker, choice: &PickItem) -> String {
    let reach = picker.root.parent().unwrap_or(&picker.root);
    let path = std::path::Path::new(&choice.value);
    let rel = path.strip_prefix(reach).unwrap_or(path).display().to_string();
    let slash = if choice.label.ends_with('/') { "/" } else { "" };
    format!("../{rel}{slash}")
}

/// What a browser lists: folders only, folders and images, or folders and
/// the other files (the `@` menu).
#[derive(Clone, Copy, PartialEq)]
enum Listing {
    Dirs,
    Images,
    Paths,
    Editor,
}

fn editor_path_parts(path: &str) -> (&str, &str) {
    path.rfind('/').map_or(("", path), |at| path.split_at(at + 1))
}

/// The most rows an `@` menu lists for one folder; the filter narrows the rest.
const MENTION_LIMIT: usize = 500;

/// The value prefix of a skill row in the `@` menu, so Enter knows it is a skill.
const SKILL_PREFIX: &str = "skill:";

/// Entries under `dir`, as the listing asks for. Paths are canonicalised and
/// must stay under the session root, so a symlink cannot lead the browser
/// outside it.
fn browse_items(dir: &std::path::Path, root: &std::path::Path, listing: Listing) -> Vec<PickItem> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if crate::tools::IGNORE.contains(&name.as_str()) {
            continue;
        }
        let Ok(path) = entry.path().canonicalize() else {
            continue;
        };
        if !path.starts_with(root) {
            continue;
        }
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            out.push(PickItem {
                label: format!("{name}/"),
                value: path.display().to_string(),
                actions: Vec::new(),
                desc: String::new(),
            });
        // Hidden files stay out of the `@` menu; hidden directories are listed above.
        } else if (listing == Listing::Images && is_image_name(&name))
            || (listing == Listing::Paths && !is_image_name(&name) && !name.starts_with('.'))
            || (listing == Listing::Editor && meta.is_file())
        {
            out.push(PickItem {
                label: name,
                value: path.display().to_string(),
                actions: Vec::new(),
                desc: String::new(),
            });
        }
    }
    out.sort_by_cached_key(|item| item.label.to_lowercase());
    if matches!(listing, Listing::Paths | Listing::Editor) {
        out.truncate(MENTION_LIMIT);
    }
    out
}

fn is_image_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [".png", ".jpg", ".jpeg", ".gif", ".webp"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

#[derive(Default)]
struct Status {
    /// Background commands running, as the worker last counted them.
    jobs: usize,
    /// The toast on screen, and when it was shown.
    toast: Option<(String, Instant)>,
    /// The variant of the toast on screen.
    toast_variant: ToastVariant,
    /// Toasts waiting behind the one on screen, in the order they were raised.
    toast_queue: std::collections::VecDeque<(String, ToastVariant)>,
    /// A retry's countdown: seconds left, attempt, and how many.
    retry: Option<(u64, u32, u32)>,
    tokens: u64,
    hit: u64,
    miss: u64,
    output: u64,
    served: String,
    streaming: bool,
    /// A likely next message, shown while the input is empty.
    suggestion: Option<String>,
    /// When the running task began; `None` while idle.
    task_start: Option<Instant>,
    steps: usize,
    /// Streamed characters, for an output estimate before usage arrives.
    chars: usize,
    /// The task's own hit, miss, and output tokens.
    task_usage: (u64, u64, u64),
    /// Since when nothing has streamed and no tool has run.
    quiet_since: Option<Instant>,
    /// The running goal: its text, round, and rounds.
    goal: Option<(String, u32, u32)>,
    /// The goal is paused: kept, but no round runs.
    goal_paused: bool,
}

const COMMANDS: &[(&str, &str, crate::help::Surface)] = crate::help::COMMANDS;

impl App {
    pub fn new(
        cfg: Config,
        cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
        cols: std::sync::Arc<std::sync::atomic::AtomicU16>,
        root: std::path::PathBuf,
        agent: String,
    ) -> Self {
        let palette = Palette::detect(&cfg);
        let provider = cfg.provider;
        let verbosity = cfg.verbosity;
        let allows = cfg.always_allows().into_iter().map(|s| (s, true)).collect();
        SPIN.store(cfg.spinner, Ordering::Relaxed);
        let history = load_history();
        // Tests see one agent whatever the machine has installed.
        let roster = if cfg!(test) { Vec::new() } else { crate::store::load_agents(&cfg, &root) };
        let agents = if cfg!(test) {
            vec![("default".to_string(), String::new())]
        } else {
            roster.iter().map(|a| (a.name.clone(), a.description.clone())).collect()
        };
        let agent_colours = roster.iter().map(|a| (a.name.clone(), a.colour.clone())).collect();
        let sessions_dir = crate::config::dirs_state().join("imp").join("sessions");
        // Handed to the session when its worker starts.
        let session_steer = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let session_hold = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        Self {
            cfg,
            cancel,
            cols,
            palette,
            entries: Vec::new(),
            input: String::new(),
            cursor: 0,
            anchor: None,
            ask_descs: Vec::new(),
            ask_multiple: false,
            ask_marked: Vec::new(),
            ask_caret: 0,
            queued: Vec::new(),
            todos: Vec::new(),
            next_todo: 1,
            queue_at: None,
            title: String::new(),
            form_caret: 0,
            failed: false,
            queue_due: false,
            steer: session_steer.clone(),
            hold: session_hold.clone(),
            history,
            hist_pos: None,
            follow: true,
            top: 0,
            body_rows: 1,
            max_top: 0,
            effort_noted: false,
            term_title: String::new(),
            unseen: 0,
            pending: None,
            preview_from: None,
            chord_first: None,
            capturing: None,
            config_path: Config::config_path(),
            models_path: crate::config::dirs_state().join("imp").join("models"),
            confirm_open: None,
            message_at: None,
            prompt_nav: None,
            children_run: Vec::new(),
            job_rows: Vec::new(),
            bg_back: false,
            side_tx: None,
            context: Vec::new(),
            available_models: crate::providers::catalog(provider),
            bell_pending: false,
            status: Status {
                tokens: 0,
                hit: 0,
                miss: 0,
                output: 0,
                served: String::new(),
                streaming: false,
                ..Default::default()
            },
            verbosity,
            root,
            agent,
            agent_next: None,
            agents,
            agent_colours,
            sessions_dir,
            last_redraw: Instant::now() - Duration::from_secs(1),
            shown: Vec::new(),
            shown_size: (0, 0),
            shown_overlay: false,
            last_size: (0, 0),
            dirty: true,
            quit: false,
            quit_d_armed: None,
            spinner: 0,
            drawn: Vec::new(),
            targets: Vec::new(),
            armed: false,
            allows,
            recent: Vec::new(),
            onboard: false,
            clip: String::new(),
            // Tests never read the real clipboard.
            paste_cmd: if cfg!(test) { None } else { crate::images::clipboard_command() },
            paste_noted: false,
            osc52: None,
            released: false,
            drag: None,
            mouse_seq: None,
            toast_rect: None,
            tool: None,
            done: Vec::new(),
            worker: None,
            touched: Instant::now(),
            replied: false,
            since: Instant::now(),
            panes: vec![None],
            at: 0,
            fresh: None,
        }
    }

    /// Exchange the per-session fields with a pane's.
    fn swap_pane(&mut self, p: &mut Pane) {
        use std::mem::swap;
        swap(&mut self.cfg, &mut p.cfg);
        swap(&mut self.cancel, &mut p.cancel);
        swap(&mut self.entries, &mut p.entries);
        swap(&mut self.input, &mut p.input);
        swap(&mut self.cursor, &mut p.cursor);
        swap(&mut self.anchor, &mut p.anchor);
        swap(&mut self.ask_descs, &mut p.ask_descs);
        swap(&mut self.ask_multiple, &mut p.ask_multiple);
        swap(&mut self.ask_marked, &mut p.ask_marked);
        swap(&mut self.ask_caret, &mut p.ask_caret);
        swap(&mut self.queued, &mut p.queued);
        swap(&mut self.todos, &mut p.todos);
        swap(&mut self.next_todo, &mut p.next_todo);
        swap(&mut self.queue_at, &mut p.queue_at);
        swap(&mut self.title, &mut p.title);
        swap(&mut self.failed, &mut p.failed);
        swap(&mut self.queue_due, &mut p.queue_due);
        swap(&mut self.steer, &mut p.steer);
        swap(&mut self.hold, &mut p.hold);
        swap(&mut self.prompt_nav, &mut p.prompt_nav);
        swap(&mut self.hist_pos, &mut p.hist_pos);
        swap(&mut self.follow, &mut p.follow);
        swap(&mut self.top, &mut p.top);
        swap(&mut self.max_top, &mut p.max_top);
        swap(&mut self.unseen, &mut p.unseen);
        swap(&mut self.pending, &mut p.pending);
        swap(&mut self.bell_pending, &mut p.bell_pending);
        swap(&mut self.status, &mut p.status);
        swap(&mut self.tool, &mut p.tool);
        swap(&mut self.done, &mut p.done);
        swap(&mut self.root, &mut p.root);
        swap(&mut self.agent, &mut p.agent);
        swap(&mut self.agent_next, &mut p.agent_next);
        swap(&mut self.worker, &mut p.worker);
        swap(&mut self.touched, &mut p.touched);
        swap(&mut self.replied, &mut p.replied);
        swap(&mut self.since, &mut p.since);
        swap(&mut self.allows, &mut p.allows);
        swap(&mut self.recent, &mut p.recent);
    }

    /// Bring the pane at `index` into view and park the current one.
    fn show(&mut self, index: usize) {
        if index == self.at {
            return;
        }
        let Some(mut p) = self.panes[index].take() else { return };
        self.swap_pane(&mut p);
        self.panes[self.at] = Some(p);
        self.at = index;
        self.touched = Instant::now();
        self.replied = false;
        self.dirty = true;
    }

    /// Apply a worker event to a pane out of view, through the same code.
    fn apply_to(&mut self, index: usize, ev: Ev) {
        if index == self.at {
            return self.apply(ev);
        }
        let Some(mut p) = self.panes[index].take() else { return };
        self.swap_pane(&mut p);
        // What the background session needs the user to know, named while its
        // title is in view; the toast is set once the pane is back in place.
        let note = match &ev {
            Ev::Done(None) => Some("replied".to_string()),
            Ev::Done(Some(err)) => Some(format!("error: {err}")),
            Ev::Confirm { .. } | Ev::Question { .. } => Some("needs an answer".to_string()),
            Ev::Woke(what) => Some(format!("⏰ {what}")),
            Ev::Notice(text) => Some(text.clone()),
            _ => None,
        };
        let toast = note.map(|note| format!("{}/{} {}: {note}", index + 1, self.panes.len(), self.session_name()));
        if matches!(ev, Ev::Done(_)) {
            self.replied = true;
            self.since = Instant::now();
        }
        self.apply(ev);
        self.touched = Instant::now();
        // The bell rings once, now, rather than again when the pane is shown.
        let ring = std::mem::take(&mut self.bell_pending);
        self.swap_pane(&mut p);
        self.panes[index] = Some(p);
        self.bell_pending |= ring;
        if let Some(text) = toast {
            self.toast(text);
        }
    }

    /// Sessions out of view waiting on the user, longest wait first.
    fn queue(&self) -> Vec<usize> {
        let mut q: Vec<(Instant, usize)> = self
            .panes
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.as_ref().filter(|p| p.waits()).map(|p| (p.since, i)))
            .collect();
        q.sort();
        q.into_iter().map(|(_, i)| i).collect()
    }

    fn waiting(&self) -> usize {
        self.queue().len()
    }

    /// Ctrl+O: the session that has waited longest. A reply in view counts as
    /// read; an open prompt in view goes to the back of the queue, unanswered.
    fn next_waiting(&mut self) -> Option<usize> {
        if self.pending.is_some() {
            self.since = Instant::now();
        }
        let next = *self.queue().first()?;
        self.show(next);
        Some(next)
    }

    /// Apply every waiting worker event, in view or not. True when any arrived.
    fn poll(&mut self) -> bool {
        let mut any = false;
        for i in 0..self.panes.len() {
            let worker = match &self.panes[i] {
                None => self.worker.as_ref(),
                Some(p) => p.worker.as_ref(),
            };
            let Some((_, rx, _, _)) = worker else { continue };
            let mut events = Vec::new();
            let mut gone = false;
            loop {
                match rx.try_recv() {
                    Ok(ev) => events.push(ev),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        gone = true;
                        break;
                    }
                }
            }
            any |= !events.is_empty();
            for ev in events {
                self.apply_to(i, ev);
            }
            if gone && i == self.at {
                self.quit = true;
            }
        }
        any
    }

    /// Whether the pane at `index` is neither working nor waiting.
    fn pane_idle(&self, index: usize) -> bool {
        match &self.panes[index] {
            None => !self.status.streaming && self.pending.is_none(),
            Some(p) => p.idle(),
        }
    }

    fn pane_touched(&self, index: usize) -> Instant {
        self.panes[index].as_ref().map_or(self.touched, |p| p.touched)
    }

    /// Stop a pane's worker and drop it; the session stays in `/sessions`.
    fn close(&mut self, index: usize) {
        if index == self.at {
            return;
        }
        if let Some(Some(p)) = self.panes.get(index) {
            if let Some((tx, _, _, _)) = &p.worker {
                let _ = tx.send(Cmd::Quit);
            }
        }
        self.panes.remove(index);
        if index < self.at {
            self.at -= 1;
        }
        self.dirty = true;
    }

    /// Open a session in a new live pane, closing the oldest idle one for room.
    fn open(&mut self, session: Session) -> bool {
        self.add_pane(session, true).is_some()
    }

    /// Add a live pane for `session`, showing it when `show` is set. Returns the
    /// new pane's command sender, or None when all four sessions are busy.
    fn add_pane(&mut self, session: Session, show: bool) -> Option<Sender<Cmd>> {
        let mut victim = None;
        if self.panes.len() >= MAX_PANES {
            victim = (0..self.panes.len())
                .filter(|&i| self.pane_idle(i))
                .min_by_key(|&i| self.pane_touched(i));
            if victim.is_none() {
                self.push(Role::Error, "all four sessions are busy; answer or stop one first");
                return None;
            }
        }
        let mut pane = Pane::new(&session, None);
        let worker = spawn_worker(session, self.sessions_dir.clone());
        let tx = worker.0.clone();
        pane.worker = Some(worker);
        self.panes.push(Some(pane));
        if show {
            self.show(self.panes.len() - 1);
        }
        // Once the new pane is in place the victim goes; the new one is last either way.
        if let Some(v) = victim {
            self.close(v);
        }
        Some(tx)
    }

    /// `/new <prompt>`: a new live session, shown, that sends the prompt first.
    fn new_session_with(&mut self, prompt: String, tx: &Sender<Cmd>) {
        let Some(mut session) = self.fresh_session() else {
            // Without a factory the session is this one, reset.
            let _ = tx.send(Cmd::Reset);
            self.clear_entries();
            self.push(Role::Info, "new conversation");
            return self.start_turn(prompt, tx);
        };
        session.attach_log(crate::store::Log::create(&self.sessions_dir, &self.root, &session.cfg.model));
        let Some(own) = self.add_pane(session, true) else { return };
        self.push(Role::Info, "new conversation");
        self.start_turn(prompt, &own);
    }

    /// `/spawn <prompt>`: a live session that runs the prompt while the
    /// user stays where they are. Its pane reads as working until it replies.
    fn spawn_session(&mut self, prompt: String) {
        let Some(mut session) = self.fresh_session() else {
            self.push(Role::Error, "background sessions need a session factory");
            return;
        };
        session.attach_log(crate::store::Log::create(&self.sessions_dir, &self.root, &session.cfg.model));
        let Some(tx) = self.add_pane(session, false) else { return };
        if let Some(pane) = self.panes.last_mut().and_then(Option::as_mut) {
            pane.entries.push(Entry { role: Role::User, text: prompt.clone(), marks: Vec::new() });
            pane.status.streaming = true;
        }
        let _ = tx.send(Cmd::Prompt(prompt));
        self.push(Role::Info, "running in the background; ctrl+O reaches it when it needs you");
    }

    /// Diff rows for a file with extension `ext`, marked for syntax and for
    /// the words that changed.
    fn push_diffs(&mut self, lines: Vec<String>, ext: &str) {
        let marks = diff_marks(&lines, ext);
        for (line, m) in lines.into_iter().zip(marks) {
            let role = match line.chars().next() {
                Some('+') => Role::Add,
                Some('-') => Role::Delete,
                _ => Role::Context,
            };
            let marks = if matches!(role, Role::Add | Role::Delete) { [vec![0, 0], m].concat() } else { Vec::new() };
            self.entries.push(Entry { role, text: format!("  {line}"), marks });
        }
        self.dirty = true;
    }

    /// A new session from the factory, with the config as `/reload` left it
    /// rather than as it was at startup. `None` without a factory.
    fn fresh_session(&self) -> Option<Session> {
        let mut session = (self.fresh.as_ref()?)(&self.root);
        session.cfg.reload_from(&self.cfg);
        Some(session)
    }

    /// Start another live session, or reset this one without a factory.
    fn new_session(&mut self, tx: &Sender<Cmd>) {
        let Some(mut session) = self.fresh_session() else {
            let _ = tx.send(Cmd::Reset);
            self.clear_entries();
            self.push(Role::Info, "new conversation");
            self.toast("new conversation");
            return;
        };
        session.attach_log(crate::store::Log::create(&self.sessions_dir, &self.root, &session.cfg.model));
        if self.open(session) {
            self.push(Role::Info, "new conversation");
            self.toast("new conversation");
        }
    }

    /// The session picker's `n`: a new logged session, as before without a factory.
    fn new_session_from_picker(&mut self, tx: &Sender<Cmd>) {
        if self.fresh.is_some() {
            return self.new_session(tx);
        }
        let _ = tx.send(Cmd::NewSession);
        self.clear_entries();
        self.push(Role::Info, "new conversation");
    }

    /// Resume a stored session in another live pane, or in this one.
    fn resume(&mut self, id: String, tx: &Sender<Cmd>) {
        let Some(mut session) = self.fresh_session() else {
            self.clear_entries();
            self.push(Role::Info, format!("resuming {id}"));
            let _ = tx.send(Cmd::Resume(id));
            return;
        };
        match session.resume_id(&self.sessions_dir, &id) {
            Ok(()) => {
                if self.open(session) {
                    self.push(Role::Info, format!("resumed {id}"));
                }
            }
            Err(e) => self.push(Role::Error, e),
        }
    }

    /// Empty the transcript, and the tool rows that point into it.
    /// A paste goes whole into what takes text: the draft keeps its line
    /// breaks, a prompt or answer row gets spaces, a confirmation gets nothing.
    fn paste(&mut self, text: String, tx: &Sender<Cmd>) {
        self.dirty = true;
        let flat: String = text.chars().map(|c| if c == '\n' || c == '\t' { ' ' } else { c }).filter(|c| !c.is_control()).collect();
        match &mut self.pending {
            Some(Pending::Pick(picker)) if picker.kind == PickKind::Editor => {
                self.input.insert_str(self.cursor, &flat);
                self.cursor += flat.len();
                if let Some(Pending::Pick(picker)) = self.pending.take() {
                    self.sync_editor_picker(picker);
                }
            }
            // A picker's letters can act on rows, such as `d` revoking an allow.
            Some(Pending::Confirm { .. } | Pending::ConfirmDelete { .. } | Pending::Pick(_)) => {}
            Some(Pending::Question { mode, typed, .. }) => {
                *mode = AskMode::Custom;
                let at = char_boundary(typed, self.ask_caret);
                typed.insert_str(at, &flat);
                self.ask_caret = at + flat.len();
            }
            Some(_) => {
                for c in flat.chars() {
                    self.handle_key_inner(Key::Char(c), tx);
                }
            }
            None => {
                self.follow_tail();
                if let Some((from, to)) = self.selection() {
                    self.input.replace_range(from..to, "");
                    self.cursor = from;
                }
                self.anchor = None;
                self.input.insert_str(self.cursor, &text);
                self.cursor += text.len();
                self.sync_menu();
            }
        }
    }

    /// Drop the rows after the last user message and send it again.
    fn retry(&mut self, tx: &Sender<Cmd>) {
        if self.status.streaming {
            return self.push(Role::Info, "a turn is running");
        }
        // Only what the user typed: `!cmd` rows never reach the agent, and a
        // goal's later rounds are messages the chat does not show.
        let typed = |e: &Entry| e.role == Role::User && !e.text.starts_with('!') && !e.text.starts_with("/goal ");
        let Some(i) = self.entries.iter().rposition(typed) else {
            return self.push(Role::Info, "nothing to retry");
        };
        let text = self.entries[i].text.trim_end_matches(" (steered)").to_string();
        // ponytail: rows drop before the agent confirms; if compaction took the
        // message, the view is shorter than the history until the next turn.
        self.entries.truncate(i + 1);
        self.prompt_nav = None;
        self.tool = None;
        self.done.retain(|r| r.index <= i);
        self.follow_tail();
        self.status.streaming = true;
        self.begin_task();
        let _ = tx.send(Cmd::Retry(text));
    }

    fn clear_entries(&mut self) {
        self.entries.clear();
        self.prompt_nav = None;
        self.tool = None;
        self.done.clear();
    }

    /// The top row: the session's position and title, then the local time.
    /// The name of the session in view: the stored title, or the cut first message
    /// for a session that has none yet, or `imp` before any message.
    fn session_name(&self) -> String {
        if !self.title.is_empty() {
            self.title.clone()
        } else if self.entries.iter().any(|e| e.role == Role::User) {
            title_of(&self.entries)
        } else {
            "imp".into()
        }
    }

    /// The OSC 0 sequence for the terminal title, only when it changed.
    fn title_seq(&mut self) -> Option<String> {
        let name = self.session_name();
        let title = if name == "imp" { name } else { format!("{name} · imp") };
        let title: String = title.chars().filter(|c| !c.is_control()).take(80).collect();
        if title == self.term_title {
            return None;
        }
        self.term_title = title.clone();
        Some(format!("\x1b]0;{title}\x1b\\"))
    }

    /// A confirmation of what the user just did, shown as an overlay at the top right.
    fn toast(&mut self, text: impl Into<String>) {
        self.toast_as(text, ToastVariant::Info);
    }

    /// A toast with a variant. One shows at a time; a later one waits its turn.
    fn toast_as(&mut self, text: impl Into<String>, variant: ToastVariant) {
        if self.status.toast.is_none() {
            self.show_toast(text.into(), variant);
        } else {
            self.status.toast_queue.push_back((text.into(), variant));
        }
        self.dirty = true;
    }

    /// Put `text` on screen now. Its five seconds start here, not when it was raised.
    fn show_toast(&mut self, text: String, variant: ToastVariant) {
        self.status.toast = Some((text, Instant::now()));
        self.status.toast_variant = variant;
    }

    /// Take the shown toast off, and show the next queued one, if any.
    fn next_toast(&mut self) {
        match self.status.toast_queue.pop_front() {
            Some((text, variant)) => self.show_toast(text, variant),
            None => self.status.toast = None,
        }
        self.dirty = true;
    }

    /// Drop a toast whose time is up; true when the screen needs a repaint.
    fn expire_toast(&mut self) -> bool {
        let due = self.status.toast.as_ref().is_some_and(|(_, at)| at.elapsed() >= TOAST);
        if due {
            self.next_toast();
        }
        due
    }

    /// The overlay for the shown toast at the top right, one row below the top:
    /// its paint, and where it sits (row, first column, last column, 1-based).
    /// Wide at most 60 columns, six short of the screen. No border; the whole
    /// toast is filled with its variant colour.
    /// The toast: a small bordered frame one row down at the top right. The variant's name is the title on
    /// the top border; the border and the title are in the variant colour. The inside is the window's own
    /// background, with no fill. The frame takes three rows: the top border, the message, and the bottom border.
    fn toast_overlay(&self, cols: usize) -> Option<(String, (usize, usize, usize))> {
        let (text, _) = self.status.toast.as_ref()?;
        let max = 60.min(cols.saturating_sub(6));
        if max < 6 {
            return None;
        }
        // A border on each side, and a space before and after the text.
        let width = (text.chars().count() + 4).min(max);
        let inner = width - 2;
        let body = fit(text, inner - 2);
        let pad = " ".repeat(inner - 1 - body.chars().count());
        // One column of margin on the right; the frame starts on the second row of the screen.
        let last = cols - 1;
        let first = last + 1 - width;
        let slot = self.status.toast_variant.slot();
        // The top border: `╭─ name ` at the left, dashes after it, and `╮` at the right.
        let name = fit(self.status.toast_variant.name(), width.saturating_sub(5));
        let top = format!("╭─ {name} {}╮", "─".repeat(width.saturating_sub(name.chars().count() + 5)));
        let bottom = format!("╰{}╯", "─".repeat(width - 2));
        let edge = |glyph: &str| self.palette.paint_slot(slot, glyph);
        let body_row = format!("{}{}{}", edge("│"), self.palette.paint(Role::User, &format!(" {body}{pad}")), edge("│"));
        let paint = format!(
            "\x1b[2;{first}H{}\x1b[3;{first}H{body_row}\x1b[4;{first}H{}",
            edge(&top),
            edge(&bottom)
        );
        Some((paint, (2, first, last)))
    }

    /// Keep `text` for Ctrl+V and say how much was copied.
    fn copy(&mut self, text: String) {
        let n = text.chars().count();
        self.osc52 = Some(format!("\x1b]52;c;{}\x07", crate::api::base64(text.as_bytes())));
        self.clip = text;
        self.toast_as(format!("copied {n} characters"), ToastVariant::Success);
    }

    fn push(&mut self, role: Role, text: impl Into<String>) {
        self.entries.push(Entry {
            role,
            text: text.into(),
            marks: Vec::new(),
        });
        self.dirty = true;
    }

    /// Return to the newest row after the user has scrolled away.
    fn follow_tail(&mut self) {
        self.follow = true;
        self.top = 0;
    }

    /// Move the view by `rows`; reaching the end resumes following.
    fn scroll(&mut self, rows: isize) {
        if rows < 0 {
            self.follow = false;
            self.top = self.top.saturating_sub(rows.unsigned_abs());
        } else {
            self.top = self.top.saturating_add(rows as usize);
            if self.top >= self.max_top {
                self.follow_tail();
            }
        }
        self.dirty = true;
    }

    fn page(&self) -> usize {
        self.body_rows.saturating_sub(1).max(1)
    }

    fn apply(&mut self, ev: Ev) {
        match ev {
            Ev::Context(history) => self.context = history,
            Ev::Side(result) => match result {
                Ok(answer) if self.pending.is_none() => {
                    self.pending = Some(Pending::Pick(Self::viewer("btw", &answer)));
                    self.dirty = true;
                }
                Ok(answer) => self.toast(format!("btw: {}", answer.lines().next().unwrap_or(""))),
                Err(e) => self.toast(format!("btw: {e}")),
            },
            Ev::Child(event) => {
                self.child_event(event);
                self.refresh_background();
            }
            Ev::JobRows(rows) => {
                self.status.jobs = rows.len();
                self.job_rows = rows;
                self.refresh_background();
                self.dirty = true;
            }
            Ev::Reverted { from, files, shell } => {
                // The messages from user message `from` onward are gone, with their rows.
                if let Some(i) = self.entries.iter().enumerate().filter(|(_, e)| e.role == Role::User).nth(from).map(|(i, _)| i) {
                    self.entries.truncate(i);
                    self.drawn.truncate(i);
                }
                self.prompt_nav = None;
                self.follow_tail();
                let note = if shell { "; shell changes are not reverted" } else { "" };
                self.toast(format!("reverted {files} files{note}"));
            }
            Ev::Show(text) => {
                self.push(Role::Tool, format!("{RAW}{text}"));
                self.dirty = true;
            }
            Ev::GoalRound { text, round, rounds } => {
                if round > 1 {
                    self.push(Role::Info, format!("◎ goal round {round}/{rounds}"));
                }
                self.status.streaming = true;
                self.begin_task();
                self.status.goal = Some((text, round, rounds));
                self.status.goal_paused = false;
                self.dirty = true;
            }
            Ev::GoalEnd(why) => {
                self.push(Role::Info, format!("◎ {why}"));
                self.status.goal = None;
                self.status.goal_paused = false;
                self.dirty = true;
            }
            Ev::GoalPaused => {
                if let Some((text, round, rounds)) = &self.status.goal {
                    self.push(Role::Info, format!("◎ goal paused at round {round}/{rounds}: {text}"));
                }
                self.status.goal_paused = true;
                self.status.streaming = false;
                self.dirty = true;
            }
            Ev::Notice(text) => self.apply(Ev::Info(text)),
            Ev::Title(text) => {
                // Only the cut title is replaced; a rename stays.
                let first = self.entries.iter().find(|e| e.role == Role::User).map(|e| e.text.clone()).unwrap_or_default();
                if self.title.is_empty() || self.title == crate::store::cut_title(&first) {
                    self.title = text;
                    self.dirty = true;
                }
            }
            Ev::Renamed(text) => {
                self.title = text;
                self.dirty = true;
            }
            Ev::Suggest(text) => {
                // Late: the user has typed, or another turn began.
                if self.input.is_empty() && !self.status.streaming && self.pending.is_none() {
                    self.status.suggestion = Some(text);
                    self.dirty = true;
                }
            }
            Ev::Woke(what) => {
                self.status.suggestion = None;
                self.push(Role::Info, format!("⏰ {what}"));
                self.begin_task();
                self.status.streaming = true;
                self.dirty = true;
            }
            Ev::Token(t) => {
                self.status.chars += t.len();
                self.status.quiet_since = None;
                if let Some(last) = self.entries.last_mut() {
                    if last.role == Role::Assistant {
                        last.text.push_str(&t);
                        self.status.streaming = true;
                        self.dirty = true;
                        return;
                    }
                }
                self.push(Role::Assistant, t);
                self.status.streaming = true;
            }
            Ev::Think(t) => {
                if let Some(last) = self.entries.last_mut() {
                    if last.role == Role::Thinking {
                        last.text.push_str(&t);
                        self.dirty = true;
                        return;
                    }
                }
                self.push(Role::Thinking, t);
            }
            Ev::ToolStart {
                name,
                summary,
                args,
            } => {
                let _ = name;
                self.done.extend(self.tool.take());
                self.tool = Some(ToolRow {
                    index: self.entries.len(),
                    summary: summary.clone(),
                    args,
                    preview: String::new(),
                    output: String::new(),
                    detail: String::new(),
                    detail_start: None,
                    detail_count: 0,
                    finish: Finish::Done,
                    ms: 0,
                    running: true,
                    expanded: false,
                    started: Instant::now(),
                });
                self.status.steps += 1;
                self.status.quiet_since = None;
                let frame = spinner_frame(self.spinner);
                self.push(Role::Tool, format!("{frame} {summary}"))
            }
            Ev::ToolEnd {
                ok,
                preview,
                output,
                detail,
                ms,
            } => {
                self.status.quiet_since = Some(Instant::now());
                let finish = Finish::of(ok, &output);
                let role = finish.role();
                match self.tool.take() {
                    Some(mut row) => {
                        row.finish = finish;
                        row.ms = ms;
                        row.running = false;
                        row.output = output;
                        row.preview = preview;
                        row.detail = detail;
                        if !row.detail.is_empty() {
                            let start = self.entries.len();
                            let preview = preview_detail(&row.detail);
                            row.detail_count = preview.len();
                            row.detail_start = Some(start);
                            self.push_diffs(preview, &args_ext(&row.args));
                        }
                        let text = tool_row_text(&row, self.verbosity);
                        if let Some(entry) = self.entries.get_mut(row.index) {
                            entry.role = role;
                            entry.text = text;
                        }
                        self.tool = Some(row);
                    }
                    None => self.push(
                        role,
                        format!("{} {preview}{TIME}{}", finish.mark(), duration(ms)),
                    ),
                }
            }
            Ev::Info(t) => self.push(Role::Info, t),
            Ev::Allow { shape, always } => {
                if !self.allows.iter().any(|(s, _)| s == &shape) {
                    self.allows.push((shape.clone(), always));
                }
                self.recent.retain(|(s, _)| s != &shape);
                self.dirty = true;
            }
            Ev::ShapeAsked { shape, allowed } => {
                self.recent.retain(|(s, _)| s != &shape);
                self.recent.push((shape, allowed));
                if self.recent.len() > 10 {
                    self.recent.remove(0);
                }
                self.dirty = true;
            }
            Ev::Diff(files, git) => self.show_diff(files, git),
            Ev::Error(t) => self.push(Role::Error, t),
            Ev::Root(path) => {
                self.root = path;
                self.dirty = true;
            }
            Ev::Models(models) => {
                self.available_models = models;
                let model_picker = matches!(
                    &self.pending,
                    Some(Pending::Pick(picker)) if picker.kind == PickKind::Model
                );
                if model_picker {
                    let items = self.model_items();
                    if let Some(Pending::Pick(picker)) = &mut self.pending {
                        picker.items = items;
                        picker.reset();
                    }
                }
                self.dirty = true;
            }
            Ev::Todos(list, next) => {
                self.todos = list;
                self.next_todo = next;
                self.dirty = true;
            }
            Ev::Replay(rows) => {
                self.clear_entries();
                for (role, text) in rows {
                    self.push(role, text);
                }
                self.follow_tail();
            }
            Ev::Jobs(running) => {
                self.status.jobs = running;
                self.dirty = true;
            }
            Ev::Usage {
                tokens,
                hit,
                miss,
                output,
                model,
            } => {
                if let Some(tokens) = tokens {
                    self.status.tokens = tokens;
                }
                self.status.task_usage.0 += hit;
                self.status.task_usage.1 += miss;
                self.status.task_usage.2 += output;
                self.status.hit += hit;
                self.status.miss += miss;
                self.status.output += output;
                if let Some(model) = model {
                    self.status.served = model;
                }
                self.dirty = true;
            }
            Ev::Confirm { what, reply, always } => {
                self.pending = Some(Pending::Confirm { what, reply, always });
                self.tick_spinner();
                self.since = Instant::now();
                self.bell_pending = true;
                self.dirty = true;
            }
            Ev::Question { q, opts, descs, multiple, reply } => {
                self.ask_marked = vec![false; opts.len()];
                self.ask_descs = descs;
                self.ask_multiple = multiple;
                self.pending = Some(Pending::Question {
                    q,
                    opts,
                    reply,
                    mode: AskMode::Choose,
                    typed: String::new(),
                });
                self.since = Instant::now();
                self.bell_pending = true;
                self.dirty = true;
                self.tick_spinner();
            }
            Ev::Config(new) => {
                self.cfg.reload_from(&new);
            }
            Ev::Retry { secs, attempt, of } => {
                self.status.retry = (secs > 0).then_some((secs, attempt, of));
                self.dirty = true;
            }
            Ev::Done(err) => {
                self.failed = err.is_some();
                if let Some(next) = self.agent_next.take() {
                    self.agent = next;
                }
                self.status.streaming = false;
                self.status.quiet_since = None;
                if let Some(start) = self.status.task_start.take() {
                    if self.verbosity != Verbosity::Low {
                        let (hit, miss, out) = self.status.task_usage;
                        let cost = self.task_cost(hit, miss, out);
                        self.push(Role::Thinking, task_line(start.elapsed(), self.status.steps, hit, miss, out, cost));
                    }
                }
                self.status.retry = None;
                if let Some(e) = err {
                    self.push(Role::Error, format!("{e} · Ctrl+R retry"));
                }
                self.dirty = true;
                // The next queued message starts, unless one is being edited or
                // the user stopped the turn: then the queue waits.
                let stopped = self.cancel.load(Ordering::Relaxed);
                // Steered too late for the turn: it starts the next one, ahead
                // of the queue. Its row is already in the transcript.
                let late: Vec<String> = self.steer.lock().map(|mut b| std::mem::take(&mut *b)).unwrap_or_default();
                if !late.is_empty() && stopped {
                    // Stopped: kept at the front of the queue, not lost.
                    self.queued.splice(0..0, late);
                } else if !late.is_empty() {
                    if let Some(tx) = self.worker.as_ref().map(|w| w.0.clone()) {
                        self.status.streaming = true;
                        self.begin_task();
                        let _ = tx.send(Cmd::Prompt(late.join("\n\n")));
                        return;
                    }
                }
                // Ended while a queued message is open: it goes on when closed.
                self.queue_due = self.queue_at.is_some() && !stopped;
                if self.queue_at.is_none() && !stopped && !self.queued.is_empty() {
                    let text = self.queued.remove(0);
                    if let Some(tx) = self.worker.as_ref().map(|w| w.0.clone()) {
                        self.start_turn(text, &tx);
                    }
                }
            }
        }
    }

    /// Key entry with chords. A bound key or chord runs its command. A key that starts
    /// a chord is held for a second key; if none follows in time, or the second key
    /// completes nothing, the held key does its own effect.
    fn handle_key(&mut self, key: Key, tx: &Sender<Cmd>) {
        if self.capturing.is_some() {
            return self.capture_key(key);
        }
        if let Some((first, held, _)) = self.chord_first.take() {
            // A prompt or picker opened while the key was held: the held key goes to it first.
            if self.pending.is_some() {
                self.handle_key_plain(held, tx);
                return self.handle_key(key, tx);
            }
            if let Some(second) = key_token(&key) {
                let chord = format!("{first}-{second}");
                if self.cfg.bindings.iter().any(|(c, _)| *c == chord) {
                    return self.run_bound(&chord, tx);
                }
            }
            self.handle_key_plain(held, tx);
            return self.handle_key(key, tx);
        }
        if self.pending.is_none() {
            if let Some(chord) = key_chord(&key) {
                if self.cfg.bindings.iter().any(|(c, _)| *c == chord) {
                    return self.run_bound(&chord, tx);
                }
                if starts_chord(&self.cfg.bindings, &chord) {
                    self.chord_first = Some((chord, key, Instant::now()));
                    return;
                }
            }
        }
        self.handle_key_plain(key, tx);
    }

    /// One key during a `/bind` capture. A chord is one or two keys, the first a Ctrl
    /// key. Enter fills the composer with `/bind <chord> ` for the command; Esc cancels.
    fn capture_key(&mut self, key: Key) {
        let Some(keys) = self.capturing.as_mut() else { return };
        match key {
            Key::Esc => {
                self.capturing = None;
                self.toast("binding cancelled");
            }
            Key::Enter => {
                let keys = self.capturing.take().unwrap_or_default();
                if keys.is_empty() {
                    self.toast("binding cancelled: no keys were pressed");
                } else {
                    self.input = format!("/bind {} ", keys.join(" "));
                    self.cursor = self.input.len();
                }
            }
            _ if keys.len() == 2 => self.toast_as("a chord has two keys; Enter binds it, Esc cancels", ToastVariant::Warning),
            _ => match capture_token(&key, keys.is_empty()) {
                Some(token) => keys.push(token),
                None => self.toast_as("a chord starts with a Ctrl key; a letter can only follow one", ToastVariant::Warning),
            },
        }
        self.dirty = true;
    }

    /// Run the command bound to `chord`. The composer draft is left as it is.
    fn run_bound(&mut self, chord: &str, tx: &Sender<Cmd>) {
        if let Some((_, command)) = self.cfg.bindings.iter().find(|(c, _)| c == chord).cloned() {
            self.run_command(command.trim_start_matches('/'), tx);
        }
    }

    /// Give a held chord key its own effect once the wait has passed.
    fn flush_chord(&mut self, tx: &Sender<Cmd>) {
        let due = matches!(&self.chord_first, Some((_, _, at)) if at.elapsed() >= CHORD_WAIT);
        if due {
            if let Some((_, held, _)) = self.chord_first.take() {
                self.handle_key_plain(held, tx);
            }
        }
    }

    fn handle_key_plain(&mut self, key: Key, tx: &Sender<Cmd>) {
        // Any key but Ctrl+D cancels a pending Ctrl+D quit.
        if !matches!(key, Key::Ctrl('d')) {
            self.quit_d_armed = None;
        }
        if matches!(key, Key::Ctrl('o')) && !matches!(self.pending, Some(Pending::Pick(_))) {
            self.go_next();
        } else {
            // A key that answers a prompt or starts a turn hands the session off.
            let asked = matches!(self.pending, Some(Pending::Confirm { .. } | Pending::Question { .. }));
            let (at, was_working) = (self.at, self.status.streaming);
            // Stopping is not answering: the view stays on this session.
            let interrupt = matches!(key, Key::Ctrl('c') | Key::Esc);
            self.handle_key_inner(key, tx);
            let handed = self.at == at
                && !interrupt
                && ((asked && self.pending.is_none()) || (!was_working && self.status.streaming));
            if handed && self.cfg.auto_next {
                if let Some(&i) = self.queue().first() {
                    let prompt = self.panes[i].as_ref().is_some_and(|p| p.pending.is_some());
                    let state = if prompt { "needs you" } else { "replied" };
                    self.show(i);
                    let note = format!("→ {}/{} {} · {state}", i + 1, self.panes.len(), title_of(&self.entries));
                    self.push(Role::Info, note);
                }
            }
        }
        self.sync_preview();
    }

    fn go_next(&mut self) {
        if self.next_waiting().is_none() {
            self.push(Role::Info, "nothing waiting");
        }
        self.dirty = true;
    }

    /// The open theme picker paints the screen in its highlighted theme; any
    /// close but Enter puts the starting theme back.
    fn sync_preview(&mut self) {
        let shown = match &self.pending {
            Some(Pending::Pick(p)) if p.kind == PickKind::Theme => {
                Some(p.selected().and_then(|i| crate::theme::by_name(&i.value)))
            }
            _ => None,
        };
        match shown {
            Some(choice) => {
                let start = *self.preview_from.get_or_insert(self.palette.theme);
                let theme = choice.unwrap_or(start);
                if !std::ptr::eq(theme, self.palette.theme) {
                    self.palette = self.palette.with_theme(theme);
                    self.dirty = true;
                }
            }
            None => {
                if let Some(start) = self.preview_from.take() {
                    self.palette = self.palette.with_theme(start);
                    self.dirty = true;
                }
            }
        }
    }

    fn handle_key_inner(&mut self, key: Key, tx: &Sender<Cmd>) {
        // A click replays what it lands on; anywhere else it does nothing.
        // Any key takes the mouse back, then does what it always does.
        if std::mem::take(&mut self.released) {
            self.mouse_seq = Some(MOUSE_ON);
            self.dirty = true;
        }
        // In a picker or prompt, Ctrl+Up and Ctrl+Down are the arrows they always were.
        let key = match key {
            Key::CtrlUp if self.pending.is_some() => Key::Up,
            Key::CtrlDown if self.pending.is_some() => Key::Down,
            key => key,
        };
        if self.prompt_step(&key) {
            return;
        }
        if matches!(key, Key::Ctrl('g')) {
            if self.cfg.mouse {
                self.released = true;
                self.mouse_seq = Some(MOUSE_OFF);
                self.dirty = true;
            }
            return;
        }
        // A click on the shown toast dismisses it, and the next one shows.
        if let (Key::Click(x, y), Some((row, first, last))) = (&key, self.toast_rect) {
            // The frame takes three rows: a click on any of them dismisses the toast.
            if self.status.toast.is_some() && (row..row + 3).contains(&(*y as usize)) && (first..=last).contains(&(*x as usize)) {
                self.next_toast();
                return;
            }
        }
        match key {
            Key::Drag(x, y) => {
                if let Some(d) = &mut self.drag {
                    (d.2, d.3) = (x, y);
                    self.dirty = true;
                }
                return;
            }
            Key::Release(x, y) => {
                if let Some((ax, ay, _, _)) = self.drag.take() {
                    self.dirty = true;
                    let text = selected_text(&self.shown, (ax, ay), (x, y));
                    if (ax, ay) != (x, y) && !text.is_empty() {
                        self.copy(text);
                    }
                }
                return;
            }
            Key::Click(x, y) => self.drag = Some((x, y, x, y)),
            _ => {}
        }
        let armed = std::mem::take(&mut self.armed);
        if armed {
            self.dirty = true;
        }
        if let Key::Click(x, y) = key {
            let (x, y) = (x as usize, y as usize);
            let hit = self.targets.iter().find(|t| t.0 == y && (t.1..=t.2).contains(&x));
            match hit.map(|t| t.3.clone()) {
                // A stray click must not allow a command for good.
                Some(Target::Key(Key::Char('a')))
                    if !armed && matches!(self.pending, Some(Pending::Confirm { .. })) =>
                {
                    self.armed = true;
                    self.dirty = true;
                }
                Some(Target::Key(k)) => self.handle_key_inner(k, tx),
                Some(Target::Copy(i, block)) => {
                    let text = &self.entries[i].text;
                    let text = match block {
                        Some(k) => crate::render::fences(text).into_iter().nth(k),
                        None => Some(text.clone()),
                    };
                    if let Some(text) = text {
                        self.copy(text);
                    }
                }
                Some(Target::Tool(i)) => self.toggle_row(i),
                Some(Target::Message(i)) => self.open_message_actions(i),
                Some(Target::Background) => self.open_background(),
                Some(Target::Row(i)) => {
                    if let Some(Pending::Pick(picker)) = &mut self.pending {
                        picker.index = i;
                        self.handle_key_inner(Key::Enter, tx);
                    }
                }
                None => {}
            }
            return;
        }
        // Unknown sequences do nothing, and must not answer a prompt.
        if matches!(key, Key::Unknown) {
            return;
        }
        // `?` on an empty composer shows the keys; `?` again closes them.
        if matches!(key, Key::Char('?')) {
            match &self.pending {
                None if self.input.is_empty() => {
                    self.open_keys();
                    return;
                }
                Some(Pending::Pick(p)) if p.kind == PickKind::Keys => {
                    self.pending = None;
                    self.dirty = true;
                    return;
                }
                _ => {}
            }
        }
        if matches!(key, Key::WheelUp | Key::WheelDown) {
            match &mut self.pending {
                Some(Pending::Pick(picker)) => {
                    picker.move_by(if matches!(key, Key::WheelUp) { -1 } else { 1 });
                    self.dirty = true;
                }
                Some(_) => {}
                None => self.scroll(if matches!(key, Key::WheelUp) { -3 } else { 3 }),
            }
            return;
        }
        // Ctrl+C never quits. It declines an open prompt, closes a picker with
        // its draft, clears a draft, or stops a running turn. Idle with an empty
        // composer it shows the hint for Ctrl+D.
        if matches!(key, Key::Ctrl('c')) {
            self.dirty = true;
            if self.queue_at.is_some() {
                // The editor closes; the message stays queued as it was.
                self.close_queued(tx);
                return;
            }
            if let Some(pending) = self.pending.take() {
                // A picker typed from the draft goes with its text.
                let picker = matches!(pending, Pending::Pick(_));
                self.answer(pending, Key::Esc, tx);
                if picker {
                    self.pending = None;
                    self.input.clear();
                    self.cursor = 0;
                }
            } else if !self.input.is_empty() {
                // A draft goes first, idle or mid-turn; a running turn goes on.
                self.input.clear();
                self.cursor = 0;
            } else if self.status.streaming {
                self.cancel.store(true, Ordering::Relaxed);
            } else {
                self.push(Role::Info, "Ctrl+D to quit");
            }
            return;
        }
        // Ctrl+D is the only quit key. With a picker or confirmation open it
        // exits at once, as it always has. With a draft it does nothing. On an
        // empty composer it exits at once when idle; while a turn runs, the first
        // press asks and a second within two seconds exits.
        if matches!(key, Key::Ctrl('d')) {
            self.dirty = true;
            if self.pending.is_some() {
                self.input.clear();
                self.cursor = 0;
                self.quit = true;
            } else if !self.input.is_empty() {
                // The draft stays; Ctrl+L clears the transcript, Ctrl+C clears the draft.
            } else if !self.status.streaming
                || self.quit_d_armed.is_some_and(|t| t.elapsed() < Duration::from_secs(2))
            {
                // Idle exits at once; a running turn exits on a second press in the window.
                self.quit = true;
            } else {
                self.quit_d_armed = Some(Instant::now());
                self.push(Role::Info, "Ctrl+D again to quit");
            }
            return;
        }
        if let Key::Paste(text) = &key {
            return self.paste(text.clone(), tx);
        }
        if let Some(s) = self.status.suggestion.take() {
            // Right or Enter takes it into the draft; Enter never sends it.
            if matches!(key, Key::Right | Key::Enter)
                && self.input.is_empty()
                && self.pending.is_none()
            {
                self.cursor = s.len();
                self.input = s;
                self.dirty = true;
                return;
            }
            self.dirty = true;
        }
        if let Some(pending) = self.pending.take() {
            self.answer(pending, key, tx);
            return;
        }
        // A clipboard image comes first; it leaves the draft and selection alone.
        if matches!(key, Key::Ctrl('v')) && self.paste_image(tx, &crate::images::dir()) {
            return;
        }
        // An edit consumes the selection; anything but a Shift move clears it.
        if !matches!(key, Key::Select(_) | Key::SelectWord(_)) {
            if let Some((from, to)) = self.selection() {
                let paste = matches!(key, Key::Ctrl('v')) && !self.clip.is_empty();
                let removes = matches!(key, Key::Backspace | Key::Delete | Key::DeleteWord(_) | Key::Ctrl('w'));
                if removes || paste || matches!(key, Key::Char(_) | Key::Newline) {
                    self.follow_tail();
                    self.input.replace_range(from..to, "");
                    self.cursor = from;
                    self.anchor = None;
                    if removes {
                        self.sync_menu();
                        self.dirty = true;
                        return;
                    }
                }
            }
            self.anchor = None;
        }

        match key {
            // Ctrl+P opens the command palette: the slash picker's list, with no `/` prefix,
            // and only on an empty composer, so a draft is never covered.
            Key::Ctrl('p') if self.input.is_empty() => {
                self.pending = Some(Pending::Pick(Picker::new("commands", command_items(&self.cfg.bindings), PickKind::Command)));
                self.dirty = true;
            }
            Key::Select(m) => {
                self.anchor.get_or_insert(self.cursor);
                self.move_caret(m);
            }
            Key::SelectWord(m) => {
                self.anchor.get_or_insert(self.cursor);
                self.cursor = word_edge(&self.input, self.cursor, m == Move::Right);
                self.dirty = true;
            }
            Key::Word(_) | Key::Ctrl('a' | 'u' | 'k' | 'w') | Key::DeleteWord(_) | Key::Delete => {
                let before = self.input.len();
                edit_line(&mut self.input, &mut self.cursor, &key, "");
                if self.input.len() != before {
                    self.follow_tail();
                    self.sync_menu();
                }
                self.dirty = true;
            }
            Key::Ctrl('s') => {
                // In the queue editor, Ctrl+S sends the open message. Elsewhere
                // it steers during a turn and sends when idle; an empty draft
                // does nothing.
                if self.queue_at.is_some() {
                    self.send_queued(tx);
                } else {
                    self.submit(tx, true);
                }
                self.dirty = true;
            }
            Key::Ctrl('n') if self.panes.len() > 1 => {
                let n = self.panes.len();
                self.show((self.at + 1) % n);
            }
            Key::Ctrl('t') => self.run_command("think", tx),
            Key::Ctrl('r') => self.retry(tx),
            Key::Ctrl('e') => {
                self.toggle_tool();
                self.dirty = true;
            }
            Key::Ctrl('v') if !self.clip.is_empty() => {
                self.follow_tail();
                let clip = self.clip.clone();
                self.input.insert_str(self.cursor, &clip);
                self.cursor += clip.len();
                self.sync_menu();
            }
            Key::Ctrl('l') => {
                self.clear_entries();
                self.follow_tail();
                self.dirty = true;
            }
            Key::Char(c) => {
                self.follow_tail();
                self.input.insert(self.cursor, c);
                self.cursor += c.len_utf8();
                self.sync_menu();
            }
            Key::Backspace => {
                if self.cursor > 0 {
                    self.follow_tail();
                    let prev = previous_boundary(&self.input, self.cursor);
                    self.input.replace_range(prev..self.cursor, "");
                    self.cursor = prev;
                    self.sync_menu();
                } else if self.input.is_empty() {
                    // Nothing left to delete: the last attached image goes.
                    let _ = tx.send(Cmd::Detach);
                }
            }
            Key::Left => self.move_caret(Move::Left),
            Key::Right => self.move_caret(Move::Right),
            Key::Home => self.move_caret(Move::Home),
            Key::End => self.move_caret(Move::End),
            Key::PageUp => {
                self.follow = false;
                self.top = self.top.saturating_sub(self.page());
                self.dirty = true;
            }
            Key::PageDown => {
                self.top = self.top.saturating_add(self.page());
                if self.top >= self.max_top {
                    self.follow_tail();
                }
                self.dirty = true;
            }
            Key::Up => {
                let rows = self.draft_rows_now();
                let (row, col) = self.drawn_caret(&rows);
                if row > 0 {
                    self.cursor = self.drawn_at(&rows, row - 1, col, true);
                    self.dirty = true;
                } else if let Some(i) = self.queue_at {
                    // Older queued messages, then history.
                    let kept = self.save_queued(tx, false);
                    match kept.unwrap_or(i).checked_sub(1).filter(|&o| o < self.queued.len()) {
                        Some(o) => self.open_queued(o),
                        None => {
                            if !self.history.is_empty() {
                                let last = self.history.len() - 1;
                                self.hist_pos = Some(last);
                                self.input = self.history[last].clone();
                                self.cursor = self.input.len();
                            }
                            // Left the queue: a turn that ended meanwhile goes on.
                            self.release_queue(tx);
                        }
                    }
                } else if self.input.is_empty() && self.hist_pos.is_none() && !self.queued.is_empty() {
                    self.open_queued(self.queued.len() - 1);
                } else if !self.history.is_empty() {
                    let pos = match self.hist_pos {
                        None => self.history.len() - 1,
                        Some(0) => 0,
                        Some(p) => p - 1,
                    };
                    self.hist_pos = Some(pos);
                    self.input = self.history[pos].clone();
                    self.cursor = self.input.len();
                    self.dirty = true;
                }
            }
            Key::Down => {
                let rows = self.draft_rows_now();
                let (row, col) = self.drawn_caret(&rows);
                if row + 1 < rows.len() {
                    self.cursor = self.drawn_at(&rows, row + 1, col, false);
                    self.dirty = true;
                } else if let Some(i) = self.queue_at {
                    // Newer queued messages, then an empty draft.
                    let next = match self.save_queued(tx, false) {
                        Some(i) => i + 1,
                        None => i,
                    };
                    if next < self.queued.len() {
                        self.open_queued(next);
                    } else {
                        self.release_queue(tx);
                    }
                } else if let Some(p) = self.hist_pos {
                    if p + 1 < self.history.len() {
                        self.hist_pos = Some(p + 1);
                        self.input = self.history[p + 1].clone();
                    } else {
                        self.hist_pos = None;
                        self.input.clear();
                    }
                    self.cursor = self.input.len();
                    self.dirty = true;
                }
            }
            // Tab on an empty draft cycles the agent. Tab on a `/` draft
            // completes the command; any other draft is left alone.
            Key::Tab => {
                if self.input.is_empty() {
                    self.cycle_agent(tx);
                } else {
                    self.sync_menu();
                }
            }
            // Shift+Tab and Ctrl+B step through the permission modes.
            Key::BackTab | Key::Ctrl('b') => self.cycle_mode(tx),
            Key::Esc => {
                if self.queue_at.is_some() {
                    // Leaving the editor does not swallow the stop.
                    self.close_queued(tx);
                }
                if self.status.streaming {
                    self.cancel.store(true, Ordering::Relaxed);
                }
                self.dirty = true;
            }
            Key::Ctrl('x') if self.queue_at.is_some() => self.delete_queued(tx),
            Key::Enter => self.submit(tx, false),
            Key::Newline => {
                self.follow_tail();
                self.input.insert(self.cursor, '\n');
                self.cursor += 1;
                self.dirty = true;
            }
            _ => {}
        }
    }

    /// Show or hide the full arguments and output of the last tool call.
    /// Expand every tool row of the latest turn, or collapse them all when
    /// none is collapsed.
    fn toggle_tool(&mut self) {
        let expand = self.done.iter().chain(&self.tool).any(|r| !r.expanded);
        for row in &mut self.done {
            row.expanded = expand;
            if let Some(entry) = self.entries.get_mut(row.index) {
                entry.text = tool_row_text(row, self.verbosity);
            }
        }
        self.expand_newest(expand);
    }

    /// Toggle the one kept tool row at entry `index`, as a click does.
    fn toggle_row(&mut self, index: usize) {
        if let Some(row) = self.done.iter_mut().find(|r| r.index == index) {
            row.expanded = !row.expanded;
            if let Some(entry) = self.entries.get_mut(index) {
                entry.text = tool_row_text(row, self.verbosity);
            }
        } else if let Some(row) = self.tool.as_ref().filter(|r| r.index == index) {
            let expand = !row.expanded;
            self.expand_newest(expand);
        }
    }

    /// The newest row, whose diff can still grow, as it is last on screen.
    fn expand_newest(&mut self, expand: bool) {
        let Some(mut row) = self.tool.take() else {
            return;
        };
        row.expanded = expand;
        let text = tool_row_text(&row, self.verbosity);
        if let Some(entry) = self.entries.get_mut(row.index) {
            entry.text = text;
        }
        if let (Some(start), true) = (row.detail_start, !row.detail.is_empty()) {
            if start + row.detail_count == self.entries.len() {
                self.entries.truncate(start);
                let lines = if row.expanded {
                    row.detail.lines().map(str::to_string).collect()
                } else {
                    preview_detail(&row.detail)
                };
                row.detail_count = lines.len();
                self.push_diffs(lines, &args_ext(&row.args));
            }
        }
        self.tool = Some(row);
    }

    fn agent_items(&self) -> Vec<PickItem> {
        self.agents
            .iter()
            .map(|(name, about)| PickItem {
                label: name.clone(),
                value: name.clone(),
                desc: mark_current(name == &self.agent, about),
                actions: Vec::new(),
            })
            .collect()
    }

    fn model_items(&self) -> Vec<PickItem> {
        let current = self.cfg.model.clone();
        let default = self.cfg.provider.profile().model.to_string();
        let active = self.cfg.active_name.clone();
        // The active provider's own models: the current one, its default, and
        // the list it reported. Every row names the provider. The recents file
        // records names without a provider, so it is not listed here; the
        // provider-model picker still offers it.
        let mut names = vec![current.clone(), default.clone()];
        names.extend(self.available_models.iter().cloned());
        let mut items: Vec<PickItem> = Vec::new();
        for name in names {
            let value = format!("{active}::{name}");
            if name.is_empty() || items.iter().any(|i| i.value == value) {
                continue;
            }
            let desc = if name == default { format!("{active}, default") } else { active.clone() };
            items.push(PickItem {
                label: name.clone(),
                desc: mark_current(name == current, &desc),
                value,
                actions: Vec::new(),
            });
        }
        // Every provider's models, each row naming its provider. Choosing one
        // switches to that provider as well.
        let mut providers: Vec<(String, Vec<String>)> = Vec::new();
        // A built-in provider is listed only when it is configured (its key is
        // set, or it needs none) and not switched off. The active one always
        // stays, so the session's own model is never hidden.
        for provider in [
            crate::providers::Provider::DeepSeek,
            crate::providers::Provider::OpenAi,
            crate::providers::Provider::Anthropic,
            crate::providers::Provider::Gemini,
            crate::providers::Provider::Ollama,
            crate::providers::Provider::Custom,
        ] {
            let name = format!("{provider:?}").to_lowercase();
            let usable = self.cfg.provider_listed(provider, crate::config::key_lookup());
            if usable {
                providers.push((name, vec![provider.profile().model.to_string()]));
            }
        }
        for named in &self.cfg.named {
            if named.name != active && self.cfg.provider_disabled(&named.name) {
                continue;
            }
            providers.push((named.name.clone(), named.offered_models()));
        }
        for (provider, models) in providers {
            for model in models {
                let value = format!("{provider}::{model}");
                if items.iter().any(|i| i.value == value) {
                    continue;
                }
                let current_pair = provider == self.cfg.active_name && model == current;
                items.push(PickItem {
                    label: model.clone(),
                    desc: mark_current(current_pair, &provider),
                    value,
                    actions: Vec::new(),
                });
            }
        }
        // Favourites go first, each keeping its catalog order. `f` toggles them.
        let favourites = load_favourites(&self.favourites_path());
        let (starred, rest): (Vec<PickItem>, Vec<PickItem>) =
            items.into_iter().partition(|i| favourites.contains(&i.value));
        let mut items: Vec<PickItem> = starred;
        items.extend(rest);
        for item in &mut items {
            item.actions = vec![('f', "favourite")];
            if favourites.contains(&item.value) {
                item.desc = if item.desc.is_empty() { "★".into() } else { format!("★ {}", item.desc) };
            }
        }
        items
    }

    /// Where favourite models are kept: beside the recent-models file.
    fn favourites_path(&self) -> std::path::PathBuf {
        self.models_path.with_file_name("favourite-models")
    }

    /// Every skill on disk and every switched-off one, each marked on or off.
    fn skill_items(&self) -> Vec<PickItem> {
        let mut found: Vec<(String, String)> = crate::store::load_skills(&self.cfg, &self.root)
            .into_iter()
            .map(|s| (s.name, s.description))
            .collect();
        for name in &self.cfg.disabled_skills {
            if !found.iter().any(|(n, _)| n == name) {
                found.push((name.clone(), "switched off".to_string()));
            }
        }
        found.sort();
        found
            .into_iter()
            .map(|(name, about)| {
                let state = if self.cfg.skill_disabled(&name) { "off" } else { "on" };
                PickItem {
                    label: name.clone(),
                    desc: format!("{state} · {about}"),
                    value: name,
                    actions: Vec::new(),
                }
            })
            .collect()
    }

    fn theme_items(&self) -> Vec<PickItem> {
        let current = self.palette.theme_name();
        crate::theme::names()
            .into_iter()
            .map(|name| PickItem {
                label: name.to_string(),
                value: name.to_string(),
                desc: mark_current(name == current, ""),
                actions: Vec::new(),
            })
            .collect()
    }

    fn mode_items(&self) -> Vec<PickItem> {
        let current = self.cfg.live_permissions().as_str();
        [
            ("normal", "unlisted commands ask"),
            ("auto", "builds, tests and local git run"),
            ("strict", "every action asks"),
            ("yolo", "never asks; deny list holds"),
        ]
        .into_iter()
        .map(|(name, about)| PickItem {
            label: name.into(),
            value: name.into(),
            desc: mark_current(name == current, about),
            actions: Vec::new(),
        })
        .chain(self.allows.iter().map(|(shape, always)| PickItem {
            label: shape.clone(),
            value: format!("allow:{shape}"),
            desc: if *always { "always" } else { "session" }.into(),
            actions: vec![('r', "revoke")],
        }))
        .chain(std::iter::once(PickItem {
            label: "add a rule".into(),
            value: "add-rule".into(),
            desc: "a".into(),
            actions: vec![('a', "add")],
        }))
        .chain(
            self.recent
                .iter()
                .rev()
                .filter(|(s, _)| !self.allows.iter().any(|(a, _)| a == s))
                .take(5)
                .map(|(shape, allowed)| PickItem {
                    label: shape.clone(),
                    value: format!("asked:{shape}"),
                    desc: if *allowed { "asked · allowed" } else { "asked · declined" }.into(),
                    actions: vec![('a', "allow")],
                }),
        )
        .collect()
    }

    /// Step to the next permission mode. It applies at once.
    fn cycle_mode(&mut self, tx: &Sender<Cmd>) {
        use crate::config::Permissions::*;
        let next = match self.cfg.live_permissions() {
            Normal => "auto",
            Auto => "yolo",
            Yolo => "strict",
            Strict => "normal",
        };
        self.set_mode(next, tx);
        self.dirty = true;
    }

    /// Set the session's mode, applied before the worker sees it.
    fn set_mode(&mut self, name: &str, tx: &Sender<Cmd>) {
        match crate::config::Permissions::parse(name) {
            Ok(mode) => {
                self.cfg.set_permissions(mode);
                let _ = tx.send(Cmd::SetPermissions(mode));
                self.push(Role::Info, crate::perm::mode_line(mode));
            }
            Err(_) => self.push(Role::Error, format!("unknown mode {name}; use {}", crate::config::modes_phrase())),
        }
    }

    /// The effort levels, the current one marked.
    fn effort_items(&self) -> Vec<PickItem> {
        let now = self.cfg.effort.clone().unwrap_or_else(|| "default".into());
        ["default", "low", "medium", "high"]
            .iter()
            .map(|level| PickItem {
                label: level.to_string(),
                value: level.to_string(),
                desc: mark_current(*level == now, ""),
                actions: Vec::new(),
            })
            .collect()
    }

    /// The OpenSpec change folders under the session root.
    fn change_items(&self) -> Vec<PickItem> {
        crate::store::change_names(&self.root)
            .into_iter()
            .map(|name| PickItem { label: name.clone(), value: name, desc: String::new(), actions: Vec::new() })
            .collect()
    }

    fn verbosity_items(&self) -> Vec<PickItem> {
        Verbosity::ALL
            .iter()
            .map(|(level, about)| PickItem {
                label: level.as_str().into(),
                value: level.as_str().into(),
                desc: mark_current(*level == self.verbosity, about),
                actions: Vec::new(),
            })
            .collect()
    }

    fn provider_items(&self) -> Vec<PickItem> {
        let mut items = Vec::new();
        for provider in [
            crate::providers::Provider::DeepSeek,
            crate::providers::Provider::OpenAi,
            crate::providers::Provider::Anthropic,
            crate::providers::Provider::Gemini,
            crate::providers::Provider::Ollama,
            crate::providers::Provider::Custom,
        ] {
            let name = format!("{provider:?}").to_lowercase();
            let profile = provider.profile();
            // A built-in that needs no key is hidden until it is switched on.
            if profile.key_var.is_none() && !self.cfg.provider_opted_in(&name) && name != self.cfg.active_name {
                continue;
            }
            let about = format!("{}  {}", profile.base_url, profile.model);
            // Several providers can be active at once, so a row shows its state
            // rather than a current marker. Switched off wins over unconfigured:
            // an off provider is not offered at all.
            let state = if self.cfg.provider_disabled(&name) {
                "off"
            } else if self.cfg.provider_configured(provider, crate::config::key_lookup()) {
                "active"
            } else {
                "no key"
            };
            items.push(PickItem {
                desc: format!("{about} · {state}"),
                label: name.clone(),
                value: name.clone(),
                actions: vec![('u', "use"), ('e', "configure"), ('x', "delete"), ('n', "new")],
            });
        }
        let lookup = crate::config::key_lookup();
        for profile in &self.cfg.named {
            // A named profile has a key when it needs none, stores one, or its key variable is set.
            let keyed = profile.key_env.is_empty()
                || !profile.api_key.trim().is_empty()
                || lookup(&profile.key_env).is_some_and(|v| !v.trim().is_empty());
            let state = if self.cfg.provider_disabled(&profile.name) {
                "off"
            } else if keyed {
                "active"
            } else {
                "no key"
            };
            items.push(PickItem {
                label: profile.name.clone(),
                value: profile.name.clone(),
                desc: format!("{}  {}  {} · {state}", profile.base, profile.model, profile.dialect),
                actions: vec![('u', "use"), ('e', "configure"), ('x', "delete"), ('n', "new")],
            });
        }
        items
    }

    /// The picker for a command argument, the composer prefix it mirrors, and
    /// the text that starts as its filter.
    /// The newest twenty sessions, grouped by day, with their row actions.
    fn session_picker(&self) -> Picker {
        let (title, items, tags) = self.session_items(false);
        let mut picker = Picker::new(title, items, PickKind::Session);
        picker.tags = tags;
        picker
    }

    /// The session rows: the newest twenty, each under a heading for the local
    /// day of its last activity. With `here`, only the sessions in this
    /// directory. Returns the title, the rows, and each row's change name.
    fn session_items(&self, here: bool) -> (String, Vec<PickItem>, Vec<(String, String)>) {
        let now = now_secs();
        let mut listing = crate::store::Log::listing(&self.sessions_dir);
        if here {
            let root = self.root.display().to_string();
            listing.retain(|m| m.cwd == root);
        }
        listing.truncate(20);
        let tags = change_tags(&listing);
        let mut items: Vec<PickItem> = Vec::new();
        let mut day = None;
        for m in &listing {
            let key = crate::store::local_day(m.updated);
            if day != Some(key) {
                day = Some(key);
                items.push(PickItem {
                    label: crate::store::day_heading(m.updated, now),
                    value: format!("{HEADING}{}:{}", key.0, key.1),
                    actions: Vec::new(),
                    desc: String::new(),
                });
            }
            items.push(session_item(m, now));
        }
        mark_rows(&mut items, &self.session_marks());
        // The title row draws this as the `search sessions` prompt, with no count.
        (SESSION_TITLE.into(), items, tags)
    }

    /// Sessions whose text mentions `query`, each row ending in a snippet.
    fn search_picker(&self, query: &str) -> Picker {
        let now = now_secs();
        let found = crate::store::search(&self.sessions_dir, query, 20);
        let metas: Vec<crate::store::Meta> = found.iter().map(|(m, _)| m.clone()).collect();
        let tags = change_tags(&metas);
        let mut items = found
            .into_iter()
            .map(|(mut m, snippet)| {
                m.title = snippet;
                session_item(&m, now)
            })
            .collect::<Vec<_>>();
        mark_rows(&mut items, &self.session_marks());
        let mut picker = Picker::new(format!("search \"{}\"", query.trim()), items, PickKind::Session);
        picker.tags = tags;
        // A search lists what it found, so the directory filter does not apply.
        picker.shared.retain(|(key, _)| *key != 'a');
        picker
    }

    /// The value a picker of this kind should open on.
    fn current_value(&self, kind: PickKind) -> String {
        match kind {
            PickKind::Agent => self.agent.clone(),
            PickKind::Model => self.cfg.model.clone(),
            PickKind::Theme => self.palette.theme_name().to_string(),
            PickKind::Verbosity => self.verbosity.as_str().into(),
            PickKind::Provider => self.cfg.active_name.clone(),
            PickKind::Mode => self.cfg.live_permissions().as_str().into(),
            _ => String::new(),
        }
    }

    /// A value picker that opens with the current entry highlighted.
    fn value_picker(&self, title: impl Into<String>, items: Vec<PickItem>, kind: PickKind) -> Picker {
        let mut picker = Picker::new(title, items, kind);
        let current = self.current_value(kind);
        picker.index = picker.items.iter().position(|i| i.value == current).unwrap_or(0);
        picker
    }

    fn argument_picker(&self, word: &str, rest: &str) -> Option<(Picker, String, String)> {
        let simple = |title: &str, items: Vec<PickItem>, kind: PickKind| {
            (
                self.value_picker(title, items, kind),
                format!("/{word} "),
                rest.to_string(),
            )
        };
        match word {
            "agent" => Some(simple("agent", self.agent_items(), PickKind::Agent)),
            "model" => Some(simple("model", self.model_items(), PickKind::Model)),
            "theme" => Some(simple("theme", self.theme_items(), PickKind::Theme)),
            "mode" => Some(simple("mode", self.mode_items(), PickKind::Mode)),
            "verbosity" => Some(simple(
                "verbosity",
                self.verbosity_items(),
                PickKind::Verbosity,
            )),
            "provider" => {
                let verb = rest.split_whitespace().next().unwrap_or("");
                match verb {
                    "" => Some((
                        self.value_picker("provider", self.provider_items(), PickKind::Provider),
                        "/provider ".into(),
                        String::new(),
                    )),
                    "use" | "edit" | "delete" => Some((
                        Picker::new(
                            format!("provider {verb}"),
                            self.provider_items(),
                            PickKind::Provider,
                        ),
                        format!("/provider {verb} "),
                        rest.strip_prefix(verb).unwrap_or("").trim_start().to_string(),
                    )),
                    _ => None,
                }
            }
            "effort" => Some(simple("effort", self.effort_items(), PickKind::Effort)),
            "change" => Some(simple("change", self.change_items(), PickKind::Change)),
            "skill" => Some(simple("skill", self.skill_items(), PickKind::SkillName)),
            "sessions" => Some((self.session_picker(), "/sessions ".into(), rest.to_string())),
            "editor" => {
                let mut picker = Picker::new("editor", Vec::new(), PickKind::Editor);
                picker.root = self.root.canonicalize().unwrap_or_else(|_| self.root.clone());
                Some((picker, "/editor ".into(), rest.to_string()))
            }
            "cd" if rest.is_empty() => Some((
                Picker::browse("cd", PickKind::Dir, &self.root),
                String::new(),
                String::new(),
            )),
            "image" if rest.is_empty() => Some((
                Picker::browse("image", PickKind::Image, &self.root),
                String::new(),
                String::new(),
            )),
            _ => None,
        }
    }

    /// The actions of a sent message at entry `i`: Jump, Revert, Copy, and Fork, with Jump highlighted.
    fn open_message_actions(&mut self, i: usize) {
        let item = |label: &str, desc: &str| PickItem { label: label.into(), value: label.into(), desc: desc.into(), actions: Vec::new() };
        let items = vec![
            item("Jump", "scroll to this message"),
            item("Revert", "undo the file edits from here on"),
            item("Copy", "copy the message text"),
            item("Fork", "start a new session up to here"),
        ];
        self.message_at = Some(i);
        self.pending = Some(Pending::Pick(Picker::new("message", items, PickKind::Message)));
        self.dirty = true;
    }

    /// The Revert confirmation: No first, then Yes, which names what a revert leaves alone.
    fn open_revert(&mut self) {
        let items = vec![
            PickItem { label: "No".into(), value: "no".into(), desc: "keep everything".into(), actions: Vec::new() },
            PickItem {
                label: "Yes".into(),
                value: "yes".into(),
                desc: "restore the files edited from here on and remove the messages; shell changes are not reverted".into(),
                actions: Vec::new(),
            },
        ];
        self.pending = Some(Pending::Pick(Picker::new("revert", items, PickKind::Revert)));
        self.dirty = true;
    }

    /// The user message's ordinal among the user messages before entry `i`: what the worker counts.
    fn user_ordinal(&self, i: usize) -> usize {
        self.entries[..i].iter().filter(|e| e.role == Role::User).count()
    }

    /// The Background modal: each running child agent, then each running job, or a line that nothing runs.
    fn open_background(&mut self) {
        self.bg_back = false;
        let items = self.background_items();
        self.pending = Some(Pending::Pick(Picker::new("background", items, PickKind::Background)));
        self.dirty = true;
    }

    /// The Background rows now: a child agent's name, its step, its elapsed time, and its last output line; a job's
    /// command, its elapsed time, and its last output line.
    fn background_items(&self) -> Vec<PickItem> {
        let mut items: Vec<PickItem> = self
            .children_run
            .iter()
            .map(|c| PickItem {
                label: c.name.clone(),
                value: format!("agent:{}", c.call),
                desc: format!("{} · {}s · {}", c.step, c.started.elapsed().as_secs(), c.lines.last().cloned().unwrap_or_default()),
                actions: Vec::new(),
            })
            .collect();
        items.extend(self.job_rows.iter().map(|j| PickItem {
            label: j.command.clone(),
            value: format!("job:{}", j.id),
            desc: format!("{}s · {}", j.elapsed, j.last),
            actions: Vec::new(),
        }));
        if items.is_empty() {
            items.push(PickItem { label: "nothing is running".into(), value: String::new(), desc: String::new(), actions: Vec::new() });
        }
        items
    }

    /// Rebuild the open Background list from the running work, keeping its highlight where it can.
    fn refresh_background(&mut self) {
        let items = self.background_items();
        if let Some(Pending::Pick(picker)) = &mut self.pending {
            if picker.kind == PickKind::Background {
                picker.items = items;
                picker.index = picker.index.min(picker.items.len().saturating_sub(1));
                self.dirty = true;
            }
        }
    }

    /// Track a child agent's start, steps, output, and end.
    fn child_event(&mut self, event: crate::agent::ChildEvent) {
        use crate::agent::ChildEvent;
        match event {
            ChildEvent::Start { call, name } => self.children_run.push(ChildRow { call, name, step: String::new(), started: std::time::Instant::now(), lines: Vec::new() }),
            ChildEvent::Step { call, step } => {
                if let Some(row) = self.children_run.iter_mut().find(|c| c.call == call) {
                    row.step = step.clone();
                    row.lines.push(format!("▸ {step}"));
                }
            }
            ChildEvent::Output { call, line } => {
                if let Some(row) = self.children_run.iter_mut().find(|c| c.call == call) {
                    row.lines.push(format!("  {line}"));
                }
            }
            ChildEvent::End { call } => self.children_run.retain(|c| c.call != call),
        }
    }

    /// The transcript indices of the sent user messages, oldest first.
    fn user_entries(&self) -> Vec<usize> {
        self.entries.iter().enumerate().filter(|(_, e)| e.role == Role::User).map(|(i, _)| i).collect()
    }

    /// Prompt navigation keys, handled before the rest. Returns true when the key is used up.
    /// Ctrl+Up and Ctrl+Down step through sent messages; Enter on an empty draft opens the
    /// navigated message's actions; Esc leaves navigation without cancelling a turn. Any other
    /// key leaves it and then does what it always does. Nothing here runs while a prompt or
    /// picker is open.
    fn prompt_step(&mut self, key: &Key) -> bool {
        if self.pending.is_some() {
            return false;
        }
        // A navigated message that was cut from the transcript is not navigated any more.
        if let Some(i) = self.prompt_nav {
            if self.entries.get(i).is_none_or(|e| e.role != Role::User) {
                self.prompt_nav = None;
                self.dirty = true;
            }
        }
        match key {
            Key::CtrlUp => self.step_prompt(false),
            Key::CtrlDown => self.step_prompt(true),
            // The queued-message editor keeps its own Enter.
            Key::Enter if self.prompt_nav.is_some() && self.input.is_empty() && self.queue_at.is_none() => {
                let i = self.prompt_nav.take().unwrap_or(0);
                self.dirty = true;
                self.open_message_actions(i);
            }
            Key::Esc if self.prompt_nav.is_some() => {
                self.prompt_nav = None;
                self.dirty = true;
            }
            // Keys that are not a press of their own keep the navigation.
            Key::Unknown | Key::Drag(..) | Key::Release(..) => return false,
            _ => {
                if self.prompt_nav.take().is_some() {
                    self.dirty = true;
                }
                return false;
            }
        }
        true
    }

    /// Move the navigation one sent message older (`down` false) or newer (`down` true).
    fn step_prompt(&mut self, down: bool) {
        let prompts = self.user_entries();
        if prompts.is_empty() {
            return;
        }
        match (self.prompt_nav, down) {
            (None, false) => self.prompt_nav = prompts.last().copied(),
            (None, true) => {}
            (Some(cur), false) => {
                if let Some(&older) = prompts.iter().rev().find(|&&i| i < cur) {
                    self.prompt_nav = Some(older);
                }
            }
            (Some(cur), true) => match prompts.iter().find(|&&i| i > cur) {
                Some(&newer) => self.prompt_nav = Some(newer),
                None => {
                    // Past the newest message: leave navigation and follow the end.
                    self.prompt_nav = None;
                    self.follow_tail();
                    self.dirty = true;
                    return;
                }
            },
        }
        if let Some(i) = self.prompt_nav {
            self.jump_to(i);
        }
        self.dirty = true;
    }

    /// The status line text while navigating: which sent message is on, and the keys.
    fn prompt_nav_status(&self) -> Option<String> {
        let i = self.prompt_nav?;
        let prompts = self.user_entries();
        let n = prompts.iter().position(|&p| p == i)? + 1;
        Some(format!(" prompt {n}/{} · Enter actions · Ctrl+↑↓ move · Esc leave", prompts.len()))
    }

    /// Scroll the transcript so entry `i` is at its top, and stop following the end.
    fn jump_to(&mut self, i: usize) {
        let row: usize = self.drawn.iter().take(i).map(|slot| slot.1.len()).sum();
        self.follow = false;
        self.top = row;
        self.dirty = true;
    }

    /// A scrollable viewer: each line of `text` is a row, and Enter or Esc closes it.
    fn viewer(title: &str, text: &str) -> Picker {
        let items = text
            .lines()
            .map(|line| {
                let plain = unpaint(line);
                PickItem { label: plain.clone(), value: plain, desc: String::new(), actions: Vec::new() }
            })
            .collect();
        Picker::new(title, items, PickKind::Help)
    }

    fn sync_menu(&mut self) {
        if self.input.starts_with('/') {
            let sans = self.input[1..].to_string();
            let Some((word, rest)) = sans.split_once(' ') else {
                self.open_commands(sans);
                return;
            };
            // A value list opens after a command that has one. Free-text
            // arguments stay in the composer, where an `@` may open its menu.
            if let Some((mut picker, prefix, filter)) = self.argument_picker(word, rest) {
                picker.filter = filter;
                if !prefix.is_empty() {
                    picker.prefix = Some(prefix);
                }
                if picker.kind == PickKind::Editor {
                    self.sync_editor_picker(picker);
                } else {
                    self.pending = Some(Pending::Pick(picker));
                }
                self.dirty = true;
                return;
            }
        }
        self.sync_mention();
    }

    /// Update the path filter without reading the directory again for each letter.
    fn sync_editor_picker(&mut self, mut picker: Picker) {
        let Some(path) = self.input.strip_prefix("/editor ") else {
            self.sync_menu();
            return;
        };
        let (parent, _) = editor_path_parts(path);
        let dir = picker.root.join(parent);
        if picker.current != dir {
            picker.items.clear();
            if let Some(path) = dir.canonicalize().ok().filter(|path| path.starts_with(&picker.root) && path.is_dir()) {
                picker.items = browse_items(&path, &picker.root, Listing::Editor);
                picker.items.insert(0, PickItem {
                    label: "./".into(),
                    value: path.display().to_string(),
                    desc: String::new(),
                    actions: Vec::new(),
                });
            }
            picker.current = dir;
        }
        picker.filter = path.to_string();
        picker.reset();
        self.pending = Some(Pending::Pick(picker));
        self.dirty = true;
    }

    /// Open, move, or close the `@` menu from the draft. It is open while the
    /// text from an `@` to the caret is one word, and closes when a space breaks it.
    fn sync_mention(&mut self) {
        let open = match self.pending.take() {
            Some(Pending::Pick(picker)) if picker.kind == PickKind::Mention => Some(picker),
            // Another picker or prompt keeps its keys; the draft waits.
            Some(other) => {
                self.pending = Some(other);
                return;
            }
            None => None,
        };
        if let Some((at, filter)) = mention_at(&self.input, self.cursor) {
            let mut picker = match open {
                Some(picker) if picker.at == Some(at) => picker,
                _ => self.mention_picker(at),
            };
            let folder = mention_folder(&filter).map(|(dir, name)| (dir.to_string(), name.to_string()));
            match folder {
                // A folder that is named shows its own filter. A climb past the
                // reach names nothing, so the listing stays where it is.
                Some((dir, name)) if picker.go_to(&dir) || climbs(&dir) => {
                    picker.filter = name;
                }
                _ => {
                    // Other text is a search of the session root, so a listing
                    // left in a folder goes back to it.
                    if picker.current != picker.root {
                        picker.current = picker.root.clone();
                        picker.reload();
                    }
                    picker.filter = filter;
                }
            }
            picker.reset();
            self.pending = Some(Pending::Pick(picker));
        }
        self.dirty = true;
    }

    /// A new `@` menu at the session root, with the skills first.
    fn mention_picker(&self, at: usize) -> Picker {
        let root = self.root.canonicalize().unwrap_or_else(|_| self.root.clone());
        let mut picker = Picker::new("mention", Vec::new(), PickKind::Mention);
        picker.skills = crate::store::load_skills(&self.cfg, &self.root)
            .into_iter()
            .map(|skill| PickItem {
                label: skill.name.clone(),
                value: format!("{SKILL_PREFIX}{}", skill.name),
                desc: skill.description,
                actions: Vec::new(),
            })
            .collect();
        picker.current = root.clone();
        picker.root = root;
        picker.at = Some(at);
        picker.reload();
        picker
    }

    /// Replace the `@` and its text, up to the caret, with `text` and a space.
    fn insert_mention(&mut self, at: Option<usize>, text: &str) {
        let Some(at) = at else { return };
        if at > self.cursor || self.cursor > self.input.len() || !self.input.is_char_boundary(at) {
            return;
        }
        let insert = format!("@{text} ");
        self.input.replace_range(at..self.cursor, &insert);
        self.cursor = at + insert.len();
    }

    /// Open the command menu with `filter`. Typing `/` and Ctrl+P both open it.
    fn open_commands(&mut self, filter: String) {
        let mut picker = Picker::new("commands", command_items(&self.cfg.bindings), PickKind::Command);
        picker.filter = filter;
        picker.prefix = Some("/".into());
        self.pending = Some(Pending::Pick(picker));
        self.dirty = true;
    }

    fn mirror_picker(&mut self, picker: &Picker) {
        if let Some(prefix) = &picker.prefix {
            self.input = format!("{prefix}{}", picker.filter);
            self.cursor = self.input.len();
        }
    }

    /// Send the draft. During a turn, Enter (`steer` false) queues it and
    /// Ctrl+S (`steer` true) hands it to the running turn.
    fn submit(&mut self, tx: &Sender<Cmd>, steer: bool) {
        // Enter on an open queued message saves it; empty, it is removed.
        if self.queue_at.is_some() {
            self.save_queued(tx, true);
            return;
        }
        if self.input.trim().is_empty() {
            return;
        }
        let text = self.input.trim().to_string();
        self.input.clear();
        self.cursor = 0;
        self.hist_pos = None;
        self.follow_tail();

        if let Some(cmd) = text.strip_prefix('/') {
            self.run_command(cmd, tx);
            return;
        }

        if let Some(rest) = text.strip_prefix('!') {
            self.push(Role::User, text.clone());
            self.run_local(rest);
            return;
        }

        let (mut text, images) = extract_images(&text, &self.root);
        if !images.is_empty() && text.trim().is_empty() {
            text = "Look at the attached image.".into();
        }
        for image in &images {
            self.push(Role::Thinking, crate::images::marker(image));
        }
        if !images.is_empty() {
            let _ = tx.send(Cmd::Attach(images));
        }

        self.history.push(text.clone());
        save_history(&self.history);
        if self.history.len() > 1000 {
            self.history.drain(..self.history.len() - 1000);
        }
        // During a turn, Enter holds the message for the turn's end, and Ctrl+S
        // steers it into the turn. A goal ends on any message, as before.
        if self.status.streaming && self.status.goal.is_none() {
            if steer {
                // The running turn takes it before its next step.
                self.push(Role::User, format!("{text} (steered)"));
                if let Ok(mut box_) = self.steer.lock() {
                    box_.push(text);
                }
            } else {
                self.queued.push(text);
            }
            self.dirty = true;
            return;
        }
        self.start_turn(text, tx);
    }

    /// `/diff`: a summary row per file, then each file's diff in its
    /// syntax, at most 200 rows in all, then what is not tracked.
    fn show_diff(&mut self, files: Vec<crate::agent::FileDiff>, git: bool) {
        if files.is_empty() {
            let none = if git { "git diff shows no changes" } else { "imp has changed no file this session; /diff git shows the repository" };
            self.push(Role::Info, none);
            return;
        }
        let wide = files.iter().map(|f| f.name.chars().count()).max().unwrap_or(0);
        let summary: Vec<String> = files
            .iter()
            .map(|f| match f.untracked {
                true => format!("{:wide$}  not diffed: over 1 MB or not text", f.name),
                false => format!("{:wide$}  +{} −{}", f.name, f.adds, f.dels),
            })
            .collect();
        let total: usize = files.iter().filter(|f| !f.untracked).map(|f| f.rows.len()).sum();
        if total > 40 {
            let mut lines = summary;
            for f in files.iter().filter(|f| !f.untracked) {
                lines.push(format!("── {}", f.name));
                lines.extend(f.rows.iter().cloned());
            }
            if !git {
                lines.push("changes made by shell commands are not tracked; /diff git shows everything".into());
            }
            self.pending = Some(Pending::Pick(Self::viewer("diff", &lines.join("\n"))));
            self.dirty = true;
            return;
        }
        self.push(Role::Info, summary.join("\n"));
        let mut room = 200usize;
        let mut cut = 0;
        for f in files.iter().filter(|f| !f.untracked) {
            if room == 0 {
                cut += f.rows.len();
                continue;
            }
            self.push(Role::Context, format!("── {}", f.name));
            let take = f.rows.len().min(room);
            cut += f.rows.len() - take;
            room -= take;
            self.push_diffs(f.rows[..take].to_vec(), &f.ext);
        }
        if cut > 0 {
            self.push(Role::Context, format!("… {cut} more lines"));
        }
        if !git {
            self.push(Role::Context, "changes made by shell commands are not tracked; /diff git shows everything");
        }
        self.follow_tail();
    }

    /// The `/settings` form: ten settings, each row showing its value.
    fn open_settings(&mut self) {
        self.open_settings_at(None);
    }

    /// The settings modal, with the row for `focus` highlighted.
    fn open_settings_at(&mut self, focus: Option<&str>) {
        let items = SETTING_ROWS
            .iter()
            .map(|(key, label)| PickItem {
                label: label.to_string(),
                value: key.to_string(),
                desc: self.setting_value(key),
                actions: Vec::new(),
            })
            .collect();
        let mut picker = Picker::new("settings", items, PickKind::Settings);
        if let Some(key) = focus {
            picker.index = picker.items.iter().position(|i| i.value == key).unwrap_or(0);
        }
        self.pending = Some(Pending::Pick(picker));
        self.dirty = true;
    }

    /// The current value of a settings row, as the form shows it.
    fn setting_value(&self, key: &str) -> String {
        let onoff = |on: bool| if on { "on" } else { "off" }.to_string();
        match key {
            "permissions" => self.cfg.live_permissions().as_str().into(),
            "thinking" => onoff(self.cfg.thinking),
            "effort" => self.cfg.effort.clone().unwrap_or_else(|| "default".into()),
            "verbosity" => self.verbosity.as_str().into(),
            "mouse" => onoff(self.cfg.mouse),
            "suggest" => onoff(self.cfg.suggest),
            "diffs" => onoff(self.cfg.diffs),
            "auto_next" => onoff(self.cfg.auto_next),
            "spinner" => crate::config::SPINNERS.get(self.cfg.spinner).map_or(String::new(), |s| s.0.into()),
            "allow_sudo" => onoff(self.cfg.allow_sudo),
            "color" => self.cfg.color.as_str().into(),
            "links" => self.cfg.links.as_str().into(),
            "title_summary" => self.cfg.title_summary.as_str().into(),
            "model" => self.cfg.model.clone(),
            "base_url" => self.cfg.base_url.clone(),
            "context_window" => self.cfg.context_window.map_or("unset".into(), |n| n.to_string()),
            "max_tokens" => self.cfg.max_tokens.to_string(),
            "max_steps" => self.cfg.max_steps.to_string(),
            "goal_rounds" => self.cfg.goal_rounds.to_string(),
            "compact_at" => self.cfg.compact_at.to_string(),
            "prune_at" => self.cfg.prune_at.to_string(),
            "skills_dir" => self.cfg.skills_dir.as_ref().map_or("unset".into(), |p| p.display().to_string()),
            "api_key" => if self.cfg.api_key.is_empty() { "not set" } else { "set" }.into(),
            _ => String::new(),
        }
    }

    /// The values a settings row steps through, in order.
    fn setting_choices(key: &str) -> Vec<String> {
        let words = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
        match key {
            "permissions" => words(&["normal", "auto", "strict", "yolo"]),
            "effort" => words(&["default", "low", "medium", "high"]),
            "verbosity" => words(&["low", "medium", "high"]),
            "thinking" | "mouse" | "suggest" | "diffs" | "auto_next" | "allow_sudo" => words(&["off", "on"]),
            "color" => words(&["auto", "always", "never"]),
            "links" => words(&["auto", "always", "never"]),
            "title_summary" => words(&["auto", "on", "off"]),
            "spinner" => crate::config::SPINNERS.iter().map(|s| s.0.to_string()).collect(),
            _ => Vec::new(),
        }
    }

    /// Step the highlighted row by `dir`, apply it to the session, save it
    /// when the config names a file, and refresh the row's value.
    fn step_setting(&mut self, picker: &mut Picker, dir: i64, tx: &Sender<Cmd>) {
        let Some(key) = picker.items.get(picker.index).map(|item| item.value.clone()) else {
            return;
        };
        let choices = Self::setting_choices(&key);
        if choices.is_empty() {
            return;
        }
        let current = self.setting_value(&key);
        let at = choices.iter().position(|c| *c == current).unwrap_or(0) as i64;
        let next = choices[(at + dir).rem_euclid(choices.len() as i64) as usize].clone();
        if let Err(e) = self.cfg.set(&key, &next) {
            self.toast_as(e, ToastVariant::Error);
            return;
        }
        if key == "verbosity" {
            self.verbosity = Verbosity::parse(&next).unwrap_or(self.verbosity);
        }
        if key == "permissions" {
            if let Ok(mode) = crate::config::Permissions::parse(&next) {
                let _ = tx.send(Cmd::SetPermissions(mode));
            }
        } else {
            let _ = tx.send(Cmd::SetConfig(key.clone(), next.clone()));
        }
        if let Some(file) = self.cfg.file.clone() {
            if let Err(e) = crate::config::save_setting(&file, &key, &next) {
                self.toast_as(e, ToastVariant::Error);
            }
        }
        if let Some(item) = picker.items.get_mut(picker.index) {
            item.desc = self.setting_value(&key);
        }
        self.dirty = true;
    }

    /// The keys card, for `?` and `/keys`.
    fn open_keys(&mut self) {
        let rows = crate::help::KEYS
            .iter()
            .map(|(k, what)| PickItem {
                label: k.to_string(),
                value: k.to_string(),
                desc: what.to_string(),
                actions: Vec::new(),
            })
            .collect();
        // The user's bindings follow the built-in keys, each chord as it is typed.
        let mut rows: Vec<PickItem> = rows;
        for (chord, command) in &self.cfg.bindings {
            let label = crate::config::parse_chord(chord).map(|keys| keys.join(" ")).unwrap_or_else(|_| chord.clone());
            rows.push(PickItem { label: label.clone(), value: label, desc: command.clone(), actions: Vec::new() });
        }
        self.pending = Some(Pending::Pick(Picker::new("keys", rows, PickKind::Keys)));
        self.dirty = true;
    }

    /// Tab: the next agent profile. The worker applies it when free, so a
    /// running turn finishes with the agent it started with.
    fn cycle_agent(&mut self, tx: &Sender<Cmd>) {
        if self.agents.len() < 2 {
            return;
        }
        let current = self.agent_next.as_deref().unwrap_or(&self.agent);
        let at = self.agents.iter().position(|(n, _)| n == current).unwrap_or(0);
        let next = self.agents[(at + 1) % self.agents.len()].0.clone();
        let _ = tx.send(Cmd::SetAgent(next.clone()));
        // The prompt names the agent; no transcript line.
        if self.status.streaming {
            self.agent_next = Some(next);
        } else {
            self.agent = next;
        }
        self.dirty = true;
    }

    /// Open queued message `i` in the composer and hold the running turn.
    fn open_queued(&mut self, i: usize) {
        if self.queued.is_empty() {
            return;
        }
        let i = i.min(self.queued.len() - 1);
        self.queue_at = Some(i);
        self.input = self.queued[i].clone();
        self.cursor = self.input.len();
        self.hold.store(true, Ordering::SeqCst);
        self.dirty = true;
    }

    /// Put the open queued message back, or remove it when emptied, and
    /// release the turn. Returns its index if it was kept. `closing` leaves
    /// the queue rather than moving within it.
    fn save_queued(&mut self, tx: &Sender<Cmd>, closing: bool) -> Option<usize> {
        let i = self.queue_at.take()?;
        self.hold.store(false, Ordering::SeqCst);
        let text = std::mem::take(&mut self.input);
        self.cursor = 0;
        self.dirty = true;
        if i >= self.queued.len() {
            // The queue shrank under the editor: there is nothing to save.
            self.release_queue(tx);
            return None;
        }
        let kept = if text.trim().is_empty() {
            self.queued.remove(i);
            self.push(Role::Info, format!("queue: deleted {}", i + 1));
            None
        } else {
            self.queued[i] = text;
            Some(i)
        };
        if closing {
            self.release_queue(tx);
        }
        kept
    }

    /// Close the editor without writing, and let the queue go on.
    fn close_queued(&mut self, tx: &Sender<Cmd>) {
        self.queue_at = None;
        self.hold.store(false, Ordering::SeqCst);
        self.dirty = true;
        self.release_queue(tx);
    }

    /// Send the open message now: a steer into the running turn, or a turn of
    /// its own when none runs. It leaves the queue either way.
    fn send_queued(&mut self, tx: &Sender<Cmd>) {
        let Some(i) = self.queue_at else { return };
        let text = self.input.trim().to_string();
        if text.is_empty() {
            self.delete_queued(tx);
            return;
        }
        if i < self.queued.len() {
            self.queued.remove(i);
        }
        self.input.clear();
        self.cursor = 0;
        self.queue_at = None;
        self.hold.store(false, Ordering::SeqCst);
        self.history.push(text.clone());
        save_history(&self.history);
        if self.history.len() > 1000 {
            self.history.drain(..self.history.len() - 1000);
        }
        if self.status.streaming && self.status.goal.is_none() {
            self.push(Role::User, format!("{text} (steered)"));
            if let Ok(mut box_) = self.steer.lock() {
                box_.push(text);
            }
        } else {
            self.start_turn(text, tx);
        }
        self.dirty = true;
        self.release_queue(tx);
    }

    /// Delete the open message and open the one that follows, or close.
    fn delete_queued(&mut self, tx: &Sender<Cmd>) {
        let Some(i) = self.queue_at else { return };
        let gone = i < self.queued.len();
        if gone {
            self.queued.remove(i);
            self.push(Role::Info, format!("queue: deleted {}", i + 1));
        }
        self.hold.store(false, Ordering::SeqCst);
        self.input.clear();
        self.cursor = 0;
        self.dirty = true;
        if self.queued.is_empty() {
            self.queue_at = None;
            self.release_queue(tx);
            return;
        }
        self.open_queued(i.min(self.queued.len() - 1));
    }

    /// A turn that ended while a queued message was open hands on now.
    fn release_queue(&mut self, tx: &Sender<Cmd>) {
        if std::mem::take(&mut self.queue_due) && !self.status.streaming && !self.queued.is_empty() {
            let next = self.queued.remove(0);
            self.start_turn(next, tx);
        }
    }

    /// Show a user message and send it as a turn. A turn already running
    /// keeps its meter; the worker takes the message when it is free.
    fn start_turn(&mut self, text: String, tx: &Sender<Cmd>) {
        self.push(Role::User, text.clone());
        if !self.status.streaming {
            self.status.streaming = true;
            self.begin_task();
        }
        let _ = tx.send(Cmd::Prompt(text));
    }

    fn run_local(&mut self, command: &str) {
        // Typed means approved, but the deny list still holds.
        let mode = self.cfg.live_permissions();
        if let crate::perm::Decision::Deny(why) =
            crate::perm::classify_command(command, mode, self.cfg.allow_sudo)
        {
            self.push(Role::Error, format!("$ {command}: {why}"));
            return;
        }
        // Same runner as the bash tool, one implementation of the limits.
        let mut tools = crate::tools::Tools::new(
            self.root.clone(),
            crate::config::dirs_state().join("imp").join("out"),
        );
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let out = tools.bash(command, &cancel);
        let role = if out.ok { Role::Tool } else { Role::Error };
        self.push(role, format!("$ {command}"));
        // Your own command's output keeps its colours and is not capped.
        let shown = out.full.map(|f| crate::secrets::redact(&f)).unwrap_or(out.text);
        if !shown.trim().is_empty() {
            self.push(role, format!("{RAW}{}", crate::agent::first_lines(&shown, crate::agent::SHOW_LINES)));
        }
    }

    /// Apply a model to this session and remember it for the picker.
    fn set_model(&mut self, name: &str, tx: &Sender<Cmd>) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        self.cfg.model = name.to_string();
        self.status.served.clear();
        let _ = tx.send(Cmd::SetModel(name.to_string()));
        record_model(&self.models_path, name);
        self.toast(format!("model: {name}"));
    }

    /// Add, list, pop, or delete parked messages.
    fn queue_command(&mut self, rest: &str) {
        if rest.is_empty() {
            if self.queued.is_empty() {
                self.push(Role::Info, "queue is empty");
            } else {
                let lines: Vec<String> = self
                    .queued
                    .iter()
                    .enumerate()
                    .map(|(i, text)| format!("{}. {text}", i + 1))
                    .collect();
                self.push(Role::Info, lines.join("\n"));
            }
            return;
        }
        if rest == "clear" {
            self.queued.clear();
            self.queue_at = None;
            self.hold.store(false, Ordering::SeqCst);
            self.push(Role::Info, "queue: cleared");
            return;
        }
        if rest == "pop all" {
            if self.queued.is_empty() {
                self.push(Role::Info, "queue is empty");
                return;
            }
            let all = std::mem::take(&mut self.queued).join("\n\n");
            self.load_queued(&all);
            self.push(Role::Info, "queue: loaded all");
            return;
        }
        if let Some(n) = rest.strip_prefix("pop").map(str::trim) {
            let index = if n.is_empty() {
                1
            } else {
                match n.parse::<usize>() {
                    Ok(n) if n >= 1 => n,
                    _ => {
                        self.push(Role::Error, format!("queue: no entry {n:?}"));
                        return;
                    }
                }
            };
            if index > self.queued.len() {
                self.push(Role::Error, self.queue_range());
                return;
            }
            let text = self.queued.remove(index - 1);
            self.load_queued(&text);
            self.push(Role::Info, format!("queue: popped {index}"));
            return;
        }
        if let Some(n) = rest.strip_prefix("delete").map(str::trim) {
            let index = match n.parse::<usize>() {
                Ok(n) if n >= 1 => n,
                _ => {
                    self.push(Role::Error, format!("queue: no entry {n:?}"));
                    return;
                }
            };
            if index > self.queued.len() {
                self.push(Role::Error, self.queue_range());
                return;
            }
            self.queued.remove(index - 1);
            self.push(Role::Info, format!("queue: deleted {index}"));
            return;
        }
        self.queued.push(rest.to_string());
        self.push(Role::Info, format!("queue: added ({})", self.queued.len()));
    }

    fn queue_range(&self) -> String {
        if self.queued.is_empty() {
            "queue is empty".into()
        } else {
            format!("queue: pick 1 to {}", self.queued.len())
        }
    }

    /// Put queued text in the composer, after any draft already there.
    fn load_queued(&mut self, text: &str) {
        if self.input.trim().is_empty() {
            self.input = text.to_string();
        } else {
            self.input.push_str("\n\n");
            self.input.push_str(text);
        }
        self.cursor = self.input.len();
        self.follow_tail();
        self.dirty = true;
    }

    /// List, add, edit, delete, or switch provider profiles.
    fn provider_command(&mut self, rest: &str, tx: &Sender<Cmd>) {
        let mut parts = rest.split_whitespace();
        let verb = parts.next().unwrap_or("");
        let name = parts.next().unwrap_or("");
        match verb {
            "" => {
                let mut lines = Vec::new();
                for provider in [
                    crate::providers::Provider::DeepSeek,
                    crate::providers::Provider::OpenAi,
                    crate::providers::Provider::Anthropic,
                    crate::providers::Provider::Gemini,
                    crate::providers::Provider::Ollama,
                    crate::providers::Provider::Custom,
                ] {
                    let profile = provider.profile();
                    let mark = if self.cfg.active_name == format!("{provider:?}").to_lowercase() {
                        "*"
                    } else {
                        " "
                    };
                    lines.push(format!(
                        "{mark}{}  {}  {}",
                        format!("{provider:?}").to_lowercase(),
                        profile.base_url,
                        profile.model
                    ));
                }
                for profile in &self.cfg.named {
                    let mark = if self.cfg.active_name == profile.name {
                        "*"
                    } else {
                        " "
                    };
                    lines.push(format!(
                        "{mark}{}  {}  {}  ({})",
                        profile.name, profile.base, profile.model, profile.dialect
                    ));
                }
                lines.push("add <name> · edit <name> · delete <name> · use <name>".into());
                self.push(Role::Info, lines.join("\n"));
            }
            "add" => {
                if crate::providers::Provider::parse(name).is_ok() {
                    self.push(Role::Error, format!("provider: {name} is a built-in provider name"));
                    return;
                }
                if !crate::config::valid_profile_name(name) {
                    self.push(Role::Error, "provider: name must be letters, digits, - or _");
                    return;
                }
                if self.cfg.named.iter().any(|n| n.name == name) {
                    self.push(Role::Error, format!("provider {name} already exists"));
                    return;
                }
                let fields = ["base".to_string(), "model".to_string(), "dialect".to_string(), "key_env".to_string(), "models".to_string(), "api_key".to_string()]
                    .into_iter()
                    .map(|label| (label, String::new()))
                    .chain(std::iter::once(("name".to_string(), name.to_string())))
                    .collect();
                // The caret starts at the end of the field.
                self.form_caret = usize::MAX;
                self.pending = Some(Pending::ProviderForm {
                    name: name.to_string(),
                    fields,
                    at: 0,
                });
                self.dirty = true;
            }
            "edit" => {
                let Some(profile) = self.cfg.named.iter().find(|n| n.name == name).cloned() else {
                    self.push(Role::Error, format!("no provider {name:?}"));
                    return;
                };
                let fields = vec![
                    ("base".to_string(), profile.base),
                    ("model".to_string(), profile.model),
                    ("dialect".to_string(), profile.dialect),
                    ("key_env".to_string(), profile.key_env),
                    ("models".to_string(), profile.models.join(", ")),
                    ("api_key".to_string(), String::new()),
                    ("name".to_string(), profile.name.clone()),
                ];
                // The caret starts at the end of the field.
                self.form_caret = usize::MAX;
                self.pending = Some(Pending::ProviderForm {
                    name: name.to_string(),
                    fields,
                    at: 0,
                });
                self.dirty = true;
            }
            "delete" => {
                if name == self.cfg.active_name {
                    self.push(
                        Role::Error,
                        format!("provider {name} is active; use another provider first"),
                    );
                    return;
                }
                let before = self.cfg.named.len();
                self.cfg.named.retain(|n| n.name != name);
                if self.cfg.named.len() == before {
                    self.push(Role::Error, format!("no provider {name:?}"));
                    return;
                }
                match crate::config::save_named(&self.config_path, &self.cfg.named) {
                    Ok(()) => self.push(Role::Info, format!("provider {name} deleted")),
                    Err(e) => self.push(Role::Error, e),
                }
            }
            "use" => match self.set_provider(name, tx) {
                Ok(()) => self.push(Role::Info, format!("provider: {name}")),
                Err(e) => self.push(Role::Error, e),
            },
            other => self.push(
                Role::Error,
                format!("provider: unknown {other:?}; use add, edit, delete, or use"),
            ),
        }
    }

    /// Tab on a provider form's model field: the dialect's default model, the
    /// recent models, then a row that types a name instead.
    fn open_model_picker(&mut self, name: String, fields: Vec<(String, String)>, at: usize) {
        let dialect = fields.iter().find(|f| f.0 == "dialect").map(|f| f.1.clone()).unwrap_or_default();
        let mut names: Vec<String> = Vec::new();
        if let Ok(provider) = crate::providers::Provider::parse(&dialect) {
            names.push(provider.profile().model.to_string());
        }
        names.extend(load_models(&self.models_path));
        let mut items: Vec<PickItem> = Vec::new();
        for model in names {
            if model.is_empty() || items.iter().any(|i| i.value == model) {
                continue;
            }
            items.push(PickItem { label: model.clone(), value: model, actions: Vec::new(), desc: String::new() });
        }
        items.push(PickItem {
            label: "type another".into(),
            value: TYPE_ANOTHER.into(),
            actions: Vec::new(),
            desc: "keep typing in the form".into(),
        });
        let mut picker = Picker::new("model", items, PickKind::ProviderModel);
        picker.form = Some(Box::new((name, fields, at)));
        self.pending = Some(Pending::Pick(picker));
    }

    /// Start a goal now: its first round runs as soon as the worker is free.
    fn start_goal_now(&mut self, text: String, tx: &Sender<Cmd>) {
        self.push(Role::User, format!("/goal {text}"));
        self.status.streaming = true;
        self.begin_task();
        let _ = tx.send(Cmd::Goal(text));
    }

    /// Switch the session to a provider and report it.
    fn use_provider(&mut self, name: &str, tx: &Sender<Cmd>) {
        match self.set_provider(name, tx) {
            Ok(()) => {
                self.pending = None;
                self.push(Role::Info, format!("provider: {name}"));
            }
            Err(e) => self.push(Role::Error, e),
        }
        self.dirty = true;
    }

    /// `e` on a provider row: the form for its configuration. A named profile
    /// opens as saved; a built-in opens from its defaults, to be saved as a
    /// named copy so the built-in stays as it is.
    fn configure_provider(&mut self, value: &str) {
        if let Some(profile) = self.cfg.named.iter().find(|n| n.name == value).cloned() {
            let fields = vec![
                ("base".to_string(), profile.base),
                ("model".to_string(), profile.model),
                ("dialect".to_string(), profile.dialect),
                ("key_env".to_string(), profile.key_env),
                ("models".to_string(), profile.models.join(", ")),
                ("api_key".to_string(), String::new()),
                ("name".to_string(), profile.name.clone()),
            ];
            // The caret starts at the end of the field.
            self.form_caret = usize::MAX;
            self.pending = Some(Pending::ProviderForm { name: value.to_string(), fields, at: 0 });
        } else if let Ok(provider) = crate::providers::Provider::parse(value) {
            let defaults = provider.profile();
            let fields = vec![
                ("base".to_string(), defaults.base_url.to_string()),
                ("model".to_string(), defaults.model.to_string()),
                ("dialect".to_string(), value.to_string()),
                ("key_env".to_string(), defaults.key_var.unwrap_or("").to_string()),
                ("models".to_string(), String::new()),
                ("api_key".to_string(), String::new()),
                ("name".to_string(), crate::config::default_provider_name(value, &self.cfg.named)),
            ];
            // The caret starts at the end of the field.
            self.form_caret = usize::MAX;
            let name = fields.last().map(|f| f.1.clone()).unwrap_or_default();
            self.pending = Some(Pending::ProviderForm { name, fields, at: 0 });
        }
        self.dirty = true;
    }

    /// Point the session at a built-in or custom profile.
    fn set_provider(&mut self, name: &str, tx: &Sender<Cmd>) -> Result<(), String> {
        let (dialect, base, model, key_env) = if let Ok(provider) =
            crate::providers::Provider::parse(name)
        {
            let profile = provider.profile();
            (
                name.to_ascii_lowercase(),
                profile.base_url.to_string(),
                profile.model.to_string(),
                String::new(),
            )
        } else {
            let profile = self
                .cfg
                .named
                .iter()
                .find(|n| n.name == name)
                .cloned()
                .ok_or_else(|| format!("no provider {name:?}"))?;
            (
                profile.dialect.clone(),
                profile.base.clone(),
                profile.model.clone(),
                profile.key_env.clone(),
            )
        };
        self.cfg.set_active(name)?;
        self.available_models = crate::providers::Provider::parse(&dialect)
            .map(crate::providers::catalog)
            .unwrap_or_default();
        let _ = tx.send(Cmd::UseProvider {
            name: name.to_string(),
            dialect,
            base,
            model,
            key_env,
        });
        Ok(())
    }

    /// Save a shape as an always allow; the worker appends the line and
    /// reports back, so a failed write never shows as a live allow.
    fn save_rule(&mut self, shape: &str, tx: &Sender<Cmd>) {
        let shape = shape.trim();
        if self.allows.iter().any(|(s, _)| s == shape) {
            self.push(Role::Info, format!("{shape} is already allowed"));
            return;
        }
        let _ = tx.send(Cmd::AllowAlways(shape.to_string()));
    }

    /// The variable a provider's key lives in, or none when it needs no key.
    fn provider_key_var(&self, name: &str) -> Option<String> {
        if let Ok(provider) = crate::providers::Provider::parse(name) {
            return provider.profile().key_var.map(str::to_string);
        }
        self.cfg
            .named
            .iter()
            .find(|n| n.name == name)
            .map(|n| n.key_env.clone())
            .filter(|var| !var.is_empty())
    }

    /// First run: ask for a provider and its key before the first turn.
    fn begin_onboard(&mut self, var: String) {
        // The provider picker is the setup: it says what to do, so no line
        // names the missing key.
        let _ = var;
        self.onboard = true;
        self.pending = Some(Pending::Pick(self.value_picker(
            "provider",
            self.provider_items(),
            PickKind::Provider,
        )));
        self.dirty = true;
    }

    /// A chosen first-run provider: apply it, or ask for the key it needs.
    fn choose_onboard_provider(&mut self, name: &str, tx: &Sender<Cmd>) {
        if let Some(var) = self.provider_key_var(name) {
            self.pending = Some(Pending::KeyEntry {
                provider: name.to_string(),
                var,
                value: String::new(),
                status: String::new(),
            });
            self.dirty = true;
            return;
        }
        match self.set_provider(name, tx) {
            Ok(()) => {
                self.pending = None;
                self.onboard = false;
            }
            Err(e) => self.push(Role::Error, e),
        }
        self.dirty = true;
    }

    /// Check a first-run key, then save it and apply its provider.
    fn submit_key(&mut self, provider: String, var: String, value: String, tx: &Sender<Cmd>) {
        let again = |status: String| Pending::KeyEntry {
            provider: provider.clone(),
            var: var.clone(),
            value: value.clone(),
            status,
        };
        let key = value.trim().to_string();
        if key.is_empty() {
            self.pending = Some(again("the key is empty".into()));
            self.dirty = true;
            return;
        }
        self.pending = Some(again("checking…".into()));
        self.dirty = true;
        self.render();
        let warning = match first_run_outcome(self.check_key(&provider, &key)) {
            KeyOutcome::Retry(why) => {
                self.pending = Some(again(why));
                self.dirty = true;
                return;
            }
            KeyOutcome::Save(warning) => warning,
        };
        if let Err(e) = crate::config::save_key(&var, &key) {
            self.pending = Some(again(e));
            self.dirty = true;
            return;
        }
        self.cfg.api_key = key;
        self.pending = None;
        self.onboard = false;
        if let Err(e) = self.set_provider(&provider, tx) {
            self.push(Role::Error, e);
        }
        if let Some(warning) = warning {
            self.push(Role::Info, warning);
        }
        self.dirty = true;
    }

    /// One cheap request with the key, to catch a bad paste now.
    fn check_key(&self, name: &str, key: &str) -> Result<(), String> {
        if let Ok(provider) = crate::providers::Provider::parse(name) {
            return crate::providers::list_models(provider, provider.profile().base_url, key).map(|_| ());
        }
        let Some(profile) = self.cfg.named.iter().find(|n| n.name == name) else {
            return Err(format!("no provider {name:?}"));
        };
        let provider = crate::providers::Provider::parse(&profile.dialect)?;
        crate::providers::list_models(provider, &profile.base, key).map(|_| ())
    }

    /// Save a completed provider form, replacing any profile of that name.
    fn finish_provider_form(&mut self, name: String, fields: Vec<(String, String)>) {
        let value = |at: usize| fields.get(at).map(|(_, v)| v.trim().to_string()).unwrap_or_default();
        let (base, model, dialect, key_env) = (value(0), value(1), value(2), value(3));
        // The name is its own field. `name` is the profile's name before this save.
        let name_at = fields.iter().position(|f| f.0 == "name").unwrap_or(fields.len());
        let typed = fields.get(name_at).map(|f| f.1.trim().to_string()).unwrap_or_else(|| name.clone());
        let editing = self.cfg.named.iter().any(|n| n.name == name).then(|| name.clone());
        if let Err(e) = crate::config::check_provider_name(&typed, editing.as_deref(), &self.cfg.named) {
            self.push(Role::Error, format!("provider: {e}"));
            self.form_caret = usize::MAX;
            self.pending = Some(Pending::ProviderForm { name, fields, at: name_at });
            self.dirty = true;
            return;
        }
        if base.is_empty() || model.is_empty() || dialect.is_empty() {
            self.push(Role::Error, "provider: base, model, and dialect are required");
            // The caret starts at the end of the field.
            self.form_caret = usize::MAX;
            self.pending = Some(Pending::ProviderForm {
                name,
                fields,
                at: 0,
            });
            self.dirty = true;
            return;
        }
        if crate::providers::Provider::parse(&dialect).is_err() {
            self.push(
                Role::Error,
                "provider: dialect must be deepseek, openai, anthropic, gemini, ollama, or custom",
            );
            // The caret starts at the end of the field.
            self.form_caret = usize::MAX;
            self.pending = Some(Pending::ProviderForm {
                name,
                fields,
                at: 2,
            });
            self.dirty = true;
            return;
        }
        // A typed key goes to the key store under its variable name. It is never
        // written to the config or echoed.
        // The models a provider already lists are kept until the form edits them.
        let models: Vec<String> = value(4).split(',').map(str::trim).filter(|m| !m.is_empty()).map(String::from).collect();
        let profile = crate::config::NamedProvider {
            name: typed.clone(),
            base,
            model,
            models,
            dialect,
            key_env,
            // The typed key is saved in the config, with the provider.
            api_key: value(5),
        };
        match self.cfg.named.iter_mut().find(|n| n.name == name) {
            Some(existing) => *existing = profile,
            None => self.cfg.named.push(profile),
        }
        // Renaming the active profile keeps it active under its new name.
        if self.cfg.active_name == name && typed != name {
            let _ = self.cfg.set_active(&typed);
        }
        match crate::config::save_named(&self.config_path, &self.cfg.named) {
            Ok(()) => self.push(Role::Info, format!("provider {typed} saved")),
            Err(e) => self.push(Role::Error, e),
        }
        self.dirty = true;
    }

    /// `/todo` with no argument: the picker of items, or a hint when there are none.
    fn todo_list(&mut self) {
        if self.todos.is_empty() {
            self.push(Role::Info, "no to-dos; /todo add <text>");
            return;
        }
        let rows = self
            .todos
            .iter()
            .map(|t| PickItem {
                label: format!("{} {}. {}", todo_mark(t), t.n, t.title),
                value: t.n.to_string(),
                desc: String::new(),
                actions: Vec::new(),
            })
            .collect();
        self.pending = Some(Pending::Pick(Picker::new("to-dos", rows, PickKind::Todo)));
        self.dirty = true;
    }

    /// Show one item's state, title, and description in the transcript.
    fn show_todo(&mut self, n: u64) {
        let Some(t) = self.todos.iter().find(|t| t.n == n).cloned() else { return };
        self.push(Role::Info, format!("{} {}. {}", todo_mark(&t), t.n, t.title));
        for line in t.description.lines() {
            self.push(Role::Info, line);
        }
    }

    /// `/todo add|done|rm|clear`. The text after `add` keeps its newlines; the worker splits it.
    fn todo_command(&mut self, rest: &str, tx: &Sender<Cmd>) {
        use crate::store::TodoOp;
        let (verb, arg) = match rest.split_once(char::is_whitespace) {
            Some((verb, arg)) => (verb, arg.trim()),
            None => (rest, ""),
        };
        let op = match verb {
            "add" => TodoOp::Add(arg.to_string()),
            "clear" => TodoOp::Clear,
            "done" | "rm" => match arg.parse::<u64>() {
                Ok(n) if verb == "done" => TodoOp::Done(n),
                Ok(n) => TodoOp::Remove(n),
                Err(_) => {
                    self.push(Role::Error, format!("usage: /todo {verb} <number>"));
                    return;
                }
            },
            _ => {
                self.push(Role::Error, "unknown to-do command; try /todo add <text>");
                return;
            }
        };
        self.note_after_turn();
        let _ = tx.send(Cmd::Todo(op));
    }

    /// The worker reads commands between turns: say so when one is running.
    fn note_after_turn(&mut self) {
        if self.status.streaming {
            self.push(Role::Info, "saved when the turn ends");
        }
    }

    fn run_command(&mut self, cmd: &str, tx: &Sender<Cmd>) {
        match cmd {
            "background" => self.open_background(),
            other if other.split_whitespace().next() == Some("todo") && other["todo".len()..].trim().is_empty() => self.todo_list(),
            other if other.split_whitespace().next() == Some("todo") => self.todo_command(other["todo".len()..].trim(), tx),
            "btw" => self.push(Role::Info, "/btw needs a question; nothing was sent"),
            other if other.starts_with("btw ") => {
                let question = other["btw ".len()..].trim().to_string();
                match self.side_tx.clone() {
                    Some(tx) if !question.is_empty() => {
                        // One request with the context and no tools, on its own thread: the turn keeps running.
                        let cfg = self.cfg.clone();
                        let context = self.context.clone();
                        std::thread::spawn(move || {
                            let answer = crate::agent::Session::side_answer(&crate::transport::Live, &cfg, &context, &question);
                            let _ = tx.send(Ev::Side(answer));
                        });
                        self.toast("btw: asking");
                    }
                    Some(_) => self.push(Role::Info, "/btw needs a question; nothing was sent"),
                    None => self.push(Role::Error, "/btw is not available here"),
                }
            }
            "help" => {
                // The modal's text width: the widest modal, less its two side columns and the row marker.
                let width = modal_width(self.cols.load(Ordering::Relaxed) as usize, usize::MAX).saturating_sub(5).max(20);
                let help = crate::help::chat_commands(width, self.palette.on);
                // Shown output keeps its codes; help's cyan becomes the accent.
                // The reference opens in the scrollable viewer; the transcript keeps no copy of it.
                self.pending = Some(Pending::Pick(Self::viewer("help", &help)));
                self.dirty = true;
            }
            "quit" | "exit" => self.quit = true,
            "keys reset" => self.reset_bindings(),
            "keys" => self.open_keys(),
            other if other == "bind" || other.starts_with("bind ") => {
                self.bind_command(other["bind".len()..].trim());
            }
            other if other == "unbind" || other.starts_with("unbind ") => {
                self.unbind_command(other["unbind".len()..].trim());
            }
            "settings" => self.open_settings(),
            other if other == "skill" || other.starts_with("skill ") => {
                let name = other.strip_prefix("skill").unwrap_or("").trim();
                if name.is_empty() {
                    let enabled: Vec<String> = self
                        .skill_items()
                        .into_iter()
                        .map(|i| i.value)
                        .filter(|n| !self.cfg.skill_disabled(n))
                        .collect();
                    self.push(Role::Info, format!("usage: /skill <name>; enabled: {}", enabled.join(", ")));
                } else {
                    let skills = crate::store::load_skills(&self.cfg, &self.root);
                    match skill_body(&skills, &self.cfg.disabled_skills, name) {
                        Ok(_) => {
                            let _ = tx.send(Cmd::LoadSkill(name.to_string()));
                            self.toast(format!("skill {name} loads with your next message"));
                        }
                        Err(reason) => self.push(Role::Error, reason),
                    }
                }
            }
            other if other == "diff" || other.starts_with("diff ") => {
                let _ = tx.send(Cmd::Diff(other["diff".len()..].trim().to_string()));
            }
            other if other == "agent" || other.starts_with("agent ") => {
                let rest = other.strip_prefix("agent").unwrap_or("").trim();
                match rest {
                    "" => {
                        let picker = self.value_picker("agent", self.agent_items(), PickKind::Agent);
                        self.pending = Some(Pending::Pick(picker));
                        self.dirty = true;
                    }
                    "current" => {
                        let _ = tx.send(Cmd::ShowAgent);
                    }
                    name => {
                        let _ = tx.send(Cmd::SetAgent(crate::store::resolve_agent(name).to_string()));
                    }
                }
            }
            "mode" => {
                let picker = self.value_picker("mode", self.mode_items(), PickKind::Mode);
                self.pending = Some(Pending::Pick(picker));
                self.dirty = true;
            }
            other if other.starts_with("mode ") => {
                let name = other["mode ".len()..].trim().to_string();
                self.set_mode(&name, tx);
            }
            "reload" => {
                let _ = tx.send(Cmd::Reload);
                self.push(Role::Info, "reloading the config, instructions and skills…");
            }
            "change" => {
                let _ = tx.send(Cmd::Change(None));
                self.push(Role::Info, "session change cleared");
            }
            other if other.starts_with("change ") => {
                let name = other["change ".len()..].trim().to_string();
                let names = crate::store::change_names(&self.root);
                match unknown_change(&name, &names) {
                    Some(why) => self.push(Role::Info, why),
                    None => {
                        let _ = tx.send(Cmd::Change(Some(name.clone())));
                        self.push(Role::Info, format!("session change: {name}"));
                    }
                }
            }
            "sessions" => {
                self.pending = Some(Pending::Pick(self.session_picker()));
                self.dirty = true;
            }
            other if other.starts_with("sessions ") => {
                let id = other["sessions".len()..].trim().to_string();
                self.resume(id, tx);
            }
            "goal" => {
                let text = match &self.status.goal {
                    Some((goal, round, rounds)) => {
                        let state = if self.status.goal_paused { "paused" } else { "running" };
                        format!("goal: {goal} · round {round}/{rounds} · {state}")
                    }
                    None => "no goal; /goal <text> sets one".into(),
                };
                self.push(Role::Info, text);
            }
            "goal off" | "goal clear" => {
                let _ = tx.send(Cmd::GoalOff);
            }
            "goal pause" => {
                let _ = tx.send(Cmd::GoalPause);
            }
            "goal resume" => {
                // An empty goal text resumes the saved goal instead of starting one.
                let _ = tx.send(Cmd::Goal(String::new()));
            }
            other if other == "goal edit" || other.starts_with("goal edit ") => {
                let text = other["goal edit".len()..].trim().to_string();
                if let Some((goal, _, _)) = &mut self.status.goal {
                    *goal = text.clone();
                }
                let _ = tx.send(Cmd::GoalEdit(text));
            }
            other if other.starts_with("goal ") => {
                let text = other["goal ".len()..].trim().to_string();
                if self.status.goal.is_some() {
                    self.push(Role::Info, "a goal is set; replace it? y/N");
                    self.pending = Some(Pending::GoalReplace { text });
                    self.dirty = true;
                } else {
                    self.start_goal_now(text, tx);
                }
            }
            "copy" | "copy code" => {
                let last = self.entries.iter().rev().find(|e| e.role == Role::Assistant);
                let text = match (cmd, last) {
                    ("copy", Some(e)) => Some(e.text.clone()),
                    (_, Some(_)) => self
                        .entries
                        .iter()
                        .rev()
                        .filter(|e| e.role == Role::Assistant)
                        .find_map(|e| crate::render::fences(&e.text).pop()),
                    _ => None,
                };
                match text {
                    Some(text) => self.copy(text),
                    None => self.push(Role::Info, "nothing to copy"),
                }
            }
            other if other == "compact" || other.starts_with("compact ") => {
                // Text after the word is the focus; no text means no focus.
                let focus = other["compact".len()..].trim();
                let focus = (!focus.is_empty()).then(|| focus.to_string());
                let _ = tx.send(Cmd::Compact(focus));
                self.push(Role::Info, "compacting…");
            }
            "retry" => self.retry(tx),
            other if other == "effort" || other.starts_with("effort ") => {
                let value = other.strip_prefix("effort").unwrap_or("").trim();
                if value.is_empty() {
                    let now = self.cfg.effort.as_deref().unwrap_or("default");
                    return self.toast(format!("effort: {now}"));
                }
                match crate::config::parse_effort(value) {
                    Ok(level) => {
                        if level.is_some() && !self.effort_noted && !crate::providers::has_effort(self.cfg.provider) {
                            self.effort_noted = true;
                            self.push(Role::Info, format!("{:?} has no effort setting; it is kept for other providers", self.cfg.provider).to_lowercase());
                        }
                        let _ = tx.send(Cmd::SetEffort(level.clone()));
                        // OpenAI-compatible providers take effort only while thinking.
                        let gated = level.is_some()
                            && !self.cfg.thinking
                            && !matches!(self.cfg.provider.caps().thinking, crate::providers::Thinking::None);
                        let note = if gated { " · applies with thinking on" } else { "" };
                        self.toast(format!("effort: {}{note}", level.as_deref().unwrap_or("default")));
                        self.cfg.effort = level;
                    }
                    Err(e) => self.push(Role::Error, e),
                }
            }
            "think" => {
                self.cfg.thinking = !self.cfg.thinking;
                let _ = tx.send(Cmd::SetThinking(self.cfg.thinking));
                self.toast(format!("thinking: {}", if self.cfg.thinking { "on" } else { "off" }));
            }
            other if other == "new" || other.starts_with("new ") => {
                let prompt = other["new".len()..].trim();
                if prompt.is_empty() {
                    self.new_session(tx);
                } else if prompt.starts_with('/') {
                    self.push(Role::Error, "a prompt cannot begin with /");
                } else {
                    self.new_session_with(prompt.to_string(), tx);
                }
            }
            other if other == "spawn" || other.starts_with("spawn ") => {
                let prompt = other["spawn".len()..].trim();
                if prompt.is_empty() {
                    self.push(Role::Error, "usage: /spawn <prompt>");
                } else if prompt.starts_with('/') {
                    self.push(Role::Error, "a prompt cannot begin with /");
                } else {
                    self.spawn_session(prompt.to_string());
                }
            }
            "next" => self.go_next(),
            "cwd" => self.push(Role::Info, self.root.display().to_string()),
            "fork" => {
                let _ = tx.send(Cmd::Fork);
            }
            other if other == "theme" || other.starts_with("theme ") => {
                let rest = other.strip_prefix("theme").unwrap_or("").trim();
                if rest.is_empty() {
                    let picker = self.value_picker("theme", self.theme_items(), PickKind::Theme);
                    self.pending = Some(Pending::Pick(picker));
                    self.dirty = true;
                } else if crate::theme::by_name(rest).is_some() {
                    let _ = crate::theme::save(rest);
                    self.palette = Palette::detect(&self.cfg);
                    self.toast(format!("theme: {rest}"));
                } else {
                    self.push(
                        Role::Error,
                        format!("no theme {rest}; use {}", crate::theme::names().join(", ")),
                    );
                }
            }
            other if other == "image" || other.starts_with("image ") => {
                let raw = other.strip_prefix("image").unwrap_or("").trim();
                if raw.is_empty() {
                    self.pending = Some(Pending::Pick(Picker::browse(
                        "image",
                        PickKind::Image,
                        &self.root,
                    )));
                    self.dirty = true;
                } else {
                    match crate::images::attach(raw, &self.root) {
                        Ok(image) => {
                            self.push(Role::Thinking, crate::images::marker(&image));
                            let _ = tx.send(Cmd::Attach(vec![image]));
                        }
                        Err(e) => self.push(Role::Error, e),
                    }
                }
            }
            other if other == "cd" || other.starts_with("cd ") => {
                let raw = other[2..].trim();
                if raw.is_empty() {
                    self.pending = Some(Pending::Pick(Picker::browse(
                        "cd",
                        PickKind::Dir,
                        &self.root,
                    )));
                    self.dirty = true;
                } else {
                    match crate::config::resolve_root(Some(raw), &self.root) {
                        // The worker reports the change once it has happened.
                        Ok(path) => {
                            let _ = tx.send(Cmd::SetRoot(path));
                        }
                        Err(e) => self.push(Role::Error, e),
                    }
                }
            }
            other if other == "verbosity" || other.starts_with("verbosity ") => {
                let level = other.strip_prefix("verbosity").unwrap_or("").trim();
                match level {
                    "" => {
                        let mut picker = Picker::new(
                            "verbosity",
                            self.verbosity_items(),
                            PickKind::Verbosity,
                        );
                        picker.index = Verbosity::ALL.iter().position(|(l, _)| *l == self.verbosity).unwrap_or(1);
                        self.pending = Some(Pending::Pick(picker));
                        self.dirty = true;
                    }
                    level => match Verbosity::parse(level) {
                        Ok(v) => {
                            self.verbosity = v;
                            self.toast(format!("verbosity: {}", v.as_str()));
                        }
                        Err(e) => self.push(Role::Error, e),
                    },
                }
            }
            "shell" => {
                let _ = tx.send(Cmd::Shell);
            }
            "skills" => {
                let items = self.skill_items();
                self.pending = Some(Pending::Pick(Picker::new("skills", items, PickKind::Skill)));
                self.dirty = true;
            }
            other if other == "edit" || other.starts_with("edit ") || other == "editor" || other.starts_with("editor ") => {
                let gui = other == "editor" || other.starts_with("editor ");
                let rest = other.trim_start_matches(if gui { "editor" } else { "edit" }).trim();
                // With no target, the session directory is the target.
                let target = if rest.is_empty() { self.root.display().to_string() } else { rest.to_string() };
                let checked = if rest.is_empty() { Ok(()) } else { check_target(&self.root, &target) };
                match checked {
                    Ok(()) => match editor_argv_for(&self.cfg, crate::config::key_lookup(), gui, &target) {
                        Ok(argv) => {
                            let _ = tx.send(if gui { Cmd::Open(argv) } else { Cmd::Edit(argv) });
                        }
                        Err(e) => self.push(Role::Error, e),
                    },
                    Err(msg) => {
                        // Outside the session, or missing: ask first. A missing file is
                        // created only when its folder is inside the session.
                        let path = self.root.join(&target);
                        let folder_inside = path
                            .parent()
                            .and_then(|p| p.canonicalize().ok())
                            .zip(self.root.canonicalize().ok())
                            .is_some_and(|(p, root)| p.starts_with(root));
                        let create = msg.ends_with("does not exist");
                        if create && !folder_inside {
                            self.push(Role::Error, msg);
                        } else {
                            match editor_argv_for(&self.cfg, crate::config::key_lookup(), gui, &target) {
                                Ok(argv) => {
                                    let question = if create { format!("{target} does not exist: create it and open?") } else { format!("{msg}: open anyway?") };
                                    let items = vec![
                                        PickItem { label: "No".into(), desc: String::new(), value: "no".into(), actions: Vec::new() },
                                        PickItem { label: "Yes".into(), desc: String::new(), value: "yes".into(), actions: Vec::new() },
                                    ];
                                    self.confirm_open = Some((gui, argv, create.then_some(path)));
                                    self.pending = Some(Pending::Pick(Picker::new(&question, items, PickKind::Confirm)));
                                    self.dirty = true;
                                }
                                Err(e) => self.push(Role::Error, e),
                            }
                        }
                    }
                }
            }
            other if other == "model" || other.starts_with("model ") => {
                let rest = other.strip_prefix("model").unwrap_or("").trim();
                if rest.is_empty() {
                    let items = self.model_items();
                    self.pending = Some(Pending::Pick(Picker::new(
                        "model",
                        items,
                        PickKind::Model,
                    )));
                    let _ = tx.send(Cmd::ListModels);
                    self.dirty = true;
                } else {
                    self.set_model(rest, tx);
                }
            }
            other if other == "rename" || other.starts_with("rename ") => {
                let rest = other.strip_prefix("rename").unwrap_or("").trim();
                if rest.is_empty() {
                    self.pending = Some(Pending::RenameCurrent {
                        value: String::new(),
                    });
                    self.dirty = true;
                } else {
                    self.note_after_turn();
                    let _ = tx.send(Cmd::RenameCurrent(rest.to_string()));
                }
            }
            other if other == "queue" || other.starts_with("queue ") => {
                let rest = other.strip_prefix("queue").unwrap_or("").trim();
                self.queue_command(rest);
            }
            other if other == "provider" || other.starts_with("provider ") => {
                let rest = other.strip_prefix("provider").unwrap_or("").trim();
                if rest.is_empty() {
                    let picker =
                        self.value_picker("provider", self.provider_items(), PickKind::Provider);
                    self.pending = Some(Pending::Pick(picker));
                    self.dirty = true;
                } else {
                    self.provider_command(rest, tx);
                }
            }
            other => self.push(Role::Error, crate::help::unknown(other, true)),
        }
    }

    fn answer(&mut self, pending: Pending, key: Key, tx: &Sender<Cmd>) {
        match pending {
            Pending::RenameCurrent { mut value } => {
                match key {
                    Key::Esc => {
                        self.push(Role::Info, "rename cancelled");
                        self.dirty = true;
                    }
                    Key::Enter => {
                        let title = value.trim().to_string();
                        if title.is_empty() {
                            self.push(Role::Error, "the title is empty");
                            self.pending = Some(Pending::RenameCurrent { value });
                        } else {
                            self.note_after_turn();
                            let _ = tx.send(Cmd::RenameCurrent(title.clone()));
                        }
                        self.dirty = true;
                    }
                    Key::Char(c) => {
                        value.push(c);
                        self.pending = Some(Pending::RenameCurrent { value });
                        self.dirty = true;
                    }
                    Key::Backspace => {
                        value.pop();
                        self.pending = Some(Pending::RenameCurrent { value });
                        self.dirty = true;
                    }
                    _ => {
                        self.pending = Some(Pending::RenameCurrent { value });
                    }
                }
                return;
            }
            Pending::GoalReplace { text } => {
                match key {
                    Key::Char('y' | 'Y') => {
                        self.start_goal_now(text, tx);
                        self.pending = None;
                    }
                    Key::Char('n' | 'N') | Key::Esc | Key::Enter => {
                        self.pending = None;
                        self.push(Role::Info, "kept the current goal");
                    }
                    _ => self.pending = Some(Pending::GoalReplace { text }),
                }
                self.dirty = true;
                return;
            }
            Pending::SettingField { key: name, mut value, error } => {
                match key {
                    Key::Esc => self.open_settings_at(Some(&name)),
                    Key::Enter => match self.cfg.set(&name, &value) {
                        Ok(()) => {
                            let _ = tx.send(Cmd::SetConfig(name.clone(), value.clone()));
                            if let Some(file) = self.cfg.file.clone() {
                                if let Err(e) = crate::config::save_setting(&file, &name, &value) {
                                    self.toast_as(e, ToastVariant::Error);
                                }
                            }
                            self.open_settings_at(Some(&name));
                        }
                        Err(reason) => {
                            self.pending = Some(Pending::SettingField { key: name, value, error: reason });
                        }
                    },
                    Key::Char(c) if !c.is_control() => {
                        value.push(c);
                        self.pending = Some(Pending::SettingField { key: name, value, error: String::new() });
                    }
                    Key::Backspace => {
                        value.pop();
                        self.pending = Some(Pending::SettingField { key: name, value, error: String::new() });
                    }
                    _ => self.pending = Some(Pending::SettingField { key: name, value, error }),
                }
                self.dirty = true;
                return;
            }
            Pending::ProviderForm {
                name,
                mut fields,
                mut at,
            } => {
                let label = fields.get(at).map(|f| f.0.clone()).unwrap_or_default();
                match key {
                    Key::Esc => {
                        self.push(Role::Info, "provider cancelled");
                        self.dirty = true;
                    }
                    // The dialect is chosen from a list: Left, Right and Space step it.
                    Key::Left | Key::Right | Key::Char(' ') if label == "dialect" => {
                        let current = fields[at].1.clone();
                        let next = match DIALECTS.iter().position(|d| *d == current) {
                            None => 0,
                            Some(i) if matches!(key, Key::Left) => (i + DIALECTS.len() - 1) % DIALECTS.len(),
                            Some(i) => (i + 1) % DIALECTS.len(),
                        };
                        fields[at].1 = DIALECTS[next].to_string();
                        self.pending = Some(Pending::ProviderForm { name, fields, at });
                        self.dirty = true;
                    }
                    // Typed text cannot reach the dialect.
                    Key::Char(_) | Key::Backspace if label == "dialect" => {
                        self.pending = Some(Pending::ProviderForm { name, fields, at });
                    }
                    // Tab on the model opens the models to choose from.
                    Key::Tab if label == "model" => {
                        self.open_model_picker(name, fields, at);
                        self.dirty = true;
                    }
                    Key::Enter => {
                        if at + 1 < fields.len() {
                            at += 1;
                            self.form_caret = fields.get(at).map_or(0, |f| f.1.len());
                            self.pending = Some(Pending::ProviderForm { name, fields, at });
                        } else {
                            self.finish_provider_form(name, fields);
                        }
                        self.dirty = true;
                    }
                    Key::Char(c) => {
                        if let Some(field) = fields.get_mut(at) {
                            let caret = self.form_caret.min(field.1.len());
                            field.1.insert(caret, c);
                            self.form_caret = caret + c.len_utf8();
                        }
                        self.pending = Some(Pending::ProviderForm { name, fields, at });
                        self.dirty = true;
                    }
                    Key::Backspace => {
                        if let Some(field) = fields.get_mut(at) {
                            let caret = self.form_caret.min(field.1.len());
                            if let Some(prev) = field.1[..caret].chars().last() {
                                let from = caret - prev.len_utf8();
                                field.1.replace_range(from..caret, "");
                                self.form_caret = from;
                            }
                        }
                        self.pending = Some(Pending::ProviderForm { name, fields, at });
                        self.dirty = true;
                    }
                    // Left and Right move the caret through a text field.
                    Key::Left | Key::Right if label != "dialect" => {
                        if let Some(field) = fields.get(at) {
                            let caret = self.form_caret.min(field.1.len());
                            self.form_caret = if matches!(key, Key::Left) {
                                field.1[..caret].chars().last().map_or(0, |c| caret - c.len_utf8())
                            } else {
                                field.1[caret..].chars().next().map_or(caret, |c| caret + c.len_utf8())
                            };
                        }
                        self.pending = Some(Pending::ProviderForm { name, fields, at });
                        self.dirty = true;
                    }
                    // Back to an earlier field to fix it; each field keeps its text.
                    Key::Up | Key::BackTab => {
                        at = at.saturating_sub(1);
                        self.form_caret = fields.get(at).map_or(0, |f| f.1.len());
                        self.pending = Some(Pending::ProviderForm { name, fields, at });
                        self.dirty = true;
                    }
                    Key::Down => {
                        at = (at + 1).min(fields.len().saturating_sub(1));
                        self.form_caret = fields.get(at).map_or(0, |f| f.1.len());
                        self.pending = Some(Pending::ProviderForm { name, fields, at });
                        self.dirty = true;
                    }
                    _ => {
                        self.pending = Some(Pending::ProviderForm { name, fields, at });
                    }
                }
                return;
            }
            Pending::AllowRule { mut value } => {
                match key {
                    Key::Esc => {
                        self.pending = None;
                        self.push(Role::Info, "allow cancelled");
                        self.dirty = true;
                    }
                    Key::Enter => {
                        let shape = value.trim().to_string();
                        if shape.is_empty() {
                            self.push(Role::Error, "allow: a shape is needed");
                            self.pending = Some(Pending::AllowRule { value });
                        } else {
                            self.pending = None;
                            self.save_rule(&shape, tx);
                        }
                        self.dirty = true;
                    }
                    Key::Char(c) if !c.is_control() => {
                        value.push(c);
                        self.pending = Some(Pending::AllowRule { value });
                        self.dirty = true;
                    }
                    Key::Backspace => {
                        value.pop();
                        self.pending = Some(Pending::AllowRule { value });
                        self.dirty = true;
                    }
                    _ => {
                        self.pending = Some(Pending::AllowRule { value });
                    }
                }
                return;
            }
            Pending::KeyEntry {
                provider,
                var,
                mut value,
                status,
            } => {
                match key {
                    Key::Esc => {
                        self.onboard = false;
                        self.pending = None;
                        self.push(Role::Info, "no key entered; nothing saved");
                        self.quit = true;
                        self.dirty = true;
                    }
                    Key::Enter => self.submit_key(provider, var, value, tx),
                    Key::Char(c) if !c.is_control() => {
                        value.push(c);
                        self.pending = Some(Pending::KeyEntry { provider, var, value, status });
                        self.dirty = true;
                    }
                    Key::Backspace => {
                        value.pop();
                        self.pending = Some(Pending::KeyEntry { provider, var, value, status });
                        self.dirty = true;
                    }
                    _ => {
                        self.pending = Some(Pending::KeyEntry { provider, var, value, status });
                    }
                }
                return;
            }
            Pending::Prompt {
                label,
                mut value,
                rename_id,
            } => {
                match key {
                    Key::Esc => {
                        self.push(Role::Info, "rename cancelled");
                        self.dirty = true;
                    }
                    Key::Enter => {
                        let _ = tx.send(Cmd::Rename(rename_id, value.clone()));
                        self.dirty = true;
                    }
                    Key::Char(c) => {
                        value.push(c);
                        self.pending = Some(Pending::Prompt {
                            label,
                            value,
                            rename_id,
                        });
                        self.dirty = true;
                    }
                    Key::Backspace => {
                        value.pop();
                        self.pending = Some(Pending::Prompt {
                            label,
                            value,
                            rename_id,
                        });
                        self.dirty = true;
                    }
                    _ => {
                        self.pending = Some(Pending::Prompt {
                            label,
                            value,
                            rename_id,
                        });
                    }
                }
                return;
            }
            Pending::ConfirmDelete { id, picker, .. } => {
                let mut picker = *picker;
                if matches!(key, Key::Char('y') | Key::Char('Y') | Key::Enter) {
                    let _ = tx.send(Cmd::Delete(id.clone()));
                    self.push(Role::Info, format!("deleted {id}"));
                    picker.items.retain(|item| item.value != id);
                    picker.reset();
                }
                // Back to the list either way, so the next pick is one key away.
                self.pending = Some(Pending::Pick(picker));
                self.dirty = true;
                return;
            }
            Pending::Pick(mut picker) => {
                match key {
                    Key::Char(_) | Key::Backspace | Key::Delete | Key::DeleteWord(_) | Key::Word(_)
                    | Key::Left | Key::Right | Key::Home | Key::End | Key::Ctrl('a' | 'u' | 'k' | 'w' | 'v')
                        if picker.kind == PickKind::Editor =>
                    {
                        self.follow_tail();
                        edit_line(&mut self.input, &mut self.cursor, &key, &self.clip);
                        self.sync_editor_picker(picker);
                        return;
                    }
                    Key::Tab | Key::Enter if picker.kind == PickKind::Editor => {
                        if let Some(choice) = picker.selected() {
                            let (parent, _) = editor_path_parts(&picker.filter);
                            let name = if choice.label == "./" && !parent.is_empty() { "" } else { &choice.label };
                            self.input = format!("/editor {parent}{name}");
                            self.cursor = self.input.len();
                        }
                        if key == Key::Enter {
                            self.submit(tx, false);
                        }
                        self.dirty = true;
                        return;
                    }
                    // Typing edits the draft, and the menu follows its `@` text.
                    Key::Char(_) | Key::Backspace | Key::Delete | Key::DeleteWord(_) | Key::Word(_) | Key::Ctrl('a' | 'u' | 'k' | 'w')
                        if picker.kind == PickKind::Mention =>
                    {
                        self.follow_tail();
                        edit_line(&mut self.input, &mut self.cursor, &key, &self.clip);
                        self.pending = Some(Pending::Pick(picker));
                        self.sync_mention();
                        return;
                    }
                    Key::Tab | Key::Enter | Key::Right | Key::Left if picker.kind == PickKind::Mention => {
                        let choice = picker.selected().cloned();
                        let folder = choice.as_ref().is_some_and(|c| c.label.ends_with('/'));
                        match (key, choice) {
                            (Key::Left, _) => {
                                picker.parent();
                            }
                            // Right and Tab open a folder in the menu; nothing is inserted.
                            (Key::Right | Key::Tab, Some(c)) if folder => {
                                picker.current = std::path::PathBuf::from(&c.value);
                                picker.reload();
                            }
                            // The `../` row climbs to the parent of the root, and inserts nothing.
                            (Key::Enter, Some(c)) if c.label == "../" => {
                                picker.current = std::path::PathBuf::from(&c.value);
                                picker.reload();
                            }
                            (Key::Enter | Key::Tab, Some(c)) if !is_mention_skill(&picker, &c) && !std::path::Path::new(&c.value).starts_with(&picker.root) => {
                                let line = format!("{} is outside the session root {}", outside_name(&picker, &c), self.root.display());
                                self.push(Role::Error, line);
                            }
                            (Key::Enter | Key::Tab, Some(c)) => {
                                let text = mention_text(&picker, &c);
                                self.insert_mention(picker.at, &text);
                                self.dirty = true;
                                return;
                            }
                            _ => {}
                        }
                        self.pending = Some(Pending::Pick(picker));
                        self.dirty = true;
                        return;
                    }
                    Key::Esc if picker.form.is_some() => {
                        if let Some(form) = picker.form.take() {
                            let (name, fields, at) = *form;
                            self.pending = Some(Pending::ProviderForm { name, fields, at });
                        }
                        self.dirty = true;
                        return;
                    }
                    Key::Up => picker.move_by(-1),
                    Key::Down => picker.move_by(1),
                    Key::PageUp => picker.move_by(-(picker.window as isize)),
                    Key::PageDown => picker.move_by(picker.window as isize),
                    Key::Backspace => {
                        if picker.prefix.is_some() && picker.filter.is_empty() {
                            if picker.kind == PickKind::Command {
                                // Backspacing the slash leaves command editing.
                                self.input.clear();
                                self.cursor = 0;
                            } else {
                                // Backspacing the space returns to the command.
                                let prefix = picker.prefix.clone().unwrap_or_default();
                                self.input = prefix.trim_end().to_string();
                                self.cursor = self.input.len();
                                self.pending = None;
                                self.sync_menu();
                            }
                            self.dirty = true;
                            return;
                        }
                        picker.filter_pop();
                        self.mirror_picker(&picker);
                    }
                    Key::Char(c)
                        if picker.prefix.is_none()
                            && matches!(picker.kind, PickKind::Dir | PickKind::Image)
                            && matches!(c, '/' | '~' | '.') =>
                    {
                        // A typed path takes over from the browser.
                        self.input.push(c);
                        self.cursor = self.input.len();
                        self.dirty = true;
                        return;
                    }
                    // Space switches the selected provider on or off, and saves it.
                    Key::Char(' ') if picker.kind == PickKind::Provider && picker.prefix.is_none() => {
                        if let Some(choice) = picker.selected().cloned() {
                            let name = choice.value;
                            let enable = self.cfg.provider_disabled(&name);
                            let key = format!("provider.{name}.enabled");
                            let text = if enable { "true" } else { "false" };
                            match crate::config::save_setting(&self.config_path, &key, text) {
                                Ok(()) => {
                                    let _ = self.cfg.set(&key, text);
                                    self.toast(format!("{name}: {}", if enable { "on" } else { "off" }));
                                }
                                Err(e) => self.push(Role::Error, e),
                            }
                        }
                        self.dirty = true;
                        return;
                    }
                    Key::Ctrl('e') if picker.kind == PickKind::Provider => {
                        if let Some(choice) = picker.selected().cloned() {
                            self.configure_provider(&choice.value);
                        }
                        self.dirty = true;
                        return;
                    }
                    Key::Char(c) if picker.prefix.is_some() => {
                        picker.filter_push(c);
                        self.mirror_picker(&picker);
                        if picker.filter.contains(' ') {
                            // The word is done: open the next value list, or
                            // hand free text such as `add work` to the composer.
                            self.pending = None;
                            self.sync_menu();
                            return;
                        }
                    }
                    // Ctrl+N starts a session from the session picker. `new` is no
                    // longer a footer action, so the key is handled here.
                    Key::Ctrl('n') if picker.kind == PickKind::Session => {
                        self.new_session_from_picker(tx);
                        self.dirty = true;
                        return;
                    }
                    // A Ctrl key runs the row action the footer names. Letters never
                    // do: they always type into the filter.
                    Key::Ctrl(c) if picker.action(c).is_some() => {
                        match picker.action(c).unwrap_or_default() {
                            // Ctrl+A toggles the sessions in this directory; the typed filter stays.
                            "current directory" => {
                                picker.here = !picker.here;
                                let (title, items, tags) = self.session_items(picker.here);
                                picker.title = title;
                                picker.items = items;
                                picker.tags = tags;
                                picker.reset();
                                self.pending = Some(Pending::Pick(picker));
                            }
                            // `new` opens a provider config under a free name, through the
                            // same `provider add` path the command uses.
                            "new" if picker.kind == PickKind::Provider => {
                                let mut name = "new".to_string();
                                let mut count = 2;
                                while crate::providers::Provider::parse(&name).is_ok()
                                    || self.cfg.named.iter().any(|p| p.name == name)
                                {
                                    name = format!("new-{count}");
                                    count += 1;
                                }
                                self.dirty = true;
                                self.run_command(&format!("provider add {name}"), tx);
                                return;
                            }
                            "new" => self.new_session_from_picker(tx),
                            "rename" => {
                                if let Some(choice) = picker.selected() {
                                    let id = choice.value.clone();
                                    self.pending = Some(Pending::Prompt {
                                        label: format!("new title for {id}"),
                                        value: String::new(),
                                        rename_id: id,
                                    });
                                }
                            }
                            "add" => {
                                self.pending = Some(Pending::AllowRule { value: String::new() });
                            }
                            "configure" => {
                                if let Some(choice) = picker.selected().cloned() {
                                    self.configure_provider(&choice.value);
                                }
                            }
                            "use" => {
                                if let Some(choice) = picker.selected().cloned() {
                                    self.use_provider(&choice.value, tx);
                                }
                            }
                            "allow" => {
                                if let Some(choice) = picker.selected() {
                                    let shape = choice.value.trim_start_matches("asked:").to_string();
                                    self.save_rule(&shape, tx);
                                    picker.items = self.mode_items();
                                    picker.offset = picker.offset.min(picker.index);
                                }
                                self.pending = Some(Pending::Pick(picker));
                            }
                            "favourite" => {
                                if let Some(choice) = picker.selected().cloned() {
                                    match toggle_favourite(&self.favourites_path(), &choice.value) {
                                        Ok(now) => {
                                            let word = if now { "favourite" } else { "unfavourite" };
                                            self.toast(format!("{word}: {}", choice.label));
                                            // The row may move to the top, so the highlight follows its value.
                                            picker.items = self.model_items();
                                            picker.index = picker.items.iter().position(|i| i.value == choice.value).unwrap_or(0);
                                        }
                                        Err(e) => self.push(Role::Error, format!("favourite: {e}")),
                                    }
                                }
                                self.pending = Some(Pending::Pick(picker));
                            }
                            "revoke" => {
                                if let Some(choice) = picker.selected() {
                                    let value = choice.value.clone();
                                    let shape = value.trim_start_matches("allow:").to_string();
                                    let always = self
                                        .allows
                                        .iter()
                                        .any(|(s, a)| s == &shape && *a);
                                    self.allows.retain(|(s, _)| s != &shape);
                                    let _ = tx.send(Cmd::RevokeAllow {
                                        shape: shape.clone(),
                                        always,
                                    });
                                    picker.items.retain(|i| i.value != value);
                                    picker.index = picker.index.min(picker.items.len().saturating_sub(1));
                                    picker.offset = picker.offset.min(picker.index);
                                    self.push(Role::Info, format!("revoked {shape}"));
                                    self.pending = Some(Pending::Pick(picker));
                                }
                            }
                            // A provider is deleted at once; a built-in cannot be
                            // deleted, only switched off with space.
                            "delete" if picker.kind == PickKind::Provider => {
                                if let Some(choice) = picker.selected().cloned() {
                                    let name = choice.value;
                                    if self.cfg.named.iter().any(|n| n.name == name) {
                                        self.cfg.named.retain(|n| n.name != name);
                                        match crate::config::save_named(&self.config_path, &self.cfg.named) {
                                            Ok(()) => {
                                                if self.cfg.active_name == name {
                                                    let _ = self.cfg.set_active("deepseek");
                                                }
                                                self.toast(format!("deleted {name}"));
                                            }
                                            Err(e) => self.push(Role::Error, e),
                                        }
                                    } else {
                                        self.toast_as(format!("{name} is built in; switch it off with space"), ToastVariant::Warning);
                                    }
                                }
                            }
                            "delete" => {
                                if let Some(choice) = picker.selected() {
                                    let id = choice.value.clone();
                                    let title = crate::store::Log::list(&self.sessions_dir)
                                        .into_iter()
                                        .find(|m| m.id == id)
                                        .map(|m| m.title)
                                        .unwrap_or_default();
                                    self.pending = Some(Pending::ConfirmDelete {
                                        id,
                                        title,
                                        picker: Box::new(picker),
                                    });
                                }
                            }
                            // A row action the picker does not run here keeps the picker open.
                            _ => self.pending = Some(Pending::Pick(picker)),
                        }
                        self.dirty = true;
                        return;
                    }
                    // The settings form steps a value on Space or the arrows; Space
                    // never reaches the filter there.
                    Key::Char(' ') | Key::Right | Key::Left if picker.kind == PickKind::Settings => {
                        let dir = if matches!(key, Key::Left) { -1 } else { 1 };
                        self.step_setting(&mut picker, dir, tx);
                        self.pending = Some(Pending::Pick(picker));
                        return;
                    }
                    // The provider list is short, so its letters are keys, not a filter.
                    Key::Char(c) => picker.filter_push(c),
                    Key::Tab if picker.kind == PickKind::Command => {
                        if let Some(choice) = picker.selected() {
                            let word = choice.value.trim_start_matches('/').to_string();
                            let values = self.argument_picker(&word, "").is_some();
                            // Values open their picker, free text gets its
                            // space, and a bare command waits for Enter.
                            self.input = if values || FREE_TEXT.contains(&word.as_str()) {
                                format!("/{word} ")
                            } else {
                                format!("/{word}")
                            };
                            self.cursor = self.input.len();
                            if values {
                                self.sync_menu();
                            }
                        }
                        self.dirty = true;
                        return;
                    }
                    Key::Tab | Key::Right if matches!(picker.kind, PickKind::Dir | PickKind::Image) => {
                        // Tab and Right open; `./` is already open.
                        if let Some(choice) = picker.selected().cloned() {
                            if choice.label.ends_with('/') && choice.label != "./" {
                                picker.current = std::path::PathBuf::from(&choice.value);
                                picker.reload();
                            }
                        }
                    }
                    Key::Left if matches!(picker.kind, PickKind::Dir | PickKind::Image) => {
                        picker.parent();
                    }
                    Key::Enter if picker.kind == PickKind::Command => {
                        match picker.selected() {
                            Some(choice) => {
                                self.input = choice.value.clone();
                                self.cursor = self.input.len();
                                self.submit(tx, false);
                            }
                            None => {
                                // Nothing matches what was typed: say so, keep the draft
                                // selected so the next key replaces it, not extends it.
                                // The picker closes, so that key goes to the composer.
                                let typed = self.input.trim_start_matches('/').split_whitespace().next().unwrap_or("").to_string();
                                self.push(Role::Error, crate::help::unknown(&typed, true));
                                self.anchor = Some(0);
                                self.cursor = self.input.len();
                                self.dirty = true;
                            }
                        }
                        return;
                    }
                    Key::Enter => {
                        if picker.kind == PickKind::Session
                            && picker.selected().is_none()
                            && !picker.filter.trim().is_empty()
                        {
                            self.pending = Some(Pending::Pick(self.search_picker(&picker.filter)));
                            self.dirty = true;
                            return;
                        }
                        let Some(choice) = picker.selected().cloned() else {
                            self.pending = Some(Pending::Pick(picker));
                            self.dirty = true;
                            return;
                        };
                        match picker.kind {
                            PickKind::Agent => {
                                self.agent = choice.value.clone();
                                let _ = tx.send(Cmd::SetAgent(choice.value.clone()));
                            }
                            PickKind::Session => self.resume(choice.value, tx),
                            PickKind::Model => {
                                // A row from another provider names it as "provider::model".
                                match choice.value.split_once("::") {
                                    Some((provider, model)) => match self.set_provider(provider, tx) {
                                        Ok(()) => self.set_model(model, tx),
                                        Err(e) => self.push(Role::Error, e),
                                    },
                                    None => self.set_model(&choice.value, tx),
                                }
                            }
                            PickKind::Mode if choice.value == "add-rule" => {
                                self.pending = Some(Pending::AllowRule { value: String::new() });
                                self.dirty = true;
                                return;
                            }
                            PickKind::Mode if choice.value.starts_with("asked:") => {
                                let shape = choice.value.trim_start_matches("asked:").to_string();
                                self.pending = Some(Pending::AllowRule { value: shape });
                                self.dirty = true;
                                return;
                            }
                            PickKind::Mode if choice.value.starts_with("allow:") => {
                                // An allow row is not a mode; choosing it does nothing.
                                self.pending = Some(Pending::Pick(picker));
                                self.dirty = true;
                                return;
                            }
                            PickKind::Mode => self.set_mode(&choice.value, tx),
                            PickKind::Keys => {}
                            PickKind::Todo => {
                                if let Ok(n) = choice.value.parse::<u64>() {
                                    self.show_todo(n);
                                }
                            }
                            PickKind::ProviderModel => {
                                if let Some(form) = picker.form.take() {
                                    let (name, mut fields, _) = *form;
                                    let model_at = fields.iter().position(|f| f.0 == "model").unwrap_or(1);
                                    if choice.value != TYPE_ANOTHER {
                                        fields[model_at].1 = choice.value.clone();
                                    }
                                    self.pending = Some(Pending::ProviderForm { name, fields, at: model_at });
                                }
                                self.dirty = true;
                                return;
                            }
                            PickKind::Settings => {
                                let key = choice.value.clone();
                                if is_text_setting(&key) {
                                    // Starts empty: the row shows the current value, and typing gives the new one.
                                    self.pending = Some(Pending::SettingField { key, value: String::new(), error: String::new() });
                                } else if key == "api_key" {
                                    match self.provider_key_var(&self.cfg.active_name.clone()) {
                                        Some(var) => {
                                            self.pending = Some(Pending::KeyEntry {
                                                provider: self.cfg.active_name.clone(),
                                                var,
                                                value: String::new(),
                                                status: String::new(),
                                            });
                                        }
                                        None => {
                                            self.push(Role::Error, "this provider has no key to set");
                                            self.pending = Some(Pending::Pick(picker));
                                        }
                                    }
                                } else {
                                    self.step_setting(&mut picker, 1, tx);
                                    self.pending = Some(Pending::Pick(picker));
                                }
                                self.dirty = true;
                                return;
                            }
                            PickKind::Verbosity => {
                                self.verbosity = Verbosity::parse(&choice.value).unwrap_or(self.verbosity);
                                self.toast(format!("verbosity: {}", choice.value));
                            }
                            PickKind::Confirm => {
                                if let Some((gui, argv, create)) = self.confirm_open.take() {
                                    if choice.value == "yes" {
                                        let made = match &create {
                                            Some(path) => std::fs::write(path, "").map_err(|e| e.to_string()),
                                            None => Ok(()),
                                        };
                                        match made {
                                            Ok(()) => {
                                                let _ = tx.send(if gui { Cmd::Open(argv) } else { Cmd::Edit(argv) });
                                            }
                                            Err(e) => self.push(Role::Error, e),
                                        }
                                    }
                                }
                            }
                            PickKind::Skill => {
                                let name = choice.value.clone();
                                let enable = self.cfg.skill_disabled(&name);
                                let key = format!("skill.{name}.enabled");
                                let text = if enable { "true" } else { "false" };
                                match crate::config::save_setting(&self.config_path, &key, text) {
                                    Ok(()) => {
                                        let _ = self.cfg.set(&key, text);
                                        // The running session picks this up on /reload.
                                        self.toast(format!("{name}: {} · applies on /reload", if enable { "on" } else { "off" }));
                                    }
                                    Err(e) => self.push(Role::Error, e),
                                }
                            }
                            PickKind::Theme => {
                                let _ = crate::theme::save(&choice.value);
                                if let Some(theme) = crate::theme::by_name(&choice.value) {
                                    self.palette = self.palette.with_theme(theme);
                                }
                                // Chosen, so closing must not restore.
                                self.preview_from = None;
                                self.toast(format!("theme: {}", choice.value));
                            }
                            PickKind::Provider if self.onboard => {
                                self.choose_onboard_provider(&choice.value, tx);
                            }
                            // Enter opens the form; switching is `u`.
                            PickKind::Provider => {
                                self.configure_provider(&choice.value);
                                self.dirty = true;
                                return;
                            }
                            PickKind::Dir => {
                                // Enter chooses. The typed command keeps the jail
                                // and root-change logic in one place.
                                self.run_command(&format!("cd {}", choice.value), tx);
                                self.dirty = true;
                                return;
                            }
                            PickKind::Command | PickKind::Mention | PickKind::Editor => {}
                            // An argument row runs its command with the value, and the typed argument clears below.
                            PickKind::Effort => self.run_command(&format!("effort {}", choice.value), tx),
                            PickKind::Change => self.run_command(&format!("change {}", choice.value), tx),
                            PickKind::SkillName => self.run_command(&format!("skill {}", choice.value), tx),
                            // The viewer closes on Enter; the picker was taken from `pending`, so nothing stays open.
                            PickKind::Help => {}
                            PickKind::Message => {
                                let Some(i) = self.message_at else {
                                    self.dirty = true;
                                    return;
                                };
                                match choice.value.as_str() {
                                    "Jump" => self.jump_to(i),
                                    "Revert" => self.open_revert(),
                                    "Copy" => {
                                        let text = self.entries[i].text.clone();
                                        self.copy(text);
                                    }
                                    "Fork" => {
                                        let _ = tx.send(Cmd::ForkAt(self.user_ordinal(i)));
                                    }
                                    _ => {}
                                }
                                self.dirty = true;
                                return;
                            }
                            PickKind::Background => {
                                // A row drills into the child's steps or the job's log; Escape returns here.
                                if let Some(id) = choice.value.strip_prefix("agent:") {
                                    let lines = self.children_run.iter().find(|c| c.call == id).map(|c| c.lines.join("\n")).unwrap_or_default();
                                    let name = self.children_run.iter().find(|c| c.call == id).map(|c| c.name.clone()).unwrap_or_default();
                                    self.pending = Some(Pending::Pick(Self::viewer(&name, &lines)));
                                } else if let Some(id) = choice.value.strip_prefix("job:") {
                                    let log = id.parse::<u64>().ok().and_then(|id| self.job_rows.iter().find(|j| j.id == id)).map(|j| j.log.clone());
                                    let text = log.map(|p| tail_text(&p, 300)).unwrap_or_default();
                                    self.pending = Some(Pending::Pick(Self::viewer("job log", &text)));
                                } else {
                                    self.pending = Some(Pending::Pick(picker));
                                    self.dirty = true;
                                    return;
                                }
                                self.bg_back = true;
                                self.dirty = true;
                                return;
                            }
                            PickKind::Revert => {
                                if choice.value == "yes" {
                                    if let Some(i) = self.message_at.take() {
                                        let _ = tx.send(Cmd::Revert(self.user_ordinal(i)));
                                    }
                                }
                                self.dirty = true;
                                return;
                            }
                            PickKind::Image => {
                                if choice.label.ends_with('/') {
                                    picker.current = std::path::PathBuf::from(&choice.value);
                                    picker.reload();
                                    self.pending = Some(Pending::Pick(picker));
                                    self.dirty = true;
                                    return;
                                }
                                match crate::images::attach(&choice.value, &self.root) {
                                    Ok(image) => {
                                        self.push(Role::Thinking, crate::images::marker(&image));
                                        let _ = tx.send(Cmd::Attach(vec![image]));
                                    }
                                    Err(e) => self.push(Role::Error, e),
                                }
                            }
                        }
                        if picker.prefix.is_some() {
                            self.input.clear();
                            self.cursor = 0;
                        }
                        self.dirty = true;
                        return;
                    }
                    Key::Esc => {
                        if picker.kind == PickKind::Help && self.bg_back {
                            self.bg_back = false;
                            self.open_background();
                            return;
                        }
                        if self.onboard {
                            self.push(Role::Info, "no key entered; nothing saved");
                            self.quit = true;
                        }
                        self.dirty = true;
                        return;
                    }
                    _ => {}
                }
                self.pending = Some(Pending::Pick(picker));
                self.dirty = true;
            }
            Pending::Confirm { what, reply, always } => {
                let answer = match key {
                    Key::Char('y' | 'Y') | Key::Enter => Answer::Yes,
                    Key::Char('s' | 'S') if always => Answer::Session,
                    Key::Char('a' | 'A') if always => Answer::Always,
                    Key::Char('n' | 'N') => Answer::No,
                    // Esc declines and stops the turn, so the prompt comes back.
                    Key::Esc => {
                        self.cancel.store(true, Ordering::Relaxed);
                        Answer::No
                    }
                    _ => {
                        self.pending = Some(Pending::Confirm { what, reply, always });
                        return;
                    }
                };
                // The tool row carries the result, a decline included, so
                // the answer needs no row of its own.
                let _ = reply.send(answer);
                self.dirty = true;
            }
            Pending::Question {
                q,
                opts,
                reply,
                mode,
                mut typed,
            } => match mode {
                AskMode::Choose => match key {
                    Key::Esc => {
                        self.cancel.store(true, Ordering::Relaxed);
                        let _ = reply.send(None);
                        self.dirty = true;
                    }
                    Key::Char('y') | Key::Char('Y') if yes_no(&opts) && !self.ask_multiple => {
                        let _ = reply.send(Some(vec![opts[0].clone()]));
                        self.dirty = true;
                    }
                    Key::Char('n') | Key::Char('N') if yes_no(&opts) && !self.ask_multiple => {
                        let _ = reply.send(Some(vec![opts[1].clone()]));
                        self.dirty = true;
                    }
                    Key::Char(c) if c.is_ascii_digit() => {
                        let n = c.to_digit(10).unwrap_or(0) as usize;
                        let valid = n >= 1 && n <= opts.len();
                        if valid && !self.ask_multiple {
                            let _ = reply.send(Some(vec![opts[n - 1].clone()]));
                        } else {
                            // Several picks: the key marks or unmarks. Out of
                            // range: the question stays open.
                            if valid {
                                if let Some(m) = self.ask_marked.get_mut(n - 1) {
                                    *m = !*m;
                                }
                            }
                            self.pending = Some(Pending::Question { q, opts, reply, mode: AskMode::Choose, typed });
                        }
                        self.dirty = true;
                    }
                    Key::Enter if self.ask_multiple => {
                        let picked: Vec<String> =
                            opts.iter().zip(&self.ask_marked).filter(|(_, m)| **m).map(|(o, _)| o.clone()).collect();
                        if picked.is_empty() {
                            self.pending = Some(Pending::Question { q, opts, reply, mode: AskMode::Choose, typed });
                        } else {
                            let _ = reply.send(Some(picked));
                        }
                        self.dirty = true;
                    }
                    // Typing starts the answer, keeping the key typed.
                    Key::Char(c) => {
                        if c != ' ' {
                            typed.push(c);
                        }
                        self.ask_caret = typed.len();
                        self.pending = Some(Pending::Question { q, opts, reply, mode: AskMode::Custom, typed });
                        self.dirty = true;
                    }
                    _ => {
                        self.pending = Some(Pending::Question {
                            q,
                            opts,
                            reply,
                            mode: AskMode::Choose,
                            typed,
                        });
                    }
                },
                AskMode::Custom => match key {
                    Key::Esc => {
                        self.cancel.store(true, Ordering::Relaxed);
                        let _ = reply.send(None);
                        self.dirty = true;
                    }
                    Key::Enter if typed.is_empty() => {
                        self.pending = Some(Pending::Question { q, opts, reply, mode: AskMode::Custom, typed });
                    }
                    Key::Enter => {
                        let _ = reply.send(Some(vec![typed.clone()]));
                        self.dirty = true;
                    }
                    key => {
                        if edit_line(&mut typed, &mut self.ask_caret, &key, &self.clip) {
                            self.dirty = true;
                        }
                        self.pending = Some(Pending::Question { q, opts, reply, mode: AskMode::Custom, typed });
                    }
                },
            },
        }
    }

    /// A frame is due only when a key or event arrived or something visible
    /// changed. Nothing redraws on a timer.
    fn wants_render(&self, redraw: bool) -> bool {
        redraw || self.dirty
    }

    /// The spinner advances at most ten times a second while a tool runs.
    fn spinner_due(&self) -> bool {
        (self.tool.as_ref().is_some_and(|row| row.running) || self.thinking_row().is_some())
            && self.last_redraw.elapsed() >= Duration::from_millis(100)
    }

    /// What a task cost, where imp knows the provider's prices.
    fn task_cost(&self, hit: u64, miss: u64, out: u64) -> Option<f64> {
        (self.cfg.provider == crate::providers::Provider::DeepSeek)
            .then(|| crate::pricing::cost(&self.cfg.model, crate::pricing::now(), hit, miss, out))
            .flatten()
    }

    /// Start counting a task: its time, steps, and tokens.
    fn begin_task(&mut self) {
        // Ctrl+E reaches the rows of the latest turn only.
        self.tool = None;
        self.done.clear();
        let now = Instant::now();
        let s = &mut self.status;
        (s.task_start, s.steps, s.chars, s.task_usage, s.quiet_since) = (Some(now), 0, 0, (0, 0, 0), Some(now));
    }

    /// `⠋ thinking · 4s` while the model works and nothing shows it.
    fn thinking_row(&self) -> Option<(Role, Line)> {
        let since = self.status.quiet_since?;
        let busy = self.status.streaming && self.pending.is_none();
        let tool = self.tool.as_ref().is_some_and(|row| row.running);
        (busy && !tool).then(|| {
            use crate::render::{Span, Style};
            let glyph = spinner_frame(self.spinner);
            let rest = format!(" thinking · {}", span(since.elapsed()));
            (
                Role::Thinking,
                Line::Spans(vec![
                    Span::styled(glyph, Style::default()),
                    Span::styled(rest, Style { italic: true, ..Style::default() }),
                ]),
            )
        })
    }

    /// Ids of live sessions whose agent is working.
    /// Each open session's mark, keyed by session id. A closed session has none.
    fn session_marks(&self) -> Vec<(String, char)> {
        let frame = spinner_frame(self.spinner);
        let mut out = Vec::new();
        let mut add = |worker: Option<&Worker>, waiting: bool, streaming: bool, failed: bool, replied: bool| {
            let Some(id) = worker.and_then(|w| w.2.lock().ok().map(|s| s.clone())).filter(|s| !s.is_empty()) else {
                return;
            };
            if let Some(mark) = state_mark(waiting, streaming, failed, replied, frame) {
                out.push((id, mark));
            }
        };
        let asking = |pending: &Option<Pending>| matches!(pending, Some(Pending::Confirm { .. } | Pending::Question { .. }));
        add(self.worker.as_ref(), asking(&self.pending), self.status.streaming, self.failed, self.replied);
        for p in self.panes.iter().flatten() {
            add(p.worker.as_ref(), asking(&p.pending), p.status.streaming, p.failed, p.replied);
        }
        // A session that is not open shows the marks it saved. An open one keeps its live state.
        for meta in crate::store::Log::listing(&self.sessions_dir) {
            if out.iter().any(|(id, _)| *id == meta.id) {
                continue;
            }
            if let Some(mark) = state_mark(meta.waiting, false, false, meta.unread, frame) {
                out.push((meta.id, mark));
            }
        }
        out
    }

    /// `/bind <chord> <command>`: the last word is the command, the rest is the chord
    /// (`ctrl+x n /model`). Saved to the config and applied at once.
    fn bind_command(&mut self, rest: &str) {
        let words: Vec<&str> = rest.split_whitespace().collect();
        let Some((command, chord_words)) = words.split_last() else {
            // A bare `/bind` captures the keys: Enter fills the command, Esc cancels.
            self.capturing = Some(Vec::new());
            self.input.clear();
            self.cursor = 0;
            self.toast("press the keys, Enter to bind, Esc to cancel");
            return;
        };
        if chord_words.is_empty() || !command.starts_with('/') {
            self.push(Role::Info, "usage: /bind <chord> <command>, such as /bind ctrl+x n /model");
            return;
        }
        match self.save_binding(&chord_words.join("-"), command) {
            Ok(chord) => self.push(Role::Info, format!("bound {chord} to {command}")),
            Err(reason) => self.push(Role::Error, reason),
        }
    }

    /// Save one binding to the config and the session. Returns the chord in config form.
    fn save_binding(&mut self, chord_text: &str, command: &str) -> Result<String, String> {
        let chord = normalize_chord(chord_text);
        crate::config::parse_chord(&chord)?;
        if !command.starts_with('/') {
            return Err(format!("{command} is not a command; it must start with /"));
        }
        let key = format!("bind.{chord}");
        crate::config::save_setting(&self.config_path, &key, command)?;
        self.cfg.set(&key, command)?;
        Ok(chord)
    }

    /// `/unbind <chord>`: remove one binding from the config and the session.
    fn unbind_command(&mut self, chord_text: &str) {
        let chord = normalize_chord(&chord_text.split_whitespace().collect::<Vec<_>>().join("-"));
        if chord.is_empty() {
            self.push(Role::Info, "usage: /unbind <chord>, such as /unbind ctrl+x n");
            return;
        }
        match crate::config::remove_setting(&self.config_path, &format!("bind.{chord}")) {
            Ok(()) => {
                self.cfg.bindings.retain(|(c, _)| *c != chord);
                self.push(Role::Info, format!("unbound {chord}"));
            }
            Err(reason) => self.push(Role::Error, reason),
        }
    }

    /// `/keys reset`: remove every user binding, so the built-in keys are back.
    fn reset_bindings(&mut self) {
        match crate::config::remove_settings_with_prefix(&self.config_path, "bind.") {
            Ok(()) => {
                self.cfg.bindings.clear();
                self.push(Role::Info, "key bindings reset to the defaults");
            }
            Err(reason) => self.push(Role::Error, reason),
        }
    }

    /// Save each session's waiting and unread marks, so the session list shows
    /// them for sessions that are not open too. The session in view has no
    /// unread reply: viewing it reads it.
    fn sync_marks(&self) {
        let asking = |pending: &Option<Pending>| matches!(pending, Some(Pending::Confirm { .. } | Pending::Question { .. }));
        let save = |worker: Option<&Worker>, flags: (bool, bool)| {
            let Some(id) = worker.and_then(|w| w.2.lock().ok().map(|s| s.clone())).filter(|s| !s.is_empty()) else {
                return;
            };
            if let Some(log) = crate::store::Log::open(&self.sessions_dir, &id) {
                log.set_marks(flags.0, flags.1);
            }
        };
        save(self.worker.as_ref(), mark_flags(asking(&self.pending), self.replied, true));
        for p in self.panes.iter().flatten() {
            save(p.worker.as_ref(), mark_flags(asking(&p.pending), p.replied, false));
        }
    }

    /// Repaint the spinners in an open session picker, ten times a second.
    /// True when a row changed.
    fn spin_sessions(&mut self) -> bool {
        if self.last_redraw.elapsed() < Duration::from_millis(100)
            || !matches!(&self.pending, Some(Pending::Pick(p)) if p.kind == PickKind::Session)
        {
            return false;
        }
        if !self.tool.as_ref().is_some_and(|row| row.running) {
            self.spinner += 1;
        }
        let marks = self.session_marks();
        let Some(Pending::Pick(p)) = &mut self.pending else { return false };
        let before: Vec<String> = p.items.iter().map(|i| i.label.clone()).collect();
        mark_rows(&mut p.items, &marks);
        p.items.iter().zip(&before).any(|(i, b)| &i.label != b)
    }

    /// How long the loop may wait for a key: short while anything moves,
    /// long otherwise, an open prompt included. `quiet` is the time since
    /// the last key or event.
    fn loop_wait(&self, quiet: Duration) -> Duration {
        let mut wait = self.usual_wait(quiet);
        // A held chord key wakes the loop when its wait ends.
        if let Some((_, _, at)) = &self.chord_first {
            wait = wait.min(CHORD_WAIT.saturating_sub(at.elapsed()).max(Duration::from_millis(50)));
        }
        // A toast also wakes the loop when it is due to go, never later.
        match &self.status.toast {
            Some((_, at)) => wait.min(TOAST.saturating_sub(at.elapsed()).max(Duration::from_millis(50))),
            None => wait,
        }
    }

    fn usual_wait(&self, quiet: Duration) -> Duration {
        let streaming = self.status.streaming || self.panes.iter().flatten().any(|p| p.status.streaming);
        if streaming || self.tool.as_ref().is_some_and(|row| row.running) || quiet < Duration::from_secs(2) {
            Duration::from_millis(50)
        } else {
            Duration::from_secs(5)
        }
    }

    /// Advance the running row's glyph in place, with its time, or mark it
    /// as waiting on the user.
    fn tick_spinner(&mut self) {
        self.spinner += 1;
        let frame = spinner_frame(self.spinner);
        let waiting = matches!(self.pending, Some(Pending::Confirm { .. } | Pending::Question { .. }));
        if let Some(row) = &self.tool {
            if row.running {
                if let Some(entry) = self.entries.get_mut(row.index) {
                    let took = row.started.elapsed();
                    entry.text = if waiting {
                        format!("▌ {} · waiting for you", row.summary)
                    } else if took >= Duration::from_secs(1) {
                        format!("{frame} {} · {}", row.summary, span(took))
                    } else {
                        format!("{frame} {}", row.summary)
                    };
                }
            }
        }
    }

    fn resized(&self, cols: usize, rows: usize) -> bool {
        self.last_size != (cols, rows)
    }

    pub fn render(&mut self) {
        let (cols, rows) = size();
        self.last_size = (cols, rows);
        self.cols.store(cols as u16, Ordering::Relaxed);
        SCREEN.store((cols as u32) << 16 | rows as u32 & 0xffff, Ordering::Relaxed);
        if rows < 5 || cols < 20 {
            return;
        }
        let screen = self.frame_changes(cols, rows);
        let mut out = std::io::stdout();
        if let Some(seq) = self.title_seq() {
            out.write_all(seq.as_bytes()).ok();
        }
        out.write_all(screen.as_bytes()).ok();
        if let Some(seq) = self.osc52.take() {
            out.write_all(seq.as_bytes()).ok();
        }
        if let Some(seq) = self.mouse_seq.take() {
            out.write_all(seq.as_bytes()).ok();
        }
        out.flush().ok();
        self.bell_pending = false;
        self.dirty = false;
        self.last_redraw = Instant::now();
    }

    /// The frame's rows, top to bottom, and what draws over them.
    fn layout(&mut self, cols: usize, rows: usize) -> (Vec<String>, String) {
        let mut composer = self.composer(cols, rows.saturating_sub(1).max(1));
        // The queue sits above the draft, never above a prompt's rows, whose
        // click targets count from the rule.
        if self.pending.is_none() && !self.queued.is_empty() && rows >= 8 {
            let mut both = self.queue_rows(cols);
            both.append(&mut composer);
            composer = both;
        }
        // A muted row above the composer counts the background commands while any runs.
        let running = self.running_row();
        let has_running = running.is_some();
        if let Some(row) = running {
            composer.insert(0, row);
        }
        // The status bar is one row at every width.
        let status_rows = 1;
        let body_rows = rows.saturating_sub(status_rows + composer.len()).max(1);

        let markdown = self.cfg.links.supported();
        // Only entries whose text, role, width, or turn gap changed render again.
        self.drawn.truncate(self.entries.len());
        let mut spoke = false;
        for (i, entry) in self.entries.iter().enumerate() {
            // One blank row opens every turn after the first.
            let gap = entry.role == Role::User && spoke;
            spoke |= entry.role == Role::User;
            // Replies leave two columns for their copy label.
            let width = if self.cfg.mouse && entry.role == Role::Assistant { cols.saturating_sub(2) } else { cols };
            // Wide terminals draw a removed line and the added line after it as
            // one row. The first of the pair draws the row; the second draws
            // nothing. Pairing looks only at neighbours, so the cache still holds.
            let wide = side_by_side(cols);
            let pair_first = wide
                && entry.role == Role::Delete
                && self.entries.get(i + 1).is_some_and(|n| n.role == Role::Add);
            let pair_second = wide && entry.role == Role::Add && i > 0 && self.entries[i - 1].role == Role::Delete;
            let partner = if pair_first { self.entries[i + 1].text.as_str() } else { "" };
            let marked = self.prompt_nav == Some(i);
            let mut h = std::collections::hash_map::DefaultHasher::new();
            (width, markdown, gap, entry.role as u8, &entry.text, &entry.marks, partner, pair_second, marked).hash(&mut h);
            let key = h.finish();
            if self.drawn.get(i).map(|slot| slot.0) != Some(key) {
                let slot = (
                    key,
                    if pair_first {
                        let old = entry.text.get(3..).unwrap_or("");
                        let new = partner.get(3..).unwrap_or("");
                        vec![(Role::Delete, Line::Text(sbs_line(old, new, cols)))]
                    } else if pair_second {
                        Vec::new()
                    } else {
                        entry_lines(entry, width, markdown, gap, &self.palette, marked)
                    },
                );
                if i < self.drawn.len() {
                    self.drawn[i] = slot;
                } else {
                    self.drawn.push(slot);
                }
            }
        }
        let thinking = self.thinking_row();

        let total = self.drawn.iter().map(|slot| slot.1.len()).sum::<usize>() + usize::from(thinking.is_some());
        let max_top = total.saturating_sub(body_rows);
        self.body_rows = body_rows;
        self.max_top = max_top;
        if self.follow {
            self.top = max_top;
        }
        self.top = self.top.min(max_top);
        self.unseen = total.saturating_sub(self.top + body_rows);
        // Each row with the copy label it carries, if any: a reply's first
        // row, and the first row of each fenced block drawn as code.
        let mut labels: Vec<Option<Target>> = Vec::new();
        for (i, slot) in self.drawn.iter().enumerate() {
            let reply = self.cfg.mouse && self.entries[i].role == Role::Assistant;
            let user = self.cfg.mouse && self.entries[i].role == Role::User;
            // The latest turn's tool rows open on a click, unless an overlay
            // sits over them and the click is meant for it.
            let covered = matches!(self.pending, Some(Pending::Pick(_) | Pending::ConfirmDelete { .. }));
            let kept = self.cfg.mouse && !covered && self.done.iter().chain(&self.tool).any(|r| r.index == i);
            let mut first = true;
            let mut block = 0;
            let mut in_fence = false;
            for (_, line) in &slot.1 {
                let fence = matches!(line, Line::Spans(s) if s.iter().any(|s| s.style.fence));
                let blank = matches!(line, Line::Text(t) if t.is_empty());
                let label = if kept && !blank {
                    Some(Target::Tool(i))
                } else if user && !blank {
                    Some(Target::Message(i))
                } else if !reply || blank {
                    None
                } else if fence && !in_fence {
                    block += 1;
                    Some(Target::Copy(i, Some(block - 1)))
                } else if first {
                    Some(Target::Copy(i, None))
                } else {
                    None
                };
                first &= blank;
                in_fence = fence;
                labels.push(label);
            }
        }
        labels.extend(thinking.as_ref().map(|_| None));
        let labels: Vec<Option<Target>> = labels.into_iter().skip(self.top).take(body_rows).collect();
        let visible: Vec<&(Role, Line)> = self
            .drawn
            .iter()
            .flat_map(|slot| slot.1.iter())
            .chain(thinking.as_ref())
            .skip(self.top)
            .take(body_rows)
            .collect();
        self.targets.clear();
        let lead = body_rows.saturating_sub(visible.len());

        let mut screen: Vec<String> = Vec::with_capacity(rows);
        for _ in 0..body_rows.saturating_sub(visible.len()) {
            screen.push(String::new());
        }
        for (n, (role, line)) in visible.into_iter().enumerate() {
            let mut row = String::new();
            match line {
                Line::Text(text) => {
                    let mut text = fit(text, cols);
                    // A diff band runs to the edge; without colour there is no band.
                    if self.palette.on && matches!(role, Role::Add | Role::Delete) {
                        let used = text.chars().count();
                        text.push_str(&" ".repeat(cols.saturating_sub(used)));
                    }
                    let painted = self.marked(*role, &text);
                    // Muted asides, reasoning first, are italic.
                    let italic = if *role == Role::Thinking { "3" } else { "" };
                    row.push_str(&self.palette.styled(italic, painted));
                }
                Line::Spans(spans) => {
                    row.push_str(&self.paint_spans(*role, spans));
                    if let Some(target) = labels[n].clone() {
                        let used: usize = spans.iter().map(|s| s.text.chars().count()).sum();
                        row.push_str(&" ".repeat(cols.saturating_sub(used + 1)));
                        row.push_str(&self.palette.paint(Role::Thinking, &COPY.to_string()));
                        self.targets.push((lead + n + 1, cols.saturating_sub(1), cols, target));
                    }
                }
                Line::Diff(text, marks) => row.push_str(&self.paint_diff(*role, text, marks, cols)),
                Line::Boxed(text) => row.push_str(text),
                Line::Timed(text, time) => {
                    row.push_str(&self.marked(*role, text));
                    let gap = cols.saturating_sub(text.chars().count() + time.chars().count());
                    row.push_str(&" ".repeat(gap));
                    row.push_str(&self.palette.paint(Role::Thinking, time));
                }
            }
            if let Some(Target::Tool(i) | Target::Message(i)) = &labels[n] {
                let target = labels[n].clone().unwrap_or(Target::Tool(*i));
                self.targets.push((lead + n + 1, 1, cols, target));
            }
            screen.push(row);
        }

        // The composer's rows, the running row included, sit under the body. The running count opens the
        // Background list on a click.
        let first = body_rows + 1;
        if has_running {
            self.targets.push((first, 0, cols, Target::Background));
        }
        for (i, row) in composer.iter().enumerate() {
            screen.push(row.clone());
            if matches!(self.pending, Some(Pending::Confirm { .. } | Pending::Question { .. })) {
                self.targets.extend(chip_targets(first + i, &unpaint(row)));
            }
        }
        screen.push(self.paint_status(cols));

        let mut tail = String::new();
        self.fit_picker(cols, rows);
        self.toast_rect = None;
        if let Some((overlay, cursor_x, cursor_y, targets)) = self.overlay(cols, rows) {
            self.targets.extend(targets);
            tail.push_str("\x1b[?7l");
            tail.push_str(&overlay);
            // Only a typed filter takes the cursor: an empty one shows the placeholder,
            // which the cursor would cover. The command menu has none.
            if cursor_y > 0 && matches!(&self.pending, Some(Pending::Pick(p)) if !p.filter.is_empty()) {
                tail.push_str(&format!("\x1b[{cursor_y};{cursor_x}H\x1b[?25h"));
            }
            tail.push_str("\x1b[?7h");
        }
        // The toast draws last, over any picker, so that it is never hidden.
        if let Some((paint, rect)) = self.toast_overlay(cols) {
            tail.push_str("\x1b[?7l");
            tail.push_str(&paint);
            tail.push_str("\x1b[?7h");
            self.toast_rect = Some(rect);
        }
        (screen, tail)
    }

    /// One frame as bytes, every row written. No terminal access, so it can
    /// be tested.
    #[cfg(test)]
    pub fn frame(&mut self, cols: usize, rows: usize) -> String {
        let (mut screen, tail) = self.layout(cols, rows);
        highlight(&mut screen, self.drag);
        self.shown.clear();
        let out = paint_rows(&screen, None, cols, &tail);
        self.shown = screen;
        self.shown_size = (cols, rows);
        self.shown_overlay = !tail.is_empty();
        out
    }

    /// One frame as bytes, writing only rows that differ from the last one.
    /// ponytail: an overlay or a resize repaints every row, since the overlay
    /// draws over rows with cursor moves; compose it into the rows if pickers flicker.
    fn frame_changes(&mut self, cols: usize, rows: usize) -> String {
        let (mut screen, tail) = self.layout(cols, rows);
        highlight(&mut screen, self.drag);
        let full = self.shown_size != (cols, rows) || self.shown_overlay || !tail.is_empty();
        let out = paint_rows(&screen, (!full).then_some(&self.shown[..]), cols, &tail);
        self.shown = screen;
        self.shown_size = (cols, rows);
        self.shown_overlay = !tail.is_empty();
        out
    }

    /// A diff row: each run of characters on the row's tint, twice as strong
    /// for changed words, to the screen edge. Plain text with colour off.
    fn paint_diff(&self, role: Role, text: &str, marks: &[u8], cols: usize) -> String {
        if !self.palette.on {
            return fit(text, cols);
        }
        let chars: Vec<char> = text.chars().collect();
        let lead = chars.iter().take_while(|c| **c == ' ').count();
        let mut out: String = chars[..lead].iter().collect();
        let mut i = lead;
        while i < chars.len() {
            let m = marks.get(i).copied().unwrap_or(0);
            let j = (i..chars.len()).find(|&k| marks.get(k).copied().unwrap_or(0) != m).unwrap_or(chars.len());
            out.push_str(&self.palette.diff_run(role, &chars[i..j].iter().collect::<String>(), m));
            i = j;
        }
        if chars.len() < cols {
            out.push_str(&self.palette.diff_run(role, &" ".repeat(cols - chars.len()), 0));
        }
        out
    }

    /// A tool row: the leading `✓` bold in the success colour, `!` in the
    /// accent, `✗` in the error colour or muted when declined, and the rest
    /// in the row's own role.
    fn marked(&self, role: Role, text: &str) -> String {
        // `!` and a declined `✗` count only at the start of a row.
        let found = text
            .find(['✓', '✗'])
            .filter(|_| matches!(role, Role::Tool | Role::Error))
            .or_else(|| (role == Role::Tool && text.starts_with("! ")).then_some(0))
            .or_else(|| (role == Role::Context && text.starts_with("✗ ")).then_some(0));
        let Some(at) = found.filter(|_| self.palette.on) else {
            return self.palette.paint(role, text);
        };
        let mark = text[at..].chars().next().unwrap_or('✓');
        let tone = match (mark, role) {
            ('✓', _) => Role::Success,
            ('!', _) => Role::Info,
            (_, Role::Context) => Role::Context,
            _ => Role::Error,
        };
        let rest = &text[at + mark.len_utf8()..];
        let head = if at == 0 { String::new() } else { self.palette.paint(role, &text[..at]) };
        // `paint` ends in a full reset, which also ends the bold.
        format!(
            "{head}\x1b[1m{}{}",
            self.palette.paint(tone, &mark.to_string()),
            self.palette.paint(role, rest)
        )
    }

    /// Paint one row of styled spans, with a hyperlink around each linked run.
    fn paint_spans(&self, role: Role, spans: &[crate::render::Span]) -> String {
        let mut out = String::new();
        for span in spans {
            // Shown output brings its own colours, or none when colour is off.
            if span.style.raw {
                if self.palette.on {
                    out.push_str(&span.text);
                } else {
                    out.push_str(&crate::render::clean(&span.text));
                }
                continue;
            }
            let colour = if span.style.border {
                Role::Border
            } else if span.style.code || span.style.fence {
                Role::Code
            } else if span.link.is_some() {
                Role::Link
            } else if span.style.dim {
                Role::Thinking
            } else if matches!(span.style.heading, 1 | 2) || span.style.marker {
                Role::Info
            } else {
                role
            };
            let mut codes = Vec::new();
            if span.style.bold {
                codes.push("1");
            }
            if span.style.italic {
                codes.push("3");
            }
            if span.style.heading == 1 || span.link.is_some() {
                codes.push("4");
            }
            let painted = if span.style.code {
                self.palette.code(&span.text)
            } else {
                self.palette.paint(colour, &span.text)
            };
            let mut text = self.palette.styled(&codes.join(";"), painted);
            if let Some(url) = &span.link {
                text = crate::render::hyperlink(url, &text);
            }
            out.push_str(&text);
        }
        out
    }

    /// The confirmation row: question and key chips. Keys are bold accent,
    /// labels muted. It waits until answered.
    fn confirm_row(&self, what: &str, always: bool, cols: usize) -> String {
        let chips: &[(&str, &str)] = if always { &ALL_CHIPS } else { &ALL_CHIPS[..2] };
        let keys = chip_text(chips);
        // The command is on screen, in its tool row or above this one.
        let ask = verb(what).to_string();
        let bell = if self.bell_pending { "\u{7}" } else { "" };
        // "▌ " + question + "   " + chips.
        let used = 2 + ask.chars().count() + 3 + keys.chars().count();
        let p = &self.palette;
        if used > cols {
            // Too narrow for chips: one plain accent line, cut at the edge.
            let plain = format!("▌ {ask}   {keys}");
            return format!("{bell}{}", p.paint(Role::Info, &fit(&plain, cols)));
        }
        let mut row = format!("{bell}{}   ", p.paint(Role::Info, &format!("▌ {ask}")));
        row.push_str(&self.paint_chips(chips));
        row
    }

    /// Answer chips: key letters bold accent, brackets and labels muted.
    fn paint_chips(&self, chips: &[(&str, &str)]) -> String {
        let p = &self.palette;
        let mut row = String::new();
        for (i, (k, l)) in chips.iter().enumerate() {
            if i > 0 {
                row.push_str("  ");
            }
            if self.armed && *k == "a" {
                // Marked by a first click: reversed, waiting for the second.
                row.push_str(&p.select(&format!("[{k}] {l}")));
                continue;
            }
            let key = p.paint(Role::Info, k);
            let key = if p.on { format!("\x1b[1m{key}") } else { key };
            row.push_str(&format!("{}{key}{}", p.paint(Role::Thinking, "["), p.paint(Role::Thinking, &format!("] {l}"))));
        }
        row
    }

    /// A single row for an open question or confirmation, if any.
    ///
    /// The picker draws as an overlay instead, so it has no composer row.
    fn pending_row(&self, cols: usize) -> Option<String> {
        if let Some(pending) = &self.pending {
            let text = match pending {
                Pending::Pick(_) => return None,
                Pending::Confirm { what, always, .. } => return Some(self.confirm_row(what, *always, cols)),
                Pending::ConfirmDelete { id, title, .. } if title.is_empty() => {
                    format!("delete {id}? y/N")
                }
                Pending::ConfirmDelete { id, title, .. } => {
                    format!("delete \"{}\" ({id})? y/N", title.replace('\n', " "))
                }
                Pending::Prompt { label, value, .. } => format!("{label}: {value}{CARET}"),
                Pending::RenameCurrent { value } => format!("new title: {value}{CARET}"),
                // The boxed form draws every field, so the composer row stays free.
                Pending::ProviderForm { .. } => return None,
                Pending::GoalReplace { text } => format!("replace the goal with \"{text}\"? y/N"),
                Pending::SettingField { key, value, error } => {
                    let now = self.setting_value(key);
                    let refused = if error.is_empty() { String::new() } else { format!("  refused: {error}") };
                    format!("{key} (now {now}): {value}{CARET}{refused}  (Enter save · Esc back)")
                }
                Pending::AllowRule { value } => {
                    format!("allow = {value}{CARET}  (Enter save · Esc cancel)")
                }
                Pending::KeyEntry { provider, var, value, status } => {
                    let stars = "*".repeat(value.chars().count());
                    let note = if status.is_empty() { String::new() } else { format!("  {status}") };
                    format!("{provider} key for {var}: {stars}{CARET}  (Enter save · Esc cancel){note}")
                }
                Pending::Question { .. } => return None,
            };
            // A bar marks the row that is waiting on the user.
            let text = if self.bell_pending {
                format!("\u{7}▌ {text}")
            } else {
                format!("▌ {text}")
            };
            // The caret is the composer's block, and keeps the row's colour.
            let painted = self.palette.paint(Role::Info, &fit(&text, cols));
            return Some(painted.replace(CARET, "\x1b[7m \x1b[27m"));
        }
        None
    }

    /// The picker as a centred bordered block, drawn after the normal frame.
    ///
    /// Absolute cursor addressing paints the rectangle without disturbing the
    /// transcript, and the next full frame replaces it, leaving no residue.
    #[allow(clippy::type_complexity)]
    /// The provider form in the shared modal frame: the title row carries the
    /// form's name and `esc`, each field is a row, and the keys line is the footer.
    /// A text field shows its caret; the dialect shows arrows; the key row shows
    /// dots, never the key.
    fn provider_form_overlay(
        &self,
        name: &str,
        fields: &[(String, String)],
        at: usize,
        caret: usize,
        cols: usize,
        rows: usize,
    ) -> Option<(String, usize, usize, Vec<(usize, usize, usize, Target)>)> {
        let width = modal_width(cols, 0);
        if width < 4 || rows < 8 {
            return None;
        }
        let inner = width - 2;
        let key_env = fields.get(3).map(|f| f.1.clone()).unwrap_or_default();
        let stored = !key_env.is_empty() && crate::config::load_keys().iter().any(|(n, _)| *n == key_env);
        // Where the caret is drawn, as (row in the frame, column in the row). The top border is row 0.
        let mut at_caret = (0usize, 0usize);
        let mut items: Vec<String> = Vec::new();
        for (i, (label, text)) in fields.iter().enumerate() {
            let active = i == at;
            let marker = if active { "▸" } else { " " };
            let prefix = format!("{marker} {label:<8} ");
            let row = if label == "dialect" {
                select_row(&prefix, text)
            } else if label == "api_key" {
                let dots = "•".repeat(text.chars().count().min(24));
                let status = if text.is_empty() {
                    if stored { "set (type to replace)".to_string() } else { "not set".to_string() }
                } else {
                    dots
                };
                format!("{prefix}{status}")
            } else {
                let (row, col) = text_row(&prefix, text, active.then_some(caret));
                if active {
                    at_caret = (1 + items.len(), col);
                }
                row
            };
            items.push(self.boxed(&row, inner, active));
        }
        let keys = match fields.get(at).map(|f| f.0.as_str()) {
            Some("dialect") => "↑↓ field · ←→ choose · Enter next · Esc cancel",
            Some("model") => "↑↓ field · Tab models · Enter next · Esc cancel",
            _ => "↑↓ field · ←→ caret · Enter next · Esc cancel",
        };
        // The keys sit on the bottom border, as the picker's do.
        let (block, _) = self.modal_frame(&format!("provider {name}"), "", None, items, &[(keys.to_string(), None)], width);
        let height = block.len();
        let body = self.body_rows.clamp(1, rows.saturating_sub(1).max(1));
        let x = (cols.saturating_sub(width)) / 2 + 1;
        let y = (body.saturating_sub(height)) / 2 + 1;
        let out = self.place_modal(&block, x, y);
        let (row, col) = at_caret;
        Some((out, x + col, y + row, Vec::new()))
    }

    /// Give the open picker the window for this terminal, before it is drawn.
    fn fit_picker(&mut self, cols: usize, rows: usize) {
        // The same width the overlay draws: the widest row sets it.
        let inner_for = |picker: &Picker| {
            let label = picker.items.iter().map(|i| i.label.chars().count()).max().unwrap_or(0);
            let desc = picker.items.iter().map(|i| i.desc.chars().count()).max().unwrap_or(0);
            modal_width(cols, 8 + label + desc)
        };
        match self.pending.as_mut() {
            Some(Pending::Pick(picker)) => {
                let inner = inner_for(picker);
                picker.fit(inner, rows)
            }
            Some(Pending::ConfirmDelete { picker, .. }) => {
                let inner = inner_for(picker);
                picker.fit(inner, rows)
            }
            _ => {}
        }
    }

    fn overlay(&self, cols: usize, rows: usize) -> Option<(String, usize, usize, Vec<(usize, usize, usize, Target)>)> {
        if let Some(Pending::ProviderForm { name, fields, at }) = &self.pending {
            return self.provider_form_overlay(name, fields, *at, self.form_caret, cols, rows);
        }
        let picker = match &self.pending {
            Some(Pending::Pick(picker)) if matches!(picker.kind, PickKind::Command | PickKind::Mention | PickKind::Editor) => {
                return self.command_menu(picker, cols, rows);
            }
            Some(Pending::Pick(picker)) => picker,
            Some(Pending::ConfirmDelete { picker, .. }) => &**picker,
            _ => return None,
        };
        let matches = picker.matches();
        // The bottom border's hints: the choice when rows show, the close key, then each row action's Ctrl key.
        // A narrow frame drops the actions first, so the close key stays.
        let mut hints: Vec<(String, Option<Key>)> = Vec::new();
        if !matches.is_empty() {
            hints.push(("Enter choose".into(), Some(Key::Enter)));
        }
        hints.push(("Esc close".into(), Some(Key::Esc)));
        for (key, label) in picker.row_actions() {
            hints.push((format!("{label} ctrl+{key}"), Some(Key::Ctrl(key))));
        }
        // The bottom border needs its hints in full: the frame is at least as wide as they are.
        let keys_w = 8 + hints.iter().map(|(t, _)| t.chars().count()).sum::<usize>() + 3 * hints.len().saturating_sub(1);
        // The modal grows to its widest row: label, gap, description, and the frame and marker.
        let longest_label = picker.items.iter().map(|i| i.label.chars().count()).max().unwrap_or(0);
        // A session's change name at the right needs its room, with two columns before it.
        let longest_desc = picker
            .items
            .iter()
            .map(|i| i.desc.chars().count() + session_tag(picker, i).map_or(0, |t| t.chars().count() + 2))
            .max()
            .unwrap_or(0);
        // A row is marker (2), label column (label + 2), gap (2), description, and the
        // two side columns of the frame: 10 more than the label and description together.
        let width = modal_width(cols, (10 + longest_label + longest_desc).max(keys_w));
        if width < 4 || rows < 5 {
            return None;
        }
        // The frame's two side columns sit inside the modal's width; the rows fill the rest.
        let inner = width - 2;
        // The frame has a fixed height: the top border, the filter, the rule, the window's item rows, and
        // the bottom border. Short lists pad with blank rows, which take no click.
        let window = picker.window.max(1);
        let mut lines = picker_lines(picker, &matches, window, inner);
        while lines.len() < window {
            lines.push((String::new(), usize::MAX, false));
        }
        let height = window + 4;
        let body = self.body_rows.clamp(1, rows.saturating_sub(1).max(1));
        let x = (cols.saturating_sub(width)) / 2 + 1;
        let y = (body.saturating_sub(height)) / 2 + 1;

        // A session list shows no position: the top border carries no count.
        let position = if matches.len() > window && picker.kind != PickKind::Session {
            format!("{}/{}", picker.index + 1, matches.len())
        } else {
            String::new()
        };

        let title = if matches!(picker.kind, PickKind::Dir | PickKind::Image) {
            // Browsers name where they are, keeping the deepest part.
            let room = inner.saturating_sub(picker.title.chars().count() + position.len() + 9);
            format!("{} {}", picker.title, tail(&tilde(&picker.current), room))
        } else {
            picker.title.clone()
        };
        // The top border carries the note and the counter at its right.
        let mut count_parts: Vec<String> = Vec::new();
        let note = picker.note();
        if !note.is_empty() {
            count_parts.push(note);
        }
        if !position.is_empty() {
            count_parts.push(position);
        }
        let count = count_parts.join(" · ");
        // The filter prompt: `>` and the typed filter, or a muted placeholder. A session list names its search.
        let head = if picker.filter.is_empty() {
            let placeholder = if picker.kind == PickKind::Session && picker.title == SESSION_TITLE { "search sessions" } else { "type to filter" };
            format!("{} {}", self.palette.paint(Role::Info, ">"), self.palette.paint(Role::Thinking, placeholder))
        } else {
            format!("{} {}", self.palette.paint(Role::Info, ">"), self.palette.paint(Role::User, &picker.filter))
        };

        let column = desc_column(picker, inner);
        let mut item_rows: Vec<String> = Vec::new();
        for (text, at, selected) in &lines {
            // The row's state, from its item, styles the whole row after it is clipped.
            let state = matches.get(*at).map_or("", |&i| picker.items[i].desc.as_str());
            let heading = matches.get(*at).is_some_and(|&i| is_heading(&picker.items[i]));
            let plain = self.boxed(text, inner, false);
            // A change name that the row kept starts its muted run at the right edge.
            let muted = matches.get(*at).and_then(|&i| {
                let tag = session_tag(picker, &picker.items[i]).filter(|tag| plain.trim_end().ends_with(tag.as_str()))?;
                Some(plain.chars().count().saturating_sub(tag.chars().count()))
            });
            let row = if heading {
                self.palette.paint(Role::Thinking, &plain)
            } else {
                // An agent's row names it in the agent's colour.
                let label = matches.get(*at).and_then(|&i| {
                    (picker.kind == PickKind::Agent).then(|| colour_slot(self.agent_colour(&picker.items[i].value)))
                });
                styled_state(state, self.paint_picker_row(&plain, column, *selected, muted, label))
            };
            item_rows.push(row);
        }
        let (block, hint_spans) = self.modal_frame(&title, &count, Some(head), item_rows, &hints, width);
        let out = self.place_modal(&block, x, y);
        // The filter text follows the frame's side, the `> ` prompt, and stays inside the frame.
        let cursor = (x + 3 + picker.filter.chars().count()).min(x + width - 2);
        // Only an open picker takes clicks; a delete confirmation keeps to keys.
        let mut targets = Vec::new();
        if matches!(self.pending, Some(Pending::Pick(_))) {
            if !matches.is_empty() {
                for (row, (_, at, _)) in lines.iter().enumerate() {
                    if *at == usize::MAX || matches.get(*at).is_some_and(|&i| is_heading(&picker.items[i])) {
                        continue;
                    }
                    targets.push((y + 3 + row, x + 1, x + inner, Target::Row(*at)));
                }
            }
            for (from, to, key) in hint_spans {
                targets.push((y + 3 + window, x + from, x + to, Target::Key(key)));
            }
        }
        Some((out, cursor, y + 1, targets))
    }

    /// The command menu: the list alone, at full width, on the rows just
    /// above the composer. It has no title row, no footer and no top or bottom edge. Its
    /// filter is the composer's own text, so it takes no row here, and it
    /// leaves the cursor where the composer has it.
    fn command_menu(&self, picker: &Picker, cols: usize, rows: usize) -> Option<(String, usize, usize, Vec<(usize, usize, usize, Target)>)> {
        if rows < 5 || cols < 4 {
            return None;
        }
        let matches = picker.matches();
        if matches.is_empty() {
            return None;
        }
        // The menu has no side lines and no scroll track, so each row takes the
        // full width. Every row is one line, so a long description is cut.
        let inner = cols;
        // The last menu row sits on the transcript's last row, above the composer.
        let body = self.body_rows.clamp(1, rows.saturating_sub(1).max(1));
        // The top edge is the first row, and the query line sits under it, above the items. A body too
        // short for both draws the items alone.
        let edged = body > 1;
        let query = body > 2;
        let room = body.saturating_sub(usize::from(edged) + usize::from(query)).max(1);
        // The command menu draws its scroll window, so the rows drawn match the
        // rows the selection moves through. A short terminal shows fewer rows and
        // scrolls to keep the highlight visible. The `@` menu keeps its row count.
        let (window, top) = if matches!(picker.kind, PickKind::Command | PickKind::Editor) {
            let window = picker.window.max(1).min(room);
            (window, menu_top(picker, window, matches.len()))
        } else {
            (PICK_ROWS, picker.offset)
        };
        let lines = picker_lines_from(picker, top, &matches, window, inner);
        let height = lines.len().min(room);
        let y = body + 1 - height;
        let column = desc_column(picker, inner);
        // Each row is drawn across the full width with no side line. The highlight covers the whole row.
        let mut out = String::new();
        if edged {
            let edge_row = y - 1 - usize::from(query);
            let surface = if !query && lines.first().is_some_and(|(_, _, selected)| *selected) {
                self.palette.theme.rgb(crate::theme::Slot::Select)
            } else {
                self.palette.panel_rgb()
            };
            out.push_str(&format!("\x1b[{};1H{}", edge_row, boxes::top_edge_on(&self.palette, cols, surface)));
        }
        if query {
            let line = self.query_line(picker, matches.len(), cols);
            out.push_str(&format!("\x1b[{};1H{}", y - 1, self.fill(&line, cols)));
        }
        let mut targets = Vec::new();
        for (row, (text, at, selected)) in lines.iter().take(height).enumerate() {
            let index = matches.get(*at).copied();
            let state = index.map_or("", |i| picker.items[i].desc.as_str());
            let plain = self.boxed(text, inner, false);
            // The label's matched letters take the accent colour; the description is muted, except on the
            // highlighted row, where the whole row takes the text colour on the select background.
            let marks = index.map_or_else(Vec::new, |i| {
                let label = shown_label(picker, &picker.items[i]);
                match_marks(&plain, &label, picker.match_filter())
            });
            let text_row = self.paint_matches(&plain, &marks, column, *selected);
            // The highlight covers the whole row, from the left edge to the right.
            let line = if *selected {
                self.palette.select_styled(&styled_state(state, text_row))
            } else {
                self.fill(&styled_state(state, text_row), cols)
            };
            out.push_str(&format!("\x1b[{};1H{line}", y + row));
            targets.push((y + row, 0, cols, Target::Row(*at)));
        }
        Some((out, 0, 0, targets))
    }

    /// The query line above the autocomplete's items: `> ` and the typed query, then the count of matches
    /// `matches/items` at the right, muted.
    fn query_line(&self, picker: &Picker, matches: usize, cols: usize) -> String {
        let count = format!("{matches}/{}", picker.items.len());
        let query = fit(&picker.filter, cols.saturating_sub(count.chars().count() + 3));
        let used = 2 + query.chars().count();
        let gap = cols.saturating_sub(used + count.chars().count());
        format!(
            "{}{}{}{}",
            self.palette.paint(Role::Info, "> "),
            self.palette.paint(Role::User, &query),
            " ".repeat(gap),
            self.palette.paint(Role::Thinking, &count)
        )
    }

    /// One item row with its matched letters in the accent colour. Text from `column` on is the description:
    /// muted, or in the text colour on the highlighted row.
    fn paint_matches(&self, plain: &str, marks: &[usize], column: Option<usize>, selected: bool) -> String {
        let chars: Vec<char> = plain.chars().collect();
        let cut = column.map_or(chars.len(), |c| c.min(chars.len()));
        let base = |run: &str| if selected { self.palette.paint(Role::User, run) } else { run.to_string() };
        let mut head = String::new();
        let mut i = 0;
        while i < cut {
            let marked = marks.contains(&i);
            let mut j = i;
            while j < cut && marks.contains(&j) == marked {
                j += 1;
            }
            let run: String = chars[i..j].iter().collect();
            head.push_str(&if marked { self.palette.paint(Role::Info, &run) } else { base(&run) });
            i = j;
        }
        if column.is_none() {
            return head;
        }
        let tail: String = chars[cut..].iter().collect();
        let tail = if selected { self.palette.paint(Role::User, &tail) } else { self.palette.paint(Role::Thinking, &tail) };
        format!("{head}{tail}")
    }


    /// Place each row of a modal block at its column. The frame is drawn on the terminal's own background,
    /// with no panel fill.
    fn place_modal(&self, block: &[String], x: usize, y: usize) -> String {
        let mut out = String::new();
        for (i, line) in block.iter().enumerate() {
            out.push_str(&format!("\x1b[{};{}H{line}", y + i, x));
        }
        out
    }

    /// The bordered frame every modal shares, `width` columns wide. The title sits at the left of the top
    /// border and the counter at its right. An optional filter row and a rule follow, then the rows between
    /// side lines, each already `width - 2` columns, and the key hints on the bottom border. Returns the
    /// frame's rows and each hint's span, as (from, to, key) in columns from the frame's left edge.
    fn modal_frame(&self, title: &str, count: &str, head: Option<String>, rows: Vec<String>, hints: &[(String, Option<Key>)], width: usize) -> (Vec<String>, Vec<(usize, usize, Key)>) {
        let inner = width.saturating_sub(2);
        let muted = |text: &str| self.palette.paint(Role::Thinking, text);
        // The top border: `╭─ title ` at the left, ` count ─╮` at the right, and dashes between.
        let right = if count.is_empty() { "─╮".to_string() } else { format!(" {count} ─╮") };
        let right_w = right.chars().count();
        let title = fit(title, width.saturating_sub(right_w + 4));
        let left = format!("╭─ {title} ");
        let fill = width.saturating_sub(left.chars().count() + right_w);
        let mut block = vec![muted(&format!("{left}{}{right}", "─".repeat(fill)))];
        if let Some(head) = head {
            let used = unpaint(&head).chars().count();
            block.push(format!("{}{head}{}{}", muted("│"), " ".repeat(inner.saturating_sub(used)), muted("│")));
            block.push(muted(&format!("├{}┤", "─".repeat(inner))));
        }
        for row in rows {
            block.push(format!("{}{row}{}", muted("│"), muted("│")));
        }
        // The bottom border: `╰─ ` and the hints joined by ` · `, then dashes and `╯`. A hint that does not
        // fit is dropped, with those after it.
        let mut line = muted("╰─ ");
        let mut col = 3usize;
        let mut spans = Vec::new();
        for (i, (text, key)) in hints.iter().enumerate() {
            let sep = if i == 0 { "" } else { " · " };
            let start = col + sep.chars().count();
            let end = start + text.chars().count();
            if end + 2 > width {
                break;
            }
            line.push_str(&muted(sep));
            line.push_str(&muted(text));
            col = end;
            if let Some(key) = key {
                spans.push((start, end - 1, key.clone()));
            }
        }
        let fill = width.saturating_sub(col + 2);
        block.push(format!("{line}{}", muted(&format!(" {}╯", "─".repeat(fill)))));
        (block, spans)
    }

    /// Fit one row of text to the interior width and pad it with spaces.
    fn boxed(&self, text: &str, inner: usize, selected: bool) -> String {
        let text = fit(text, inner);
        let pad = inner.saturating_sub(text.chars().count());
        let row = format!("{text}{}", " ".repeat(pad));
        if selected {
            self.palette.select(&row)
        } else {
            row
        }
    }

    /// One padded picker row with each part in its role: the accent bar and the
    /// `■` in the accent colour, the label in the text colour, and the description
    /// from `column` muted. The highlighted row keeps its select background, with
    /// its description in the text colour as before.
    /// Paint a picker row. Text from the `muted` column on (a change name at the
    /// right edge) takes the muted slot, even on the highlighted row. The text
    /// before the description column takes `label` when the row names an agent,
    /// and the user colour otherwise.
    fn paint_picker_row(&self, row: &str, column: Option<usize>, selected: bool, muted: Option<usize>, label: Option<crate::theme::Slot>) -> String {
        let cut = column.map_or(row.len(), |c| row.char_indices().nth(c).map_or(row.len(), |(i, _)| i));
        let (head, tail) = row.split_at(cut);
        let mut out = String::new();
        let mut run = String::new();
        let paint_run = |text: &str| match label {
            Some(slot) => self.palette.paint_slot(slot, text),
            None => self.palette.paint(Role::User, text),
        };
        for c in head.chars() {
            if c == '■' {
                if !run.is_empty() {
                    out.push_str(&paint_run(&run));
                    run.clear();
                }
                out.push_str(&self.palette.paint(Role::Info, &c.to_string()));
            } else {
                run.push(c);
            }
        }
        if !run.is_empty() {
            out.push_str(&paint_run(&run));
        }
        if !tail.is_empty() {
            let head_w = head.chars().count();
            let split = muted.map_or(tail.len(), |m| tail.char_indices().nth(m.saturating_sub(head_w)).map_or(tail.len(), |(i, _)| i));
            let (plain, quiet) = tail.split_at(split);
            if !plain.is_empty() {
                out.push_str(&self.palette.paint(if selected { Role::User } else { Role::Thinking }, plain));
            }
            if !quiet.is_empty() {
                out.push_str(&self.palette.paint(Role::Thinking, quiet));
            }
        }
        if selected {
            self.palette.select_styled(&out)
        } else {
            out
        }
    }

    /// The input area: one painted row per newline in the input.
    ///
    /// `space` is what is left after the status line and the menu. The caret
    /// keeps its own row visible, and the area never takes more than eight rows
    /// or half the space.
    /// A confirmation whose tool row shows only a label: the command,
    /// wrapped and dim, above the approval row, at most a third of the screen.
    fn labelled_command(&self, cols: usize, space: usize) -> Option<Vec<String>> {
        let Some(Pending::Confirm { what, always, .. }) = &self.pending else { return None };
        let command = what.split('`').nth(1);
        let row = self.tool.as_ref()?;
        if row.summary.contains(command.unwrap_or(what)) {
            return None;
        }
        let text = command.map_or(what.clone(), |c| format!("$ {c}"));
        let cap = (space / 3).max(1);
        let mut lines = wrap(&text, cols.saturating_sub(2));
        if lines.len() > cap {
            lines.truncate(cap);
            if let Some(last) = lines.last_mut() {
                *last = last.chars().take(cols.saturating_sub(3)).chain(['…']).collect();
            }
        }
        let mut rows: Vec<String> = lines
            .iter()
            .map(|l| self.palette.paint(Role::Thinking, &format!("  {l}")))
            .collect();
        rows.push(self.confirm_row(what, *always, cols));
        Some(rows)
    }

    /// An open question as rows: the question, one per choice, then the keys,
    /// each wrapped behind the accent bar. At most `space` rows, keys last.
    fn question_rows(&self, cols: usize, space: usize) -> Option<Vec<String>> {
        let Some(Pending::Question { q, opts, mode, typed, .. }) = &self.pending else {
            return None;
        };
        // Each part: its text, the indent its rows wrap to, and whether it is
        // a muted description, which sits wholly under its option's label.
        let mut parts = vec![(q.clone(), 2, false)];
        for (i, o) in opts.iter().enumerate() {
            let key = match (self.ask_multiple, self.ask_marked.get(i).copied().unwrap_or(false)) {
                (true, true) => "[x]".to_string(),
                _ => format!("[{}]", i + 1),
            };
            parts.push((format!("{key} {o}"), 6, false));
            if let Some(about) = self.ask_descs.get(i).filter(|d| !d.is_empty()) {
                parts.push((about.clone(), 6, true));
            }
        }
        // Queued messages wait for the answer; the hint says how many.
        let queued = match self.queued.len() {
            0 => String::new(),
            n => format!(" · {n} queued"),
        };
        parts.push(match mode {
            AskMode::Choose if self.ask_multiple => (format!("type to answer   Esc stop   1-{} mark   Enter send{queued}", opts.len()), 2, false),
            AskMode::Choose => (format!("type to answer   Esc stop{queued}"), 2, false),
            AskMode::Custom => {
                let (before, after) = typed.split_at(char_boundary(typed, self.ask_caret));
                (format!("> {before}{CARET}{after}{queued}"), 4, false)
            }
        });
        let mut rows: Vec<(String, bool)> = Vec::new();
        for (text, indent, muted) in parts {
            // Continuation rows sit under the text, past the key.
            for (j, line) in wrap(&text, cols.saturating_sub(indent)).into_iter().enumerate() {
                let pad = if j == 0 && !muted { 0 } else { indent - 2 };
                rows.push((format!("{}{line}", " ".repeat(pad)), muted));
            }
        }
        // ponytail: a question taller than the screen loses its middle rows; the keys stay.
        let space = space.max(2);
        if rows.len() > space {
            let keys = rows.split_off(rows.len() - 1);
            rows.truncate(space - 1);
            rows.extend(keys);
        }
        let bell = if self.bell_pending { "\u{7}" } else { "" };
        Some(
            rows.iter()
                .enumerate()
                .map(|(i, (r, muted))| {
                    let text = fit(&format!("▌ {r}"), cols);
                    let painted = if *muted {
                        let body = text.strip_prefix("▌ ").unwrap_or(&text);
                        self.palette.paint(Role::Info, "▌ ") + &self.palette.paint(Role::Thinking, body)
                    } else {
                        self.palette.paint(Role::Info, &text)
                    };
                    let row = painted.replace(CARET, "\x1b[7m \x1b[27m");
                    if i == 0 { format!("{bell}{row}") } else { row }
                })
                .collect(),
        )
    }

    /// Queued messages, dim above the composer: three at most, then a count.
    /// The one open for editing is highlighted.
    fn queue_rows(&self, cols: usize) -> Vec<String> {
        let mut rows = Vec::new();
        for (i, text) in self.queued.iter().enumerate().take(3) {
            let first = text.lines().next().unwrap_or("");
            let row = fit(&format!("⋯ {first}"), cols);
            rows.push(if self.queue_at == Some(i) { self.palette.select(&row) } else { self.palette.paint(Role::Thinking, &row) });
        }
        if self.queued.len() > 3 {
            rows.push(self.palette.paint(Role::Thinking, &format!("  +{} more", self.queued.len() - 3)));
        }
        rows
    }

    fn composer(&self, cols: usize, space: usize) -> Vec<String> {
        if let Some(rows) = self.question_rows(cols, space.saturating_sub(2)) {
            return rows;
        }
        if let (Some(s), true, None) = (&self.status.suggestion, self.input.is_empty(), &self.pending) {
            let hint = fit(s, cols.saturating_sub(self.prompt_width() + 1));
            let label = self.palette.paint_slot(self.accent_slot(), &self.prompt_label());
            let row = format!("{label}\x1b[7m \x1b[0m{}", self.palette.paint(Role::Thinking, &hint));
            return self.prompt_box(vec![row], cols);
        }
        if let Some(rows) = self.labelled_command(cols, space) {
            return rows;
        }
        if let Some(row) = self.pending_row(cols) {
            return vec![row];
        }
        // The box's two edges, its blank row, and its footer sit outside the input budget; the
        // transcript keeps at least one row.
        let budget = (space / 2).clamp(1, 8).min(space.saturating_sub(4).max(1));
        // A shell draft hides the `!`; the footer names the shell instead.
        let shell = self.input.starts_with('!');
        let (text, cursor) = if shell {
            (&self.input[1..], self.cursor.saturating_sub(1))
        } else {
            (&self.input[..], self.cursor)
        };
        let cursor = cursor.min(text.len());
        // The prompt's columns, and one for a caret at the row's end.
        let lead = self.prompt_width();
        let width = cols.saturating_sub(lead + 1).max(1);
        let rows = draft_rows(text, width);
        // A caret on a wrap boundary belongs to the row it starts.
        let caret_row = rows
            .iter()
            .position(|(s, e)| cursor >= *s && cursor < *e)
            .or_else(|| rows.iter().position(|(s, e)| cursor >= *s && cursor <= *e))
            .unwrap_or(rows.len().saturating_sub(1));
        // The selection in this text's bytes, as the shell `!` shifts them.
        let off = usize::from(shell);
        let sel = self.selection().map(|(a, b)| (a.saturating_sub(off), b.saturating_sub(off)));
        let mut plain = Vec::new();
        for (i, &(from, to)) in rows.iter().enumerate() {
            let line = &text[from..to];
            // Marks at a byte: the selection's end, the caret, then its start,
            // so the caret always sits outside the selection. A selection that
            // begins or ends on a row boundary belongs to the row it enters.
            let (s, e) = match sel {
                Some((a, b)) => (
                    (a >= from && a < to).then(|| a - from),
                    (b > from && b <= to).then(|| b - from),
                ),
                None => (None, None),
            };
            let caret = (i == caret_row).then(|| cursor - from);
            let mut body = String::new();
            let marks = |body: &mut String, pos: usize| {
                if e == Some(pos) {
                    body.push(SEL_END);
                }
                if caret == Some(pos) {
                    body.push(CARET);
                }
                if s == Some(pos) {
                    body.push(SEL_START);
                }
            };
            for (j, ch) in line.char_indices() {
                marks(&mut body, j);
                body.push(ch);
            }
            marks(&mut body, line.len());
            // Every row of the box starts with the indent that keeps the input's column.
            plain.push(format!("{}{body}", self.prompt_lead(i)));
        }
        let mut start = plain.len().saturating_sub(budget);
        if caret_row < start {
            start = caret_row;
        }
        let end = (start + budget).min(plain.len());
        let input: Vec<String> = plain[start..end].iter().map(|row| self.paint_composer_row(row)).collect();
        self.prompt_box(input, cols)
    }

    /// The prompt: a full-width rule in the agent's colour, then the input rows. The rule is the agent's colour
    /// (red in yolo, green for a shell draft). There is no panel fill and no edge.
    fn prompt_box(&self, input: Vec<String>, cols: usize) -> Vec<String> {
        let mut rows = Vec::with_capacity(input.len() + 1);
        rows.push(self.palette.paint_slot(self.accent_slot(), &"─".repeat(cols)));
        rows.extend(input);
        rows
    }

    /// The slot of the agent name in the footer. Yolo is the error slot and a shell
    /// draft the success slot, whichever agent is active; yolo wins over a shell
    /// draft. Otherwise the next agent's colour.
    fn accent_slot(&self) -> crate::theme::Slot {
        if self.yolo() {
            crate::theme::Slot::Error
        } else if self.input.starts_with('!') {
            shell_slot()
        } else {
            self.agent_slot()
        }
    }

    /// Yolo is shown by colour alone: the mode in the footer and the agent name in the error colour.
    fn yolo(&self) -> bool {
        self.cfg.live_permissions() == crate::config::Permissions::Yolo
    }

    /// A painted row across the full width on the panel fill. Plain with
    /// colour off, where there is no fill.
    fn fill(&self, painted: &str, cols: usize) -> String {
        boxes::fill_row(&self.palette, painted, cols)
    }

    /// The model the footer names: the served name when it differs, and the
    /// named provider it came from.
    fn model_label(&self) -> String {
        let model = if self.status.served.is_empty() || self.status.served == self.cfg.model {
            self.cfg.model.clone()
        } else {
            format!("{} ({})", self.cfg.model, self.status.served)
        };
        if self.cfg.named.iter().any(|n| n.name == self.cfg.active_name) {
            format!("{model} ({})", self.cfg.active_name)
        } else {
            model
        }
    }

    /// Paint one composer row: the indent, then the text with its marks. The
    /// box fills the row across the full width. Rows are already cut to the width.
    fn paint_composer_row(&self, row: &str) -> String {
        // The indent, which is plain: the box draws no bar.
        let cut = row.char_indices().nth(self.prompt_width()).map_or(row.len(), |(i, _)| i);
        let (prefix, fitted) = row.split_at(cut);
        // The label on the first row is in the agent's colour; the blank columns under it are plain.
        let prefix = if prefix.trim().is_empty() { prefix.to_string() } else { self.palette.paint_slot(self.accent_slot(), prefix) };
        let fitted = fitted.to_string();
        // A selection that runs on from the row before, or was cut off the
        // front, starts reversed.
        let open = fitted.contains(SEL_END) && fitted.find(SEL_START).is_none_or(|s| fitted.find(SEL_END) < Some(s));
        let fitted = format!("{}{fitted}", if open { "\x1b[7m" } else { "" })
            .replace(CARET, "\x1b[7m \x1b[0m")
            .replace(SEL_START, "\x1b[7m")
            .replace(SEL_END, "\x1b[27m");
        // A selection that runs on to the next row ends with this one.
        let fitted = if fitted.matches("\x1b[7m").count() > fitted.matches("\x1b[27m").count() + fitted.matches("\x1b[0m").count() {
            fitted + "\x1b[27m"
        } else {
            fitted
        };
        format!("{prefix}{fitted}")
    }

    /// The agent the next message goes to; the footer names it.
    fn next_agent(&self) -> &str {
        self.agent_next.as_deref().unwrap_or(&self.agent)
    }

    /// The colour name an agent takes: its loaded colour, or the hash of its
    /// name for an agent the roster does not hold.
    fn agent_colour(&self, name: &str) -> &str {
        match self.agent_colours.iter().find(|(n, _)| n == name) {
            Some((_, colour)) => colour,
            None => crate::store::default_colour(name),
        }
    }

    /// The slot of the agent the next message goes to: its footer name.
    fn agent_slot(&self) -> crate::theme::Slot {
        colour_slot(self.agent_colour(self.next_agent()))
    }

    /// The prompt's label: the agent's name, or `shell` for a shell draft, then `>` with no space before it.
    fn prompt_label(&self) -> String {
        let name = if self.input.starts_with('!') { "shell" } else { self.next_agent() };
        format!("{name}> ")
    }

    /// Columns the prompt's label takes at the input's left edge.
    fn prompt_width(&self) -> usize {
        self.prompt_label().chars().count()
    }

    /// The plain lead of input row `i`: the label on the first row, and blank columns under it on the others.
    fn prompt_lead(&self, i: usize) -> String {
        if i == 0 { self.prompt_label() } else { " ".repeat(self.prompt_width()) }
    }

    /// Attach an image from the system clipboard, if one is there. Says once
    /// per run when there is no clipboard to read.
    fn paste_image(&mut self, tx: &Sender<Cmd>, dir: &std::path::Path) -> bool {
        use crate::images::Clip;
        let clip = self.paste_cmd.as_deref().map_or(Clip::Unsupported, crate::images::read_clipboard);
        match clip {
            Clip::Image(bytes) => {
                match crate::images::store(bytes, "pasted.png", dir) {
                    Ok(image) => {
                        self.push(Role::Thinking, crate::images::marker(&image));
                        let _ = tx.send(Cmd::Attach(vec![image]));
                    }
                    Err(e) => self.push(Role::Error, format!("pasted image: {e}")),
                }
                self.follow_tail();
                true
            }
            Clip::Unsupported => {
                if !std::mem::replace(&mut self.paste_noted, true) {
                    self.push(Role::Info, "Ctrl+V cannot paste images here: no clipboard tool, or over SSH");
                }
                false
            }
            Clip::Nothing => false,
        }
    }

    /// The selected bytes of the draft, start first, when any are selected.
    fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?.min(self.input.len());
        let (from, to) = (anchor.min(self.cursor), anchor.max(self.cursor));
        (from < to && self.input.is_char_boundary(from) && self.input.is_char_boundary(to)).then_some((from, to))
    }

    /// Move the caret within the draft. Up and Down change rows only; the
    /// plain keys recall history themselves.
    fn move_caret(&mut self, m: Move) {
        let rows = self.draft_rows_now();
        let (row, col) = self.drawn_caret(&rows);
        self.cursor = match m {
            Move::Left => previous_boundary(&self.input, self.cursor),
            Move::Right => next_boundary(&self.input, self.cursor),
            Move::Home => 0,
            Move::End => self.input.len(),
            Move::Up if row > 0 => self.drawn_at(&rows, row - 1, col, true),
            Move::Down if row + 1 < rows.len() => self.drawn_at(&rows, row + 1, col, false),
            Move::Up | Move::Down => self.cursor,
        };
        self.dirty = true;
    }

    /// The draft without the shell `!`, which is drawn as the prompt.
    fn draft_text(&self) -> &str {
        if self.input.starts_with('!') {
            &self.input[1..]
        } else {
            &self.input
        }
    }

    /// The draft's drawn rows at the terminal's width.
    fn draft_rows_now(&self) -> Vec<(usize, usize)> {
        let cols = self.cols.load(Ordering::Relaxed) as usize;
        let lead = self.prompt_width() + 1;
        let width = if cols >= lead + 2 { cols - lead } else { 77 };
        draft_rows(self.draft_text(), width)
    }

    /// The caret's drawn row and its column in characters.
    fn drawn_caret(&self, rows: &[(usize, usize)]) -> (usize, usize) {
        let text = self.draft_text();
        let off = usize::from(self.input.starts_with('!'));
        let probe = self.cursor.saturating_sub(off).min(text.len());
        let row = rows
            .iter()
            .position(|(s, e)| probe >= *s && probe < *e)
            .or_else(|| rows.iter().position(|(s, e)| probe >= *s && probe <= *e))
            .unwrap_or(rows.len().saturating_sub(1));
        let (from, _) = rows[row];
        (row, text[from..probe].chars().count())
    }

    /// The byte offset on a drawn row at a character column. Moving up onto a
    /// shorter row sits on its last character, so the caret stays on that row.
    fn drawn_at(&self, rows: &[(usize, usize)], row: usize, col: usize, back: bool) -> usize {
        let Some(&(from, to)) = rows.get(row) else {
            return self.input.len();
        };
        let text = self.draft_text();
        // The end of a wrapped row is the next row's start, so moving up onto
        // it sits on the last character; the end of a newline row is its own.
        let wrapped = to < text.len() && text.as_bytes()[to] != b'\n';
        let at = match text[from..to].char_indices().nth(col).map(|(i, _)| from + i) {
            Some(at) => at,
            None if back && wrapped => text[from..to]
                .char_indices()
                .last()
                .map(|(i, _)| from + i)
                .unwrap_or(from),
            None => to,
        };
        at + usize::from(self.input.starts_with('!'))
    }

    /// What the status bar says about the draft: the queue edit, or the
    /// accept key for a suggestion. Empty when there is nothing to say.
    fn note_label(&self) -> String {
        // ↑ does nothing while a question or confirmation is open.
        let asking = self.pending.is_some() && !matches!(self.pending, Some(Pending::Pick(_)));
        // While a turn runs the status says what Enter will do.
        match (self.queue_at, asking || !self.status.streaming) {
            (Some(i), _) => {
                let verb = if self.status.streaming { "steer" } else { "send" };
                format!("editing {}/{} · Enter save · ^S {verb} · ^X del", i + 1, self.queued.len())
            }
            (None, true) if self.status.suggestion.is_some() => "→ accept".into(),
            (None, true) if !asking && !self.queued.is_empty() => "↑ edit queue".into(),
            _ => String::new(),
        }
    }

    /// The muted row above the composer while background commands run.
    fn running_row(&self) -> Option<String> {
        match self.status.jobs {
            0 => None,
            1 => Some(self.palette.paint(Role::Thinking, "1 command")),
            n => Some(self.palette.paint(Role::Thinking, &format!("{n} commands"))),
        }
    }

    fn paint_status(&self, cols: usize) -> String {
        let status = self.status_line(cols);
        let mut painted = self.palette.paint(Role::Thinking, &status);
        // What `paint` put ahead of the text: the muted colour, to resume after a count.
        let muted = painted.strip_suffix(&format!("{status}\x1b[0m")).unwrap_or("").to_string();
        let counts = [(self.unseen, format!("↑ {}", self.unseen)), (self.waiting(), format!("{} waiting", self.waiting()))];
        for (n, count) in counts {
            if self.palette.on && n > 0 {
                painted = painted.replacen(&count, &format!("{}{muted}", self.palette.paint(Role::Info, &count)), 1);
            }
        }
        // The context share turns red as the window fills.
        let window = crate::context::window(&self.cfg.model, self.cfg.context_window);
        if let (true, Some(p)) = (self.palette.on, crate::context::percent(self.status.tokens, window)) {
            let pct = format!(" ({p}%)");
            let role = if p >= 80 { Role::Error } else { Role::Info };
            painted = painted.replacen(&pct, &format!("{}{muted}", self.palette.paint(role, &pct)), 1);
        }
        // The activity marker is accent while a turn streams.
        if self.palette.on && self.status.streaming {
            painted = painted.replacen("⋯", &format!("{}{muted}", self.palette.paint(Role::Info, "⋯")), 1);
        }
        painted
    }

    /// The status bar: what it waits on and what the turn is doing on the
    /// left; the context tokens with their share, the cost, and the command
    /// hint on the right; the directory at the far right when it fits.
    fn status_line(&self, cols: usize) -> String {
        if self.released {
            return fit(" mouse released · any key to take it back", cols);
        }
        if let Some(text) = self.prompt_nav_status() {
            return fit(&text, cols);
        }
        if let (Some((secs, attempt, of)), true) = (self.status.retry, self.status.streaming) {
            return fit(&format!(" retrying in {secs}s · {attempt}/{of} · Esc stop"), cols);
        }
        if self.input.starts_with('!') && !self.status.streaming {
            return fit(" shell · local · not sent to the model", cols);
        }
        // The goal follows the directory; the rest of the left part keeps its order.
        let mut left: Vec<String> = Vec::new();
        match &self.status.goal {
            Some((_, round, rounds)) if self.status.goal_paused => left.push(format!("goal {round}/{rounds} · paused")),
            Some((_, round, rounds)) => left.push(format!("goal {round}/{rounds}")),
            None => {}
        }
        if self.panes.len() > 1 {
            left.push(format!("{}/{}", self.at + 1, self.panes.len()));
        }
        let note = self.note_label();
        if !note.is_empty() {
            left.push(note);
        }
        if self.status.streaming {
            left.push("⋯ esc interrupt".into());
        }
        if let Some(start) = self.status.task_start.filter(|_| self.status.streaming) {
            let s = &self.status;
            let out = s.task_usage.2.max(s.chars as u64 / 4);
            left.push(format!("{} · {} · ↓{}", span(start.elapsed()), steps(s.steps), compact_tokens(out)));
        }
        if self.cfg.thinking {
            left.push("think".into());
        }
        if self.queue_at.is_some() && self.status.streaming {
            left.push("paused · editing queue".into());
        }
        if self.unseen > 0 {
            left.push(format!("↑ {}", self.unseen));
        }
        if self.waiting() > 0 {
            left.push(format!("{} waiting", self.waiting()));
        }
        // The tokens with their share of the window, shown only when the window is known.
        let window = crate::context::window(&self.cfg.model, self.cfg.context_window);
        let tokens = match crate::context::percent(self.status.tokens, window) {
            Some(p) => format!("{} ({p}%)", compact_tokens(self.status.tokens)),
            None => compact_tokens(self.status.tokens),
        };
        // The model, the mode, and the effort follow the tokens: the footer's line moved here.
        let effort = self.cfg.effort.clone().unwrap_or_else(|| "default".into());
        let mut right = vec![tokens, self.model_label(), self.cfg.live_permissions().as_str().to_string(), effort];
        if self.cfg.provider == crate::providers::Provider::DeepSeek {
            let cost = crate::pricing::cost(
                &self.cfg.model,
                crate::pricing::now(),
                self.status.hit,
                self.status.miss,
                self.status.output,
            );
            if let Some(c) = cost {
                right.push(if c > 0.0 && c < 0.1 { format!("${c:.3}") } else { format!("${c:.2}") });
            }
        }
        right.push("ctrl+p commands".into());
        // The directory sits at the left with two spaces after it. It takes what
        // is left once the left part and the figures have their room, and it is
        // left out rather than cut the figures.
        let head = left.join(" · ");
        let figures = right.join(" · ");
        let figures_w = figures.chars().count();
        let head_w = head.chars().count();
        let room = if head.is_empty() { cols.saturating_sub(figures_w + 2) } else { cols.saturating_sub(head_w + figures_w + 6) };
        let dir = fit_path(&tilde(&self.root), room).unwrap_or_default();
        let lead = match (dir.is_empty(), head.is_empty()) {
            (true, _) => head,
            (false, true) => dir,
            (false, false) => format!("{dir}  {head}"),
        };
        if lead.is_empty() {
            return fit(&format!("{}{figures}", " ".repeat(cols.saturating_sub(figures_w))), cols);
        }
        let gap = cols.saturating_sub(lead.chars().count() + figures_w);
        if gap < 2 {
            fit(&format!("{lead}  {figures}"), cols)
        } else {
            format!("{lead}{}{figures}", " ".repeat(gap))
        }
    }
}

/// A live session's name: its first message, or `new` before one.
fn title_of(entries: &[Entry]) -> String {
    entries
        .iter()
        .find(|e| e.role == Role::User)
        .map(|e| crate::store::cut_title(&e.text))
        .unwrap_or_else(|| "new".into())
}

/// Tool time: `12ms` under a second, `1.4s` from there.
pub fn duration(ms: u128) -> String {
    if ms < 1000 {
        format!("{ms}ms")
    } else {
        format!("{:.1}s", ms as f64 / 1000.0)
    }
}

/// 1234 draws as `1.2K`, 1_200_000 as `1.2M`. Below a thousand stays exact.
fn compact_tokens(n: u64) -> String {
    fn scaled(value: f64, unit: &str) -> String {
        let text = format!("{value:.1}");
        let text = text.strip_suffix(".0").unwrap_or(&text);
        format!("{text}{unit}")
    }
    if n >= 1_000_000 {
        scaled(n as f64 / 1_000_000.0, "M")
    } else if n >= 1_000 {
        scaled(n as f64 / 1_000.0, "K")
    } else {
        n.to_string()
    }
}

fn extract_images(text: &str, root: &std::path::Path) -> (String, Vec<crate::api::Image>) {
    let mut keep = Vec::new();
    let mut images = Vec::new();
    for token in text.split_whitespace() {
        let lower = token.to_ascii_lowercase();
        let looks_image = [".png", ".jpg", ".jpeg", ".gif", ".webp"]
            .iter()
            .any(|ext| lower.ends_with(ext));
        if looks_image {
            if let Ok(image) = crate::images::attach(token, root) {
                images.push(image);
                continue;
            }
        }
        keep.push(token);
    }
    (keep.join(" "), images)
}

const ALL_CHIPS: [(&str, &str); 4] = [("y", "yes"), ("n", "no"), ("s", "session"), ("a", "always")];

fn chip_text(chips: &[(&str, &str)]) -> String {
    chips.iter().map(|(k, l)| format!("[{k}] {l}")).collect::<Vec<_>>().join("  ")
}

fn fit(text: &str, cols: usize) -> String {
    if text.chars().count() <= cols {
        return text.to_string();
    }
    let mut out: String = text.chars().take(cols.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Marks the caret cell before colour escapes are added, so truncating a row
/// can never cut a control sequence in half.
const CARET: char = '\u{0}';

/// Where the draft's selection starts and ends, until the painter swaps
/// them for reverse video.
const SEL_START: char = '\u{e000}';
const SEL_END: char = '\u{e001}';

/// Keep the end of a row, dropping the left and marking the cut with an ellipsis.
/// The one line that reports a new session root.
pub(crate) fn root_report(path: &std::path::Path) -> String {
    format!("cwd: {} (prompt cache reset)", tilde(path))
}

/// A path with the home directory written as `~`.
fn tilde(path: &std::path::Path) -> String {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    match home.as_deref().and_then(|h| path.strip_prefix(h).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".into(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// The session directory in at most `room` columns, shortened in steps: the
/// whole path, parents cut to their first character (a dot folder to two),
/// the parents as `…`, then the last folder cut from the front when 8 or more
/// columns are left. `None` when even that does not fit.
fn fit_path(path: &str, room: usize) -> Option<String> {
    let width = |s: &str| s.chars().count();
    if width(path) <= room {
        return Some(path.to_string());
    }
    let (lead, rest) = match path.strip_prefix("~/") {
        Some(rest) => ("~/", rest),
        None => path.strip_prefix('/').map_or(("", path), |rest| ("/", rest)),
    };
    let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
    let last = *parts.last()?;
    if parts.len() > 1 {
        // The two folders nearest the session stay whole; earlier ones give way.
        let keep = parts.len().saturating_sub(2);
        let parents: Vec<String> = parts[..keep]
            .iter()
            .map(|p| p.chars().take(if p.starts_with('.') { 2 } else { 1 }).collect())
            .collect();
        let kept = parts[keep..].join("/");
        let short = if parents.is_empty() {
            format!("{lead}{kept}")
        } else {
            format!("{lead}{}/{kept}", parents.join("/"))
        };
        for short in [short, format!("…/{last}")] {
            if width(&short) <= room {
                return Some(short);
            }
        }
    }
    (room >= 8).then(|| tail(last, room))
}

/// The draft as drawn rows: byte ranges in `text`, broken at the last space
/// that fits in `width` columns, or mid-word when no space does.
fn draft_rows(text: &str, width: usize) -> Vec<(usize, usize)> {
    let width = width.max(1);
    let mut rows = Vec::new();
    let mut base = 0;
    for line in text.split('\n') {
        let chars: Vec<(usize, char)> = line.char_indices().collect();
        let mut start = 0;
        while chars.len() - start > width {
            // A space stays on the row it ends, so no character is hidden.
            let cut = chars[start..start + width]
                .iter()
                .rposition(|(_, c)| *c == ' ')
                .map(|i| start + i + 1)
                .unwrap_or(start + width);
            let from = chars[start].0;
            let to = chars[cut].0;
            rows.push((base + from, base + to));
            start = cut;
        }
        let from = chars.get(start).map(|(i, _)| *i).unwrap_or(line.len());
        rows.push((base + from, base + line.len()));
        base += line.len() + 1;
    }
    rows
}

fn tail(text: &str, width: usize) -> String {
    let count = text.chars().count();
    if count <= width {
        return text.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let keep: String = text.chars().skip(count - (width - 1)).collect();
    format!("…{keep}")
}

/// The prompt asks with the verb alone; the tool row above names the command.
/// `1 step`, `3 steps`.
fn steps(n: usize) -> String {
    if n == 1 { "1 step".into() } else { format!("{n} steps") }
}

/// A finished task in one line: `42s · 5 steps · 18K in (92% cached) · 1.4K out · $0.004`.
/// Parts that are unknown are left out.
pub fn task_line(took: Duration, step_count: usize, hit: u64, miss: u64, out: u64, cost: Option<f64>) -> String {
    let mut parts = vec![span(took)];
    if step_count > 0 {
        parts.push(steps(step_count));
    }
    let input = hit + miss;
    if input > 0 {
        parts.push(format!("{} in ({}% cached)", compact_tokens(input), hit * 100 / input));
    }
    if out > 0 {
        parts.push(format!("{} out", compact_tokens(out)));
    }
    if let Some(c) = cost.filter(|c| *c > 0.0) {
        parts.push(if c < 0.1 { format!("${c:.3}") } else { format!("${c:.2}") });
    }
    parts.join(" · ")
}

/// A duration as `4s` or `1m12s`.
fn span(d: Duration) -> String {
    let s = d.as_secs();
    if s < 60 { format!("{s}s") } else { format!("{}m{:02}s", s / 60, s % 60) }
}

fn verb(what: &str) -> &'static str {
    match what.split_whitespace().next().unwrap_or("") {
        "run" => "run it?",
        "write" => "write it?",
        "save" => "save it?",
        "delete" => "delete it?",
        _ => "approve?",
    }
}

/// The byte where the word after (`forward`) or before the caret at `i`
/// ends: spaces and punctuation are skipped first, as readline does. A word
/// is letters, digits, and `_`.
/// One edit to a line of text at `caret`: typing, deleting by character,
/// word, or row, caret moves, and pasting `clip` on Ctrl+V. The composer and
/// the answer row share it. Returns false for a key it does not edit with.
fn edit_line(text: &mut String, caret: &mut usize, key: &Key, clip: &str) -> bool {
    let c = char_boundary(text, *caret);
    *caret = c;
    let start = text[..c].rfind('\n').map_or(0, |i| i + 1);
    let end = text[c..].find('\n').map_or(text.len(), |i| c + i);
    let (cut, at) = match key {
        Key::Char(ch) => {
            text.insert(c, *ch);
            (None, c + ch.len_utf8())
        }
        Key::Ctrl('v') => {
            text.insert_str(c, clip);
            (None, c + clip.len())
        }
        Key::Backspace => (Some(previous_boundary(text, c)..c), previous_boundary(text, c)),
        Key::Delete => (Some(c..next_boundary(text, c)), c),
        Key::Left => (None, previous_boundary(text, c)),
        Key::Right => (None, next_boundary(text, c)),
        Key::Home | Key::Ctrl('a') => (None, start),
        Key::End => (None, end),
        Key::Word(m) => (None, word_edge(text, c, *m == Move::Right)),
        Key::DeleteWord(true) => (Some(c..word_edge(text, c, true)), c),
        Key::DeleteWord(false) | Key::Ctrl('w') => (Some(word_edge(text, c, false)..c), word_edge(text, c, false)),
        Key::Ctrl('u') => (Some(start..c), start),
        Key::Ctrl('k') => (Some(c..end), c),
        _ => return false,
    };
    if let Some(range) = cut {
        text.replace_range(range, "");
    }
    *caret = at;
    true
}

fn char_boundary(text: &str, at: usize) -> usize {
    let mut at = at.min(text.len());
    while !text.is_char_boundary(at) { at -= 1; }
    at
}

/// A drawn row without its escape sequences.
fn plain(row: &str) -> String {
    let mut out = String::new();
    let mut chars = row.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
            continue;
        }
        match chars.next() {
            // CSI runs to a final byte; OSC to BEL or ESC backslash.
            Some('[') => while chars.next().is_some_and(|c| !('@'..='~').contains(&c)) {},
            Some(']') => {
                while let Some(c) = chars.next() {
                    if c == '\x07' || (c == '\x1b' && chars.next_if_eq(&'\\').is_some()) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The cells a drag covers on each row it touches, in text order: from the
/// press to the pointer. `ponytail:` one column per character.
fn drag_spans(a: (u16, u16), b: (u16, u16)) -> Vec<(usize, usize, usize)> {
    let ((x0, y0), (x1, y1)) = if (a.1, a.0) <= (b.1, b.0) { (a, b) } else { (b, a) };
    (y0..=y1)
        .map(|y| {
            let from = if y == y0 { x0 as usize - 1 } else { 0 };
            let to = if y == y1 { x1 as usize } else { usize::MAX };
            (y as usize - 1, from, to)
        })
        .collect()
}

/// The text a drag covers, one line per row, trailing spaces dropped.
fn selected_text(rows: &[String], a: (u16, u16), b: (u16, u16)) -> String {
    drag_spans(a, b)
        .into_iter()
        .filter_map(|(row, from, to)| {
            let text: Vec<char> = plain(rows.get(row)?).chars().collect();
            let to = to.min(text.len());
            Some(text.get(from.min(to)..to)?.iter().collect::<String>().trim_end().to_string())
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// Draw a live drag reversed. Rows it covers lose their colour meanwhile.
fn highlight(screen: &mut [String], drag: Option<(u16, u16, u16, u16)>) {
    let Some((ax, ay, x, y)) = drag else { return };
    if (ax, ay) == (x, y) {
        return;
    }
    for (row, from, to) in drag_spans((ax, ay), (x, y)) {
        let Some(line) = screen.get_mut(row) else { continue };
        let text: Vec<char> = plain(line).chars().collect();
        let to = to.min(text.len());
        let from = from.min(to);
        let part = |r: std::ops::Range<usize>| text[r].iter().collect::<String>();
        *line = format!("{}\x1b[7m{}\x1b[27m{}", part(0..from), part(from..to), part(to..text.len()));
    }
}

fn word_edge(s: &str, i: usize, forward: bool) -> usize {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    if forward {
        let rest = &s[i..];
        let start = rest.char_indices().find(|(_, c)| word(*c)).map_or(rest.len(), |(k, _)| k);
        let end = rest[start..].char_indices().find(|(_, c)| !word(*c)).map_or(rest.len() - start, |(k, _)| k);
        i + start + end
    } else {
        let before: Vec<(usize, char)> = s[..i].char_indices().collect();
        let mut k = before.len();
        while k > 0 && !word(before[k - 1].1) {
            k -= 1;
        }
        while k > 0 && word(before[k - 1].1) {
            k -= 1;
        }
        before.get(k).map_or(i, |(at, _)| *at)
    }
}

/// The byte after the character at `i`, or the end.
fn next_boundary(s: &str, i: usize) -> usize {
    s[i.min(s.len())..].chars().next().map_or(s.len(), |c| i + c.len_utf8())
}

fn previous_boundary(s: &str, mut i: usize) -> usize {
    if i == 0 {
        return 0;
    }
    i -= 1;
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(8);
    let mut out = Vec::new();
    for raw in text.split('\n') {
        if raw.is_empty() {
            out.push(String::new());
            continue;
        }
        // Leading spaces are layout, as in `/help`; keep them.
        let indent = raw.len() - raw.trim_start_matches(' ').len();
        let mut line = raw[..indent].to_string();
        for word in raw[indent..].split(' ') {
            if line.len() == indent {
                line.push_str(word);
            } else if line.chars().count() + 1 + word.chars().count() <= width {
                line.push(' ');
                line.push_str(word);
            } else {
                out.push(std::mem::take(&mut line));
                line.push_str(word);
            }
            while line.chars().count() > width {
                let cut = line
                    .char_indices()
                    .nth(width)
                    .map(|(i, _)| i)
                    .unwrap_or(line.len());
                let rest = line.split_off(cut);
                out.push(std::mem::take(&mut line));
                line = rest;
            }
        }
        out.push(line);
    }
    out
}

fn history_path() -> std::path::PathBuf {
    crate::config::dirs_state().join("imp").join("history")
}

fn load_history() -> Vec<String> {
    // Tests neither read nor write the user's real history.
    if cfg!(test) {
        return Vec::new();
    }
    std::fs::read_to_string(history_path())
        .map(|t| t.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

fn save_history(history: &[String]) {
    if cfg!(test) {
        return;
    }
    let path = history_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut deduped: Vec<&String> = Vec::new();
    for h in history {
        if deduped.last() != Some(&h) {
            deduped.push(h);
        }
    }
    let body: String = deduped.iter().map(|l| format!("{l}\n")).collect();
    let _ = std::fs::write(path, body);
}

/// The rows a restored history draws: user and assistant text, and one
/// row per tool call. Reasoning, system, and tool results stay hidden.
fn replay(history: &[crate::api::Message], root: &std::path::Path) -> Vec<(Role, String)> {
    use crate::api::Role as Api;
    let mut rows = Vec::new();
    for m in history {
        match m.role {
            Api::User => rows.push((Role::User, m.content.clone())),
            Api::Assistant => {
                if !m.content.trim().is_empty() {
                    rows.push((Role::Assistant, m.content.clone()));
                }
                for call in &m.tool_calls {
                    let args = serde_json::from_str(&call.arguments).unwrap_or_default();
                    // ponytail: no mark; the log does not say if the call failed.
                    let summary = crate::agent::relative(crate::agent::describe(&call.name, &args), root);
                    rows.push((Role::Tool, format!("▸ {summary}")));
                }
            }
            _ => {}
        }
    }
    rows
}

/// The session's to-do list as an event, or none when the session has no file yet.
fn todos_event(session: &crate::agent::Session) -> Option<Ev> {
    let meta = session.log.as_ref()?.meta();
    Some(Ev::Todos(meta.todos, meta.next_todo))
}

/// Draw a restored session and its context size.
fn send_replay(tx: &Sender<Ev>, history: &[crate::api::Message], root: &std::path::Path) {
    let _ = tx.send(Ev::Replay(replay(history, root)));
    let _ = tx.send(Ev::Usage {
        tokens: Some(crate::api::estimate_tokens(history)),
        hit: 0,
        miss: 0,
        output: 0,
        model: None,
    });
}

/// The context estimate at a turn's end. Tokens were counted per request.
fn context_usage(session: &Session) -> Ev {
    Ev::Usage {
        tokens: Some(crate::api::estimate_tokens(&session.history)),
        hit: 0,
        miss: 0,
        output: 0,
        model: session.last_model.clone(),
    }
}

/// Run the interface until the user quits. Returns the final session id.
/// A worker thread for one session: its command sender, its event receiver,
/// and the id of the session it is logging to.
type Worker = (Sender<Cmd>, Receiver<Ev>, std::sync::Arc<std::sync::Mutex<String>>, Sender<Ev>);

/// One line naming what woke the session: a check-in or a job's end.
fn wake_summary(note: &str) -> String {
    let jobs: Vec<String> = note
        .split_whitespace()
        .collect::<Vec<_>>()
        .windows(2)
        .filter(|w| w[0].eq_ignore_ascii_case("job") && w[1].trim_end_matches(['.', ':']).parse::<u64>().is_ok())
        .map(|w| format!("job {}", w[1].trim_end_matches(['.', ':'])))
        .fold(Vec::new(), |mut acc, j| {
            if !acc.contains(&j) {
                acc.push(j);
            }
            acc
        });
    let kind = match (note.contains("ended with exit"), note.contains("check-in you asked for")) {
        (true, true) => "job ended, check-in",
        (true, false) => "job ended",
        _ => "check-in",
    };
    if jobs.is_empty() { kind.to_string() } else { format!("{kind}: {}", jobs.join(", ")) }
}

fn spawn_worker(session: Session, sessions_dir: std::path::PathBuf) -> Worker {
    let (cmd_tx, cmd_rx) = channel::<Cmd>();
    let (ev_tx, ev_rx) = channel::<Ev>();
    // A side question runs on its own thread and answers here, so a turn never waits for it.
    let side_tx = ev_tx.clone();
    let mut worker_session = session;
    // Skill instructions queued by `/skill`, sent with the next prompt only.
    let mut pending_skills: Vec<String> = Vec::new();
    // This worker can wake the session for check-ins.
    worker_session.wakes = true;
    if worker_session
        .history
        .iter()
        .any(|m| m.role != crate::api::Role::System)
    {
        send_replay(&ev_tx, &worker_session.history, &worker_session.tools.root);
    }
    if let Some(ev) = todos_event(&worker_session) {
        let _ = ev_tx.send(ev);
    }
    let session_id = std::sync::Arc::new(std::sync::Mutex::new(
        worker_session
            .log
            .as_ref()
            .map(|l| l.id.clone())
            .unwrap_or_default(),
    ));
    std::thread::spawn({
        let ev_tx = ev_tx.clone();
        let session_id = session_id.clone();
        move || {
        // Commands that arrived during a goal round, run after it.
        let mut queued: std::collections::VecDeque<Cmd> = Default::default();
        // The running jobs last sent, so the count and the Background list follow only changes.
        let mut jobs_sent: Vec<JobRow> = Vec::new();
        // The history length last sent, so the context for side questions follows only changes.
        let mut context_sent = usize::MAX;
        loop {
            if worker_session.history.len() != context_sent {
                context_sent = worker_session.history.len();
                let _ = ev_tx.send(Ev::Context(worker_session.history.clone()));
            }
            let rows: Vec<JobRow> = worker_session
                .jobs
                .running_rows()
                .into_iter()
                .map(|(id, command, elapsed, log)| JobRow { id, command, elapsed: elapsed.as_secs(), last: last_line(&log), log })
                .collect();
            if rows != jobs_sent {
                let _ = ev_tx.send(Ev::Jobs(rows.len()));
                let _ = ev_tx.send(Ev::JobRows(rows.clone()));
                jobs_sent = rows;
            }
            // A second's wait, so a due check-in can start a turn while idle.
            let next = if let Some(cmd) = queued.pop_front() { Ok(cmd) } else { match cmd_rx.recv_timeout(Duration::from_secs(1)) {
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if let Some(note) = worker_session.due() {
                        let what = wake_summary(&note);
                        let _ = ev_tx.send(Ev::Woke(what));
                        let mut hooks = WorkerHooks {
                            tx: ev_tx.clone(),
                            waited: Duration::ZERO,
                        };
                        let result = worker_session.turn(&note, &mut hooks);
                        let _ = ev_tx.send(context_usage(&worker_session));
                        let _ = ev_tx.send(Ev::Done(result.err()));
                    }
                    continue;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => Err(std::sync::mpsc::RecvError),
                Ok(cmd) => Ok(cmd),
            } };
            match next {
                Ok(Cmd::ForkAt(k)) => match worker_session.fork_at(k) {
                    Ok(new_id) => {
                        if let Ok(mut slot) = session_id.lock() {
                            *slot = new_id.clone();
                        }
                        send_replay(&ev_tx, &worker_session.history, &worker_session.tools.root);
                        if let Some(ev) = todos_event(&worker_session) {
                            let _ = ev_tx.send(ev);
                        }
                        let _ = ev_tx.send(Ev::Info(format!("fork: {new_id} (cut before message {})", k + 1)));
                    }
                    Err(e) => {
                        let _ = ev_tx.send(Ev::Error(e));
                    }
                },
                Ok(Cmd::Revert(k)) => match worker_session.revert_from(k) {
                    Ok(report) => {
                        send_replay(&ev_tx, &worker_session.history, &worker_session.tools.root);
                        let _ = ev_tx.send(Ev::Reverted { from: k, files: report.restored.len(), shell: report.shell });
                    }
                    Err(e) => {
                        let _ = ev_tx.send(Ev::Error(e));
                    }
                },
                // An empty text resumes the saved goal; with no goal there is nothing to resume.
                Ok(Cmd::Goal(text)) if text.is_empty() && worker_session.goal.is_none() => {
                    let _ = ev_tx.send(Ev::Info("no goal to resume".into()));
                }
                Ok(Cmd::Goal(text)) => {
                    let mut message = if text.is_empty() {
                        worker_session.resume_goal().unwrap_or_default()
                    } else {
                        worker_session.start_goal(&text)
                    };
                    loop {
                        let Some(goal) = worker_session.goal.clone() else { break };
                        let _ = ev_tx.send(Ev::GoalRound { text: goal.text, round: goal.round, rounds: goal.rounds });
                        let mut hooks = WorkerHooks { tx: ev_tx.clone(), waited: Duration::ZERO };
                        let result = worker_session.turn(&message, &mut hooks);
                        let _ = ev_tx.send(context_usage(&worker_session));
                        let failed = result.is_err() || worker_session.cancel.load(Ordering::Relaxed);
                        let _ = ev_tx.send(Ev::Done(result.err()));
                        // What the user did during the round decides whether another starts.
                        let mut stop = failed.then(|| "goal stopped".to_string());
                        let mut paused_now = false;
                        while let Ok(cmd) = cmd_rx.try_recv() {
                            match cmd {
                                // Paused after this round: the goal is kept.
                                Cmd::GoalPause => paused_now = true,
                                Cmd::GoalOff => {
                                    stop.get_or_insert_with(|| "goal cleared".into());
                                }
                                Cmd::Prompt(_) | Cmd::Quit | Cmd::Goal(_) => {
                                    stop.get_or_insert_with(|| "goal stopped: you took over".into());
                                    queued.push_back(cmd);
                                }
                                other => queued.push_back(other),
                            }
                        }
                        if let Some(why) = stop {
                            worker_session.goal = None;
                            let _ = ev_tx.send(Ev::GoalEnd(why));
                            break;
                        }
                        if paused_now {
                            worker_session.pause_goal();
                            let _ = ev_tx.send(Ev::GoalPaused);
                            break;
                        }
                        match worker_session.goal_next() {
                            Ok(next) => message = next,
                            Err(why) => {
                                let _ = ev_tx.send(Ev::GoalEnd(why));
                                break;
                            }
                        }
                    }
                }
                Ok(Cmd::GoalPause) => {
                    if worker_session.goal.is_some() {
                        worker_session.pause_goal();
                        let _ = ev_tx.send(Ev::GoalPaused);
                    } else {
                        let _ = ev_tx.send(Ev::Info("no goal to pause".into()));
                    }
                }
                Ok(Cmd::GoalEdit(text)) => match worker_session.edit_goal(&text) {
                    Ok(()) => {
                        let _ = ev_tx.send(Ev::Info("goal edited; the round stays".into()));
                    }
                    Err(why) => {
                        let _ = ev_tx.send(Ev::Info(why));
                    }
                },
                Ok(Cmd::Change(name)) => worker_session.set_change(name),
                Ok(Cmd::Todo(op)) => {
                    let result = match &worker_session.log {
                        Some(log) => log.update_todos(op),
                        None => Err("nothing to save yet".into()),
                    };
                    match result {
                        Ok(reply) => {
                            let _ = ev_tx.send(Ev::Info(reply));
                        }
                        Err(e) => {
                            let _ = ev_tx.send(Ev::Error(e));
                        }
                    }
                    if let Some(ev) = todos_event(&worker_session) {
                        let _ = ev_tx.send(ev);
                    }
                }
                Ok(Cmd::GoalOff) => {
                    if worker_session.goal.is_some() {
                        worker_session.clear_goal();
                        let _ = ev_tx.send(Ev::GoalEnd("goal cleared".into()));
                    }
                }
                Ok(Cmd::LoadSkill(name)) => {
                    match skill_body(&worker_session.skills, &worker_session.cfg.disabled_skills, &name) {
                        Ok(body) => pending_skills.push(body),
                        Err(reason) => {
                            let _ = ev_tx.send(Ev::Info(reason));
                        }
                    }
                }
                Ok(Cmd::Attach(images)) => {
                    for image in images {
                        if let Err(e) = worker_session.attach_image(image) {
                            let _ = ev_tx.send(Ev::Error(e));
                        }
                    }
                }
                Ok(Cmd::Diff(args)) => {
                    let ev = match args.strip_prefix("git") {
                        Some(rest) if rest.is_empty() || rest.starts_with(' ') => match worker_session.git_changes(rest) {
                            Ok(files) => Ev::Diff(files, true),
                            Err(why) => Ev::Error(why),
                        },
                        _ => Ev::Diff(worker_session.session_changes(), false),
                    };
                    let _ = ev_tx.send(ev);
                }
                Ok(Cmd::Detach) => {
                    if let Some(image) = worker_session.attachments.pop() {
                        let _ = ev_tx.send(Ev::Info(format!("removed {}", crate::images::marker(&image))));
                    }
                }
                Ok(cmd @ (Cmd::Prompt(_) | Cmd::Retry(_))) => {
                    let text = match cmd {
                        Cmd::Retry(text) if !worker_session.retry(&text) => {
                            let _ = ev_tx.send(Ev::Info("nothing to retry".into()));
                            let _ = ev_tx.send(Ev::Done(None));
                            continue;
                        }
                        Cmd::Prompt(text) => compose_turn(&mut pending_skills, &text),
                        Cmd::Retry(text) => text,
                        _ => unreachable!(),
                    };
                    let mut hooks = WorkerHooks {
                        tx: ev_tx.clone(),
                        waited: Duration::ZERO,
                    };
                    let result = worker_session.turn(&text, &mut hooks);
                    let _ = ev_tx.send(context_usage(&worker_session));
                    let ok = result.is_ok();
                    let _ = ev_tx.send(Ev::Done(result.err()));
                    // After Done, so the chat never waits for it.
                    let cancelled = worker_session.cancel.load(Ordering::Relaxed);
                    if ok && !cancelled && worker_session.wants_suggestion() {
                        if let Some((text, (hit, miss, output))) = worker_session.suggest() {
                            let _ = ev_tx.send(Ev::Usage { tokens: None, hit, miss, output, model: None });
                            let _ = ev_tx.send(Ev::Suggest(text));
                        }
                    }
                    // A summary title after the first turn, but never while the user
                    // has sent something: that message is kept and runs first.
                    if ok && !cancelled {
                        match cmd_rx.try_recv() {
                            Ok(cmd) => queued.push_back(cmd),
                            Err(_) if queued.is_empty() => {
                                if let Some((title, (hit, miss, output))) = worker_session.title_summary() {
                                    let _ = ev_tx.send(Ev::Usage { tokens: None, hit, miss, output, model: None });
                                    if let Some(log) = &worker_session.log {
                                        let _ = log.retitle(&title);
                                    }
                                    let _ = ev_tx.send(Ev::Title(title));
                                }
                            }
                            Err(_) => {}
                        }
                    }
                }
                Ok(Cmd::SetThinking(on)) => worker_session.cfg.thinking = on,
                Ok(Cmd::SetEffort(level)) => worker_session.cfg.effort = level,
                Ok(Cmd::SetAgent(name)) => {
                    let name = crate::store::resolve_agent(&name).to_string();
                    let found = worker_session
                        .roster
                        .iter()
                        .find(|a| a.name == name)
                        .cloned();
                    if let Some(agent) = found {
                        let mut hooks = WorkerHooks {
                            tx: ev_tx.clone(),
                            waited: Duration::ZERO,
                        };
                        worker_session.switch_agent(agent);
                        let _ = &mut hooks;
                    } else {
                        let names: Vec<String> = worker_session
                            .roster
                            .iter()
                            .map(|a| a.name.clone())
                            .collect();
                        let _ = ev_tx.send(Ev::Error(format!(
                            "no agent {name}; available: {}",
                            names.join(", ")
                        )));
                    }
                }
                Ok(Cmd::Fork) => match worker_session.fork() {
                    Ok((new_id, old_id)) => {
                        if let Ok(mut slot) = session_id.lock() {
                            *slot = new_id.clone();
                        }
                        if let Some(ev) = todos_event(&worker_session) {
                            let _ = ev_tx.send(ev);
                        }
                        let _ = ev_tx.send(Ev::Info(format!("fork: {new_id} (from {old_id})")));
                    }
                    Err(e) => {
                        let _ = ev_tx.send(Ev::Error(e));
                    }
                },
                Ok(Cmd::ShowAgent) => {
                    let _ = ev_tx.send(Ev::Info(crate::agent::describe_agent(
                        &worker_session.agent,
                        &worker_session.cfg,
                    )));
                }
                Ok(Cmd::SetRoot(path)) => match worker_session.set_root(path.clone()) {
                    Ok(()) => {
                        let _ = ev_tx.send(Ev::Root(path.clone()));
                        let _ = ev_tx.send(Ev::Info(root_report(&path)));
                    }
                    Err(e) => {
                        let _ = ev_tx.send(Ev::Error(e));
                    }
                },
                Ok(Cmd::Resume(id)) => {
                    match worker_session.resume_id(&sessions_dir, &id) {
                        Ok(()) => {
                            if let Ok(mut slot) = session_id.lock() {
                                *slot = id.clone();
                            }
                            send_replay(&ev_tx, &worker_session.history, &worker_session.tools.root);
                            if let Some(ev) = todos_event(&worker_session) {
                                let _ = ev_tx.send(ev);
                            }
                            let _ = ev_tx.send(Ev::Info(format!("resumed {id}")));
                        }
                        Err(e) => {
                            let _ = ev_tx.send(Ev::Error(e));
                        }
                    }
                    let _ = ev_tx.send(Ev::Done(None));
                }
                Ok(Cmd::NewSession) => {
                    let log = crate::store::Log::create(
                        &sessions_dir,
                        &worker_session.tools.root,
                        &worker_session.cfg.model,
                    );
                    worker_session.reset();
                    worker_session.attach_log(log);
                    worker_session.tools.clear_buffers();
                    if let (Some(log), Ok(mut slot)) = (&worker_session.log, session_id.lock()) {
                        *slot = log.id.clone();
                    }
                    // A session without a file yet has no list: show it empty.
                    let _ = ev_tx.send(todos_event(&worker_session).unwrap_or(Ev::Todos(Vec::new(), 1)));
                    let _ = ev_tx.send(Ev::Info("new session".into()));
                    let _ = ev_tx.send(Ev::Done(None));
                }
                Ok(Cmd::Rename(id, title)) => {
                    match crate::store::Log::rename(&sessions_dir, &id, &title) {
                        Ok(()) => {
                            let _ = ev_tx.send(Ev::Info(format!("renamed {id}")));
                        }
                        Err(e) => {
                            let _ = ev_tx.send(Ev::Error(e));
                        }
                    }
                    let _ = ev_tx.send(Ev::Done(None));
                }
                Ok(Cmd::Delete(id)) => {
                    match crate::store::Log::delete(&sessions_dir, &id) {
                        Ok(()) => {
                            let _ = ev_tx.send(Ev::Info(format!("deleted {id}")));
                        }
                        Err(e) => {
                            let _ = ev_tx.send(Ev::Error(e));
                        }
                    }
                    let _ = ev_tx.send(Ev::Done(None));
                }
                Ok(Cmd::SetConfig(key, value)) => {
                    let _ = worker_session.cfg.set(&key, &value);
                }
                Ok(Cmd::SetPermissions(mode)) => {
                    worker_session.set_permissions(mode);
                }
                Ok(Cmd::RevokeAllow { shape, always }) => {
                    if let Err(e) = worker_session.revoke_allow(&shape, always) {
                        let _ = ev_tx.send(Ev::Error(e));
                    }
                }
                Ok(Cmd::AllowAlways(shape)) => match worker_session.cfg.allow_always(&shape) {
                    Ok(()) => {
                        let _ = ev_tx.send(Ev::Allow { shape: shape.clone(), always: true });
                        let _ = ev_tx.send(Ev::Info(format!("allow = {shape}")));
                    }
                    Err(e) => {
                        let _ = ev_tx.send(Ev::Error(e));
                    }
                },
                Ok(Cmd::Reload) => {
                    // The config first: only keys the file changed apply.
                    let path = worker_session.cfg.file.clone().unwrap_or_else(Config::config_path);
                    match Config::load(&path) {
                        Ok(new) => {
                            let (changed, removed) = worker_session.cfg.reload_from(&new);
                            crate::render::set_renderers(&worker_session.cfg.render);
                            for line in changed {
                                let _ = ev_tx.send(Ev::Info(line));
                            }
                            if !removed.is_empty() {
                                let _ = ev_tx.send(Ev::Info(format!("restart to reset {}", removed.join(", "))));
                            }
                            if let Some(note) = crate::config::unknown_note(&new.unknown) {
                                let _ = ev_tx.send(Ev::Info(note));
                            }
                            let _ = ev_tx.send(Ev::Config(Box::new(new)));
                        }
                        Err(e) => {
                            let _ = ev_tx.send(Ev::Error(format!("config not reloaded: {e}")));
                        }
                    }
                    match worker_session.reload() {
                        Ok(()) => {
                            let _ = ev_tx.send(Ev::Info(
                                "reloaded the config, instructions and skills; prompt cache reset".to_string(),
                            ));
                        }
                        Err(e) => {
                            let _ = ev_tx.send(Ev::Error(e));
                        }
                    }
                    let _ = ev_tx.send(Ev::Done(None));
                }
                Ok(Cmd::Compact(focus)) => {
                    let mut hooks = WorkerHooks {
                        tx: ev_tx.clone(),
                        waited: Duration::ZERO,
                    };
                    if let Err(e) = worker_session.compact(&mut hooks, focus.as_deref()) {
                        let _ = ev_tx.send(Ev::Error(e));
                    }
                    let _ = ev_tx.send(Ev::Done(None));
                }
                Ok(Cmd::Reset) => {
                    let system = worker_session
                        .history
                        .first()
                        .filter(|m| m.role == crate::api::Role::System)
                        .cloned();
                    worker_session.history.clear();
                    worker_session.tools.clear_buffers();
                    if let Some(m) = system {
                        worker_session.history.push(m);
                    }
                }
                Ok(Cmd::ListModels) => {
                    let provider = worker_session.cfg.provider;
                    let base = worker_session.cfg.base_url.clone();
                    let key = worker_session.cfg.api_key.clone();
                    let models =
                        crate::providers::list_models(provider, &base, &key)
                            .unwrap_or_else(|_| crate::providers::catalog(provider));
                    let _ = ev_tx.send(Ev::Models(models));
                }
                Ok(Cmd::SetModel(name)) => worker_session.cfg.model = name,
                Ok(Cmd::Edit(argv)) => {
                    let message = match attach_argv(&argv) {
                        Some(0) | None => "editor closed".to_string(),
                        Some(code) => format!("editor exited {code}"),
                    };
                    let _ = ev_tx.send(Ev::Info(message));
                }
                Ok(Cmd::Open(argv)) => {
                    let what = argv.last().cloned().unwrap_or_default();
                    let result = match argv.split_first() {
                        Some((program, args)) => std::process::Command::new(program)
                            .args(args)
                            .current_dir(&worker_session.tools.root)
                            .spawn()
                            .map(|_| ()),
                        None => Err(std::io::Error::other("no opener")),
                    };
                    match result {
                        Ok(()) => {
                            let _ = ev_tx.send(Ev::Info(format!("opened {what}")));
                        }
                        Err(e) => {
                            let _ = ev_tx.send(Ev::Error(e.to_string()));
                        }
                    }
                }
                Ok(Cmd::Shell) => {
                    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
                    let mut hooks = WorkerHooks {
                        tx: ev_tx.clone(),
                        waited: Duration::ZERO,
                    };
                    // Start in the session directory, not where imp was launched.
                    let code = hooks.run_attached(&crate::agent::in_dir(&worker_session.tools.root, &format!("exec {shell}")));
                    let message = match code {
                        Some(0) | None => "shell closed".to_string(),
                        Some(code) => format!("shell exited {code}"),
                    };
                    let _ = ev_tx.send(Ev::Info(message));
                }
                Ok(Cmd::RenameCurrent(title)) => {
                    let result = match &worker_session.log {
                        Some(log) => log.retitle(&title),
                        None => Err("nothing to rename yet".into()),
                    };
                    match result {
                        Ok(()) => {
                            let _ = ev_tx.send(Ev::Renamed(title.clone()));
                            let _ = ev_tx.send(Ev::Info(format!("renamed to {title:?}")));
                        }
                        Err(e) => {
                            let _ = ev_tx.send(Ev::Error(e));
                        }
                    }
                }
                Ok(Cmd::UseProvider {
                    name,
                    dialect,
                    base,
                    model,
                    key_env,
                }) => match crate::providers::Provider::parse(&dialect) {
                    Ok(provider) => {
                        worker_session.cfg.provider = provider;
                        worker_session.cfg.base_url = base;
                        worker_session.cfg.model = model;
                        worker_session.cfg.active_name = name.clone();
                        worker_session.cfg.key_env = if key_env.is_empty() {
                            None
                        } else {
                            Some(key_env)
                        };
                        worker_session.cfg.api_key.clear();
                        if let Err(e) = worker_session
                            .cfg
                            .resolve_key_env(crate::config::key_lookup())
                        {
                            let _ = ev_tx.send(Ev::Error(e));
                        }
                        let _ = ev_tx.send(Ev::Info(format!("provider: {name}")));
                    }
                    Err(e) => {
                        let _ = ev_tx.send(Ev::Error(e));
                    }
                },
                Ok(Cmd::Quit) | Err(_) => break,
            }
        }
        }
    });
    (cmd_tx, ev_rx, session_id, side_tx)
}

pub fn run(session: Session, cfg: Config, fresh: Fresh, missing_key: Option<String>) -> Result<Option<String>, String> {
    install_guards();
    MOUSE.store(cfg.mouse, Ordering::Relaxed);
    let _raw = RawMode::enter();
    if std::env::var_os("IMP_FORCE_PANIC").is_some() {
        panic!("forced panic for the terminal-guard test");
    }
    // Only a first run needs the guess; a saved theme or COLORFGBG answers it.
    let hinted = std::env::var("COLORFGBG")
        .ok()
        .and_then(|v| crate::theme::light_from_colorfgbg(&v))
        .is_some();
    let mut typed = Vec::new();
    if crate::theme::saved().is_none() && !hinted {
        let (light, keys) = query_light();
        crate::theme::set_light(light.unwrap_or(false));
        typed = keys;
    }
    let mut app = App::new(
        cfg,
        session.cancel.clone(),
        session.cols.clone(),
        session.tools.root.clone(),
        session.agent.name.clone(),
    );

    let sessions_dir = crate::config::dirs_state().join("imp").join("sessions");
    let mut session = session;
    session.steer = app.steer.clone();
    session.hold = app.hold.clone();
    app.worker = Some(spawn_worker(session, sessions_dir));
    app.side_tx = app.worker.as_ref().map(|w| w.3.clone());
    app.fresh = Some(fresh);
    if let Some(note) = crate::config::unknown_note(&app.cfg.unknown) {
        app.push(Role::Info, note);
    }
    if let Some(var) = missing_key {
        app.begin_onboard(var);
    }

    // Key reader.
    let (key_tx, key_rx) = channel::<Vec<u8>>();
    let key_tx_resize = key_tx.clone();
    // Keys typed during the background query come first.
    if !typed.is_empty() {
        let _ = key_tx.send(typed);
    }
    std::thread::spawn(move || read_keys(0, key_tx, &ATTACHED, &PARKED));

    wake_on_resize(key_tx_resize);

    let mut pending_bytes: Vec<u8> = Vec::new();
    let mut busy = Instant::now();

    app.render();
    // A command held the terminal: every row is repainted when it returns.
    let mut away = false;
    while !app.quit {
        let mut redraw = false;
        // While a command holds the terminal, wake often to see it return.
        let wait = if ATTACHED.load(Ordering::SeqCst) { Duration::from_millis(50) } else { app.loop_wait(busy.elapsed()) };
        match key_rx.recv_timeout(wait) {
            Ok(bytes) => {
                pending_bytes.extend(bytes);
                for key in decode(&mut pending_bytes) {
                    // The session in view can change with any key.
                    let Some(tx) = app.worker.as_ref().map(|w| w.0.clone()) else { break };
                    app.handle_key(key, &tx);
                }
                redraw = true;
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if app.expire_toast() {
                    redraw = true;
                }
                // Ten frames a second is enough for a spinner. Repainting faster
                // flickers under software terminal renderers.
                if app.spin_sessions() {
                    redraw = true;
                }
                if app.spinner_due() {
                    app.tick_spinner();
                    redraw = true;
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }

        if app.poll() {
            redraw = true;
        }
        if let Some(tx) = app.worker.as_ref().map(|w| w.0.clone()) {
            app.flush_chord(&tx);
        }
        app.sync_marks();
        if redraw {
            busy = Instant::now();
        }

        // A resize has to be noticed without repainting on a timer.
        let (cols, rows) = size();
        if app.resized(cols, rows) {
            app.dirty = true;
        }

        // Nothing is drawn over a command that holds the terminal.
        if ATTACHED.load(Ordering::SeqCst) {
            away = true;
            continue;
        }
        if std::mem::take(&mut away) {
            app.shown_size = (0, 0);
            app.dirty = true;
        }
        if app.wants_render(redraw) {
            app.render();
        }
    }

    let id = app
        .worker
        .as_ref()
        .and_then(|w| w.2.lock().ok().map(|slot| slot.clone()))
        .filter(|id| !id.is_empty());
    // Stop every worker and wait up to a second for them to end, so each
    // session drops and its background jobs stop before imp exits.
    let mut workers = vec![(&app.cancel, &app.worker)];
    workers.extend(app.panes.iter().flatten().map(|p| (&p.cancel, &p.worker)));
    for (cancel, worker) in &workers {
        cancel.store(true, Ordering::Relaxed);
        if let Some((tx, _, _, _)) = worker {
            let _ = tx.send(Cmd::Quit);
        }
    }
    let deadline = Instant::now() + Duration::from_secs(1);
    for (_, worker) in workers {
        if let Some((_, rx, _, _)) = worker {
            // Disconnected means the worker ended and dropped its session.
            while rx.recv_timeout(deadline.saturating_duration_since(Instant::now())).is_ok() {}
        }
    }
    Ok(id)
}

mod boxes;

#[cfg(test)]
mod tests;
