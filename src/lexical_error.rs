use std::fmt;

use crate::CodeLocation;

/// Represents a kind of lexical error by [`Lexer`].
///
/// [`Lexer`]: crate::Lexer
///
#[derive(Debug, PartialEq, Clone)]
pub enum LexicalErrorKind {
    /// An unexpected character.
    UnexpectedChar,

    /// An unquoted string.
    UnquotedString,

    /// The string is not terminated by a closing `"`.
    UnterminatedString,

    /// The number contains a leading zero before integer component digits.
    NumberContainsLeadingZero,

    /// The number is missing integer digits.
    NumberMissingIntegerDigits,

    /// The number contains a decimal point but no fraction digits.
    NumberMissingFractionDigits,

    /// The number contains an exponent indicator but no exponent digits.
    NumberMissingExponentDigits,

    /// The string contains an unescaped control character.
    StringContainsUnescapedControlChar,

    /// The string contains an invalid escape sequence.
    StringContainsInvalidEscapeSequence,

    /// The string contains a `\u` escape that is not followed by four hexadecimal digits.
    StringContainsInvalidUnicodeEscape,
}

/// Represents a lexical error by [`Lexer`].
///
/// [`Lexer`]: crate::Lexer
///
#[derive(Debug, PartialEq, Clone)]
pub struct LexicalError {
    /// The kind of the error.
    pub kind: LexicalErrorKind,

    /// The substring of the JSON source text related to the error, stored as-is.
    pub string: String,

    /// The starting location of the error.
    pub location: CodeLocation,
}

impl LexicalError {
    /// Creates a new [`LexicalError`].
    pub const fn new(kind: LexicalErrorKind, string: String, location: CodeLocation) -> Self {
        Self { kind, string, location }
    }
}

impl fmt::Display for LexicalError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for LexicalError {}
