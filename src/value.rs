use std::fmt::{self, Display};

use crate::{CodeSpan, Literal};

/// Represents a kind of JSON value.
#[derive(Debug, PartialEq, Clone)]
pub enum ValueKind {
    /// A JSON array value containing zero or more JSON values.
    Array(Vec<Box<Value>>),

    /// A JSON object value containing zero or more name-value pairs.
    ///
    /// [`Parser`] stores pairs in the order in which they appear in the input.
    /// It does not check for duplicate names or change their order.
    ///
    /// Each name is always a string in JSON, but is represented as `Box<Value>` here for consistency and extensibility
    /// (e.g., to allow uniform handling of values and potential future extensions).
    ///
    /// [`Parser`]: crate::Parser
    ///
    Object(Vec<(Box<Value>, Box<Value>)>),

    /// A JSON value represented by a literal, such as a number, string, boolean, or `null`.
    Literal(Literal),
}

impl ValueKind {
    /// Displays [`ValueKind`] via returning the helper struct [`ValueDisplay`].
    pub const fn display(&self, indent_width: usize) -> ValueDisplay<'_> {
        ValueDisplay::new(ValueDisplayMode::PrettyPrint(indent_width), self)
    }
}

impl fmt::Display for ValueKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let disp = ValueDisplay::new(ValueDisplayMode::ToString, self);
        disp.fmt(f)
    }
}

/// Represents a JSON value.
#[derive(Debug, PartialEq, Clone)]
pub struct Value {
    /// The kind of the value.
    kind: ValueKind,

    /// The span of the value in the JSON source text.
    span: CodeSpan,
}

impl Value {
    /// Creates a new [`Value`].
    pub const fn new(kind: ValueKind, span: CodeSpan) -> Self {
        Self { kind, span }
    }

    /// Returns the kind of the value.
    pub const fn kind(&self) -> &ValueKind {
        &self.kind
    }

    /// Returns the span of the value.
    pub const fn span(&self) -> &CodeSpan {
        &self.span
    }

    /// Displays [`Value`] via returning the helper struct `ValueDisplay`.
    pub const fn display(&self, indent_width: usize) -> ValueDisplay<'_> {
        ValueDisplay::new(ValueDisplayMode::PrettyPrint(indent_width), &self.kind)
    }

    /// Returns the iterator over the value as a tree.
    pub fn iter(&self) -> ValueTreeIter<'_> {
        ValueTreeIter::new(self)
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let disp = ValueDisplay::new(ValueDisplayMode::ToString, &self.kind);
        disp.fmt(f)
    }
}

// Helper enum for `ValueDisplay`
#[derive(Debug, Clone)]
enum ValueDisplayMode {
    ToString,
    PrettyPrint(usize),
}

/// Helper struct for printing [`Value`].
pub struct ValueDisplay<'a> {
    mode: ValueDisplayMode,
    kind: &'a ValueKind,
}

impl ValueDisplayMode {
    // Displays a header of `ValueKind::Array` or `ValueKind::Object`.
    fn disp_header(&self, f: &mut fmt::Formatter, ch: char, is_empty: bool) -> fmt::Result {
        write!(f, "{ch}")?;
        if matches!(self, Self::PrettyPrint(_)) && !is_empty {
            writeln!(f)?;
        }
        Ok(())
    }

    // Displays indent.
    fn disp_indent(&self, f: &mut fmt::Formatter, depth: usize) -> fmt::Result {
        if let Self::PrettyPrint(indent_width) = self {
            let pad_width = indent_width * depth;
            let pad = " ".repeat(pad_width);
            write!(f, "{pad}")
        } else {
            Ok(())
        }
    }

    // Displays suffix of an item of `ValueKind::Array` or `ValueKind::Object`.
    fn disp_item_suffix(&self, f: &mut fmt::Formatter, is_last_item: bool) -> fmt::Result {
        match self {
            Self::ToString => {
                if !is_last_item {
                    write!(f, ", ")?;
                }
            }
            Self::PrettyPrint(_) => {
                if !is_last_item {
                    writeln!(f, ",")?;
                } else {
                    writeln!(f)?;
                }
            }
        }
        Ok(())
    }

    // Displays a footer of `ValueKind::Array` or `ValueKind::Object`.
    fn disp_footer(&self, f: &mut fmt::Formatter, depth: usize, ch: char, is_empty: bool) -> fmt::Result {
        if !is_empty {
            self.disp_indent(f, depth)?;
        }
        write!(f, "{ch}")
    }

