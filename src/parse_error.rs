use std::fmt;

use crate::{CodeLocation, Delimiter, LexicalErrorKind, Literal};

/// Represents a parse error by [`Parser`].
///
/// [`Parser`]: crate::Parser
///
#[derive(Debug, PartialEq, Clone)]
pub enum ParseError {
    /// A lexical error occurred at [`CodeLocation`].
    LexicalError(LexicalErrorKind, String, CodeLocation),

    /// The input was empty.
    EmptyInput,

    /// An unexpected trailing token at [`CodeLocation`] after the end of the JSON input.
    TrailingToken(CodeLocation),

    /// An unexpected delimiter encountered at [`CodeLocation`].
    UnexpectedDelimiter(Delimiter, CodeLocation),

    /// An array is missing its closing `]`.
    #[allow(missing_docs)]
    UnclosedArray { array_start: CodeLocation, error_at: CodeLocation },

    /// An object is missing its closing `}`.
    #[allow(missing_docs)]
    UnclosedObject { object_start: CodeLocation, error_at: CodeLocation },

    /// An array is missing `,` separator between array elements.
    #[allow(missing_docs)]
    ArrayMissingSeparator { array_start: CodeLocation, error_at: CodeLocation },

    /// An array contains a trailing comma after the last item.
    #[allow(missing_docs)]
    ArrayContainsTrailingComma { array_start: CodeLocation, error_at: CodeLocation },

    /// An object is missing `,` separator between object members.
    #[allow(missing_docs)]
    ObjectMissingSeparator { object_start: CodeLocation, error_at: CodeLocation },

    /// An object contains a trailing comma after the last item.
    #[allow(missing_docs)]
    ObjectContainsTrailingComma { object_start: CodeLocation, error_at: CodeLocation },

    /// An object member name is not a string.
    /// This variant contains the offending literal and its location.
    ObjectMemberNameNotString(Literal, CodeLocation),

    /// An object member is missing `:` separator after the member name.
    #[allow(missing_docs)]
    ObjectMemberMissingSeparator { member_start: CodeLocation, error_at: CodeLocation },

    /// An object member is missing value after `:` separator.
    #[allow(missing_docs)]
    ObjectMemberMissingValue { member_start: CodeLocation, error_at: CodeLocation },

    /// Maximum nesting depth exceeded at [`CodeLocation`].
    ///
    /// The maximum nesting depth of the [`Parser`] instance is set by [`new()`] or [`with_max_depth()`].
    /// The definition of nesting depth in [`Parser`] is:
    ///
    /// - The root value is depth 0.
    /// - Each nested array/object increments the depth.
    ///
    /// [`Parser`]: crate::Parser
    /// [`new()`]: crate::Parser::new
    /// [`with_max_depth()`]: crate::Parser::with_max_depth
    ///
    NestingDepthExceeded(CodeLocation),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ParseError {}
