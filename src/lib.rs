//! A toy JSON lexer and parser developed as a learning project on how to build
//! lexers and parsers.
//!
//! - [`Lexer`] tokenizes JSON source text into [`Token`]s.
//! - [`Parser`] consumes those tokens and builds a tree of [`Value`]s.
//!
//! Both [`Token`]s and [`Value`]s track their spans in the source text. Each span
//! contains a start location and an end location, and each location includes line
//! and column numbers.
//!
//! [`Lexer`] reports lexical errors, and [`Parser`] reports lexical or syntactic
//! errors. Errors include the location where lexing or parsing failed, making
//! problems easier to diagnose.
//!
//! # Examples
//!
//! The following example code uses [`Lexer`] to tokenize a JSON string into tokens
//! and prints their kinds and spans.
//!
//! ```rust
//! use toy_json_parser::Lexer;
//!
//! let input = r#"{
//!     "foo": null,
//!     "bar": [0, 1]
//! }"#;
//! let mut lexer = Lexer::new(input.chars());
//! for result in lexer {
//!     let token = result.unwrap();
//!     println!("{:?}: {}", token.kind(), token.span().start);
//! }
//! ```
//!
//! This outputs the following:
//!
//! ```text
//! Delimiter(LeftBrace): [Ln 1, Col 1]
//! Literal(String("foo")): [Ln 2, Col 5]
//! Delimiter(Colon): [Ln 2, Col 10]
//! Literal(Null): [Ln 2, Col 12]
//! Delimiter(Comma): [Ln 2, Col 16]
//! Literal(String("bar")): [Ln 3, Col 5]
//! Delimiter(Colon): [Ln 3, Col 10]
//! Delimiter(LeftBracket): [Ln 3, Col 12]
//! Literal(Number("0")): [Ln 3, Col 13]
//! Delimiter(Comma): [Ln 3, Col 14]
//! Literal(Number("1")): [Ln 3, Col 16]
//! Delimiter(RightBracket): [Ln 3, Col 17]
//! Delimiter(RightBrace): [Ln 4, Col 1]
//! ```
//!
//! The following example uses [`Lexer`] and [`Parser`] to parse a JSON string into
//! a value, traverses the value as a tree, and print each node.
//!
//! ```rust
//! use toy_json_parser::{Lexer, Parser, ValueKind};
//! # use toy_json_parser::ParseError;
//!
//! # fn test() -> Result<(), ParseError> {
//! let input = r#"{
//!     "foo": null,
//!     "bar": [0, 1]
//! }"#;
//! let lexer = Lexer::new(input.chars());
//! let mut parser = Parser::new(lexer);
//! let value = parser.parse()?;
//! for (item, depth) in value.iter() {
//!     let item_str = match item.kind() {
//!         ValueKind::Array(_) => "Array".to_string(),
//!         ValueKind::Object(_) => "Object".to_string(),
//!         ValueKind::Literal(lit) => lit.to_string(),
//!     };
//!     let spaces = " ".repeat(depth * 2);
//!     println!("{}{}: {}", spaces, item_str, item.span());
//! }
//! # Ok(())
//! # }
//! ```
//!
//! This outputs the following:
//!
//! ```text
//! Object: [Ln 1, Col 1 - Ln 4, Col 2]
//!   "foo": [Ln 2, Col 5-10]
//!   null: [Ln 2, Col 12-16]
//!   "bar": [Ln 3, Col 5-10]
//!   Array: [Ln 3, Col 12-18]
//!     0: [Ln 3, Col 13-14]
//!     1: [Ln 3, Col 16-17]
//! ```

#![warn(missing_docs)]
#![warn(rustdoc::missing_crate_level_docs)]

mod code_location;
pub use code_location::CodeLocation;

mod code_span;
pub use code_span::CodeSpan;

mod iterator_location_ext;
pub use iterator_location_ext::IteratorLocationExt;
pub use iterator_location_ext::LocatedIterator;

mod token;
pub use token::Delimiter;
pub use token::Literal;
pub use token::Token;
pub use token::TokenKind;

mod lexical_error;
pub use lexical_error::LexicalError;
pub use lexical_error::LexicalErrorKind;

mod lexer;
pub use lexer::Lexer;

mod value;
pub use value::Value;
pub use value::ValueKind;

mod parse_error;
pub use parse_error::ParseError;

mod parser;
pub use parser::Parser;

mod bufread_chars_ext;
pub use bufread_chars_ext::BufReadChars;
pub use bufread_chars_ext::BufReadCharsExt;