    // Displays `ValueKind::Array`.
    fn disp_array<'a, I>(&self, f: &mut fmt::Formatter, depth: usize, len: usize, iter: I) -> fmt::Result
    where
        I: Iterator<Item = &'a Box<Value>>,
    {
        self.disp_header(f, '[', len == 0)?;
        for (i, v) in iter.enumerate() {
            self.disp_indent(f, depth + 1)?;
            self.disp(f, depth + 1, &v.kind)?;
            self.disp_item_suffix(f, i + 1 == len)?;
        }
        self.disp_footer(f, depth, ']', len == 0)
    }

    // Displays `ValueKind::Object`.
    fn disp_object<'a, I>(&self, f: &mut fmt::Formatter, depth: usize, len: usize, iter: I) -> fmt::Result
    where
        I: Iterator<Item = &'a (Box<Value>, Box<Value>)>,
    {
        self.disp_header(f, '{', len == 0)?;
        for (i, (k, v)) in iter.enumerate() {
            self.disp_indent(f, depth + 1)?;
            self.disp(f, depth + 1, &k.kind)?;
            write!(f, ": ")?;
            self.disp(f, depth + 1, &v.kind)?;
            self.disp_item_suffix(f, i + 1 == len)?;
        }
        self.disp_footer(f, depth, '}', len == 0)
    }

    // Displays `ValueKind::Literal`.
    fn disp_literal(&self, f: &mut fmt::Formatter, lit: &Literal) -> fmt::Result {
        lit.fmt(f)
    }

    // Displays `ValueKind`.
    fn disp(&self, f: &mut fmt::Formatter, depth: usize, kind: &ValueKind) -> fmt::Result {
        match kind {
            ValueKind::Array(vec) => self.disp_array(f, depth, vec.len(), vec.iter()),
            ValueKind::Object(vec) => self.disp_object(f, depth, vec.len(), vec.iter()),
            ValueKind::Literal(lit) => self.disp_literal(f, lit),
        }
    }
}

impl<'a> ValueDisplay<'a> {
    // Creates a new `ValueDisplay`.
    const fn new(mode: ValueDisplayMode, kind: &'a ValueKind) -> Self {
        Self { mode, kind }
    }
}

impl<'a> fmt::Display for ValueDisplay<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.mode.disp(f, 0, self.kind)
    }
}

