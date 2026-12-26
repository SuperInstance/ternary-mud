/// Why a request was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MudError {
    /// No room with this index.
    NoSuchRoom(usize),
    /// More rooms than the operation supports.
    TooManyRooms(usize),
    /// One value per room is needed.
    LengthMismatch { expected: usize, got: usize },
    /// A value is not finite, negative where it may not be, contradictory, or
    /// there is nothing to measure.
    InvalidValue,
    /// This room is in a group with no fixed value, so it has no answer.
    NoBoundary(usize),
    /// The adjacency matrix does not match the room list.
    Malformed,
}

impl std::fmt::Display for MudError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoSuchRoom(i) => write!(f, "no room {i}"),
            Self::TooManyRooms(n) => write!(f, "{n} rooms is too many"),
            Self::LengthMismatch { expected, got } => {
                write!(f, "expected {expected} values, got {got}")
            }
            Self::InvalidValue => write!(f, "value cannot be used"),
            Self::NoBoundary(i) => write!(f, "room {i} has no path to a fixed value"),
            Self::Malformed => write!(f, "adjacency does not match the rooms"),
        }
    }
}

impl std::error::Error for MudError {}
