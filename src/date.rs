use std::fmt;

/// The date of a specification. Some have only a year, or a year and a month.
///
/// Dates sort by year, month and day. One without a month comes before those
/// with a month in the same year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year:  u16,
    month: Option<u8>,
    day:   Option<u8>,
}

impl Date {
    pub(crate) const fn new(
        year: u16,
        month: Option<u8>,
        day: Option<u8>,
    ) -> Self {
        Self { year, month, day }
    }

    /// The year.
    #[must_use]
    pub const fn year(self) -> u16 { self.year }

    /// The month, from 1 to 12.
    #[must_use]
    pub const fn month(self) -> Option<u8> { self.month }

    /// The day of the month, from 1.
    #[must_use]
    pub const fn day(self) -> Option<u8> { self.day }
}

impl fmt::Display for Date {
    /// As in ISO 8601: `2012-12-11`, `2005-10` or `2024`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}", self.year)?;
        if let Some(month) = self.month {
            write!(f, "-{month:02}")?;
        }
        if let Some(day) = self.day {
            write!(f, "-{day:02}")?;
        }
        Ok(())
    }
}
