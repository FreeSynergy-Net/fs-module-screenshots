//! The values of the word: the call, the facts the OS part reports, the record, the closed refusals.
//!
//! Pattern: Value objects - plain data with no behaviour; the refusals are a closed enum.

/// Longest label, in characters (the label is the person's own text).
pub const MAX_LABEL_CHARS: usize = 120;
/// Longest wait for a program's window, in seconds.
pub const MAX_WAIT_SECONDS: u32 = 60;

/// The one take; a consent and a grab are bound to it and it is never reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TakeId(pub [u8; 16]);

/// Who calls the word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallerKind {
    /// A person.
    Person,
    /// An AI or bot seat: never allowed, neither to start nor to answer the ask.
    Ai,
}

/// What selects the window (the params only select; the facts come from the OS part).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selector {
    /// One window id as the OS names it.
    Window(u64),
    /// The window of one program, waited for up to `wait_seconds`.
    Program {
        /// The program name.
        name: String,
        /// How long to wait for the window.
        wait_seconds: u32,
    },
}

/// The call as the glue hands it over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// Who calls.
    pub caller: CallerKind,
    /// The canonical reference text of the actor (becomes `taker`).
    pub actor: String,
    /// The person's own label.
    pub label: String,
    /// The selection, or `None` when neither or both params were given (the glue cannot tell which, the plan names it).
    pub window: Option<u64>,
    /// The program param.
    pub program: Option<String>,
    /// The wait param.
    pub wait_seconds: Option<u32>,
    /// The moment from the host clock, in milliseconds.
    pub moment: i64,
    /// The take id the glue made.
    pub take: TakeId,
}

/// What the OS part knows about one window (never from the params).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowFacts {
    /// The window id as the OS names it.
    pub id: u64,
    /// The window title, shown in the ask only; never stored.
    pub title: String,
    /// The program that owns the window.
    pub program: String,
    /// Whether the window is one of our program windows.
    pub ours: bool,
    /// Whether the window is minimized.
    pub minimized: bool,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// What one grab answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grabbed {
    /// The facts read again after the pixels (id, size, covered state may have changed).
    pub after: WindowFacts,
    /// Whether the window was covered at any moment of the grab (a rectangle-only part reports it; an own-buffer part says false).
    pub covered: bool,
    /// The pixels, RGBA.
    pub rgba: Vec<u8>,
}

/// The reference of a stored picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PictureRef(pub String);

/// The record the word writes; no field for screen content beyond the picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    /// The person's label.
    pub label: String,
    /// The picture record.
    pub picture: PictureRef,
    /// The window id, from the OS facts.
    pub window: u64,
    /// The program, from the OS facts.
    pub program: String,
    /// Width from the OS facts.
    pub width: u32,
    /// Height from the OS facts.
    pub height: u32,
    /// The moment.
    pub moment: i64,
    /// The actor.
    pub taker: String,
}

/// Why a take wrote nothing; closed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// An AI or bot seat called.
    NotAPerson,
    /// Neither `window` nor `program` was given.
    NoSelector,
    /// Both `window` and `program` were given.
    BothSelectors,
    /// The label is empty or longer than the bound.
    BadLabel,
    /// The wait is longer than the bound, or given with a window id.
    BadWait,
    /// The OS knows no such window (or none appeared).
    UnknownWindow,
    /// The window is not one of ours; foreign windows belong to `take.screen`.
    NotOurWindow,
    /// The window is minimized.
    Minimized,
    /// The window has no area (width or height is 0); an empty picture is never stored.
    EmptyWindow,
    /// The window is larger than the cap; no pixel was allocated.
    TooBig,
    /// The family has no screen way.
    NoScreenWay,
    /// The person said no (or the flow was not answered by a person); nothing was captured.
    ConsentRefused,
    /// The window changed between the consent and the grab (another id, covered, or another size).
    WindowChanged,
    /// The picture could not be stored; no record was written.
    PictureFailed,
    /// The grabbed buffer is not exactly width x height x 4 bytes; nothing was stored.
    BadPixels,
    /// The record could not be written; the picture went to the trash.
    RecordFailed,
    /// The record could not be written and the picture could NOT be trashed: it is an orphan the person's host must clean up (named, never silent).
    RecordFailedPictureOrphaned(PictureRef),
}