#[derive(Debug, Clone)]
enum Frame<'a> {
    Value(&'a Value),
    #[allow(clippy::vec_box)]
    ArrayIter(&'a Vec<Box<Value>>, usize),
    #[allow(clippy::vec_box)]
    ObjectIter(&'a Vec<(Box<Value>, Box<Value>)>, usize),
}

#[derive(Debug, Clone)]
pub struct ValueTreeIter<'a> {
    stack: Vec<Frame<'a>>,
}

impl<'a> ValueTreeIter<'a> {
    /// Creates a new [`ValueTreeIter`].
    pub fn new(target: &'a Value) -> Self {
        Self {
            stack: vec![Frame::Value(target)],
        }
    }

    fn take_item(&mut self) -> Option<(&'a Value, usize)> {
        loop {
            match self.stack.pop()? {
                Frame::Value(x) => {
                    let depth = self.stack.len();
                    match &x.kind {
                        ValueKind::Array(v) if !v.is_empty() => {
                            self.stack.push(Frame::ArrayIter(v, 0));
                        }
                        ValueKind::Object(v) if !v.is_empty() => {
                            self.stack.push(Frame::ObjectIter(v, 0));
                        }
                        ValueKind::Array(_) | ValueKind::Object(_) | ValueKind::Literal(_) => {}
                    }
                    return Some((x, depth));
                }
                Frame::ArrayIter(vect, i) => {
                    if let Some(x) = vect.get(i) {
                        self.stack.push(Frame::ArrayIter(vect, i + 1));
                        self.stack.push(Frame::Value(x));
                    }
                }
                Frame::ObjectIter(vect, i) => {
                    if let Some((k, v)) = vect.get(i / 2) {
                        self.stack.push(Frame::ObjectIter(vect, i + 1));
                        self.stack.push(Frame::Value(if i % 2 == 0 { k } else { v }));
                    }
                }
            }
        }
    }
}

impl<'a> Iterator for ValueTreeIter<'a> {
    type Item = (&'a Value, usize);

    fn next(&mut self) -> Option<Self::Item> {
        self.take_item()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CodeLocation;

    fn do_display_value_test(kind: ValueKind, expected_tostring: &str, expected_prettyprint: &str) {
        let start = CodeLocation::new(1, 1);
        let end = CodeLocation::new(start.line, start.column + expected_tostring.chars().count());
        let span = CodeSpan::new(start, end);
        let target = Value::new(kind, span);
        assert_eq!(&target.to_string(), expected_tostring);
        assert_eq!(&format!("{}", target.display(1)), expected_prettyprint);
    }

    #[test]
    fn new() {
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let kind = ValueKind::Literal(Literal::Null);
        let value = Value::new(kind.clone(), span);
        assert_eq!(*value.kind(), kind);
        assert_eq!(*value.span(), span);
    }

    #[test]
    fn display_value_literal_null() {
        let expected = "null";
        let kind = ValueKind::Literal(Literal::Null);
        do_display_value_test(kind, expected, expected)
    }

    #[test]
    fn display_value_array_empty() {
        let expected = "[]";
        let kind = ValueKind::Array(vec![]);
        do_display_value_test(kind, expected, expected)
    }

    #[test]
    fn display_value_array_single_item() {
        let expected_tostring = "[null]";
        let expected_prettyprint = concat!("[\n", " null\n", "]");
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let item = Value::new(ValueKind::Literal(Literal::Null), span);
        let kind = ValueKind::Array(vec![Box::new(item)]);
        do_display_value_test(kind, expected_tostring, expected_prettyprint)
    }

    #[test]
    fn display_value_array_multiple_item() {
        let expected_tostring = "[null, null]";
        let expected_prettyprint = concat!("[\n", " null,\n", " null\n", "]");
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let item = Value::new(ValueKind::Literal(Literal::Null), span);
        let kind = ValueKind::Array(vec![Box::new(item.clone()), Box::new(item)]);
        do_display_value_test(kind, expected_tostring, expected_prettyprint)
    }

    #[test]
    fn display_value_object_empty() {
        let expected = "{}";
        let kind = ValueKind::Object(vec![]);
        do_display_value_test(kind, expected, expected)
    }

    #[test]
    fn display_value_object_single_item() {
        let expected_tostring = r#"{"a": null}"#;
        let expected_prettyprint = concat!("{\n", " \"a\": null\n", "}");
        let name_raw = "a".to_string();
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let name = Value::new(ValueKind::Literal(Literal::String(name_raw)), span);
        let value = Value::new(ValueKind::Literal(Literal::Null), span);
        let kind = ValueKind::Object(vec![(Box::new(name), Box::new(value))]);
        do_display_value_test(kind, expected_tostring, expected_prettyprint)
    }

    #[test]
    fn display_value_object_multiple_item() {
        let expected_tostring = r#"{"a": null, "b": null}"#;
        let expected_prettyprint = concat!("{\n", " \"a\": null,\n", " \"b\": null\n", "}");
        let name0_raw = "a".to_string();
        let name1_raw = "b".to_string();
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let name0 = Value::new(ValueKind::Literal(Literal::String(name0_raw)), span);
        let name1 = Value::new(ValueKind::Literal(Literal::String(name1_raw)), span);
        let value = Value::new(ValueKind::Literal(Literal::Null), span);
        let kind = ValueKind::Object(vec![(Box::new(name0), Box::new(value.clone())), (Box::new(name1), Box::new(value))]);
        do_display_value_test(kind, expected_tostring, expected_prettyprint)
    }

    #[test]
    fn value_tree_iter_visits_values_in_depth_first_order() {
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let number_zero = Value::new(ValueKind::Literal(Literal::Number("0".to_string())), span);
        let number_one = Value::new(ValueKind::Literal(Literal::Number("1".to_string())), span);
        let string_foo_raw = "foo".to_string();
        let string_bar_raw = "bar".to_string();
        let string_baz_raw = "baz".to_string();
        let string_foo_value = Value::new(ValueKind::Literal(Literal::String(string_foo_raw.clone())), span);
        let string_bar_value = Value::new(ValueKind::Literal(Literal::String(string_bar_raw.clone())), span);
        let string_baz_value = Value::new(ValueKind::Literal(Literal::String(string_baz_raw.clone())), span);
        let array_zero_one = Value::new(ValueKind::Array(vec![Box::new(number_zero), Box::new(number_one)]), span);
        let object = Value::new(
            ValueKind::Object(vec![
                (Box::new(string_foo_value), Box::new(array_zero_one)),
                (Box::new(string_bar_value), Box::new(string_baz_value)),
            ]),
            span,
        );

        let values = ValueTreeIter::new(&object).map(|(value, _)| value.to_string()).collect::<Vec<_>>();

        assert_eq!(
            values,
            vec![r#"{"foo": [0, 1], "bar": "baz"}"#, r#""foo""#, "[0, 1]", "0", "1", r#""bar""#, r#""baz""#],
        );
    }
}
