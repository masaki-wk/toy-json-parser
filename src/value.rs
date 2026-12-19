use std::fmt::{self, Display as _};

use crate::{CodeSpan, Literal};

/// Represents a kind of JSON value.
#[derive(Debug, PartialEq, Clone)]
pub enum ValueKind {
    /// A JSON array value containing zero or more JSON values.
    Array(Vec<Box<Value>>),

    /// A JSON object value containing zero or more name/value pairs.
    ///
    /// [`Parser`] stores pairs in the order in which they appear in the input.
    /// It does not check for duplicate names or change their order.
    ///
    /// Object member names are represented as `Box<Value>` so they participate in the value tree traversal.
    /// They remain JSON strings when created by [`Parser`].
    ///
    /// [`Parser`]: crate::Parser
    ///
    Object(Vec<(Box<Value>, Box<Value>)>),

    /// A JSON literal, such as a number, string, boolean, or `null`.
    Literal(Literal),
}

impl ValueKind {
    // Formats `ValueKind::Array`.
    fn format_array<'a, I>(f: &mut fmt::Formatter, len: usize, iter: I) -> fmt::Result
    where
        I: Iterator<Item = &'a Box<Value>>,
    {
        write!(f, "[")?;
        for (i, v) in iter.enumerate() {
            v.kind.format(f)?;
            if i + 1 < len {
                write!(f, ", ")?;
            }
        }
        write!(f, "]")
    }

    // Formats `ValueKind::Object`.
    fn format_object<'a, I>(f: &mut fmt::Formatter, len: usize, iter: I) -> fmt::Result
    where
        I: Iterator<Item = &'a (Box<Value>, Box<Value>)>,
    {
        write!(f, "{{")?;
        for (i, (k, v)) in iter.enumerate() {
            k.kind.format(f)?;
            write!(f, ": ")?;
            v.kind.format(f)?;
            if i + 1 < len {
                write!(f, ", ")?;
            }
        }
        write!(f, "}}")
    }

    // Formats `ValueKind::Literal`.
    fn format_literal(f: &mut fmt::Formatter, lit: &Literal) -> fmt::Result {
        lit.fmt(f)
    }

    // Formats `ValueKind`.
    fn format(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ValueKind::Array(vec) => Self::format_array(f, vec.len(), vec.iter()),
            ValueKind::Object(vec) => Self::format_object(f, vec.len(), vec.iter()),
            ValueKind::Literal(lit) => Self::format_literal(f, lit),
        }
    }
}

impl fmt::Display for ValueKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.format(f)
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

    /// Returns an iterator that traverses this value and its descendants in depth-first order.
    pub fn iter(&self) -> ValueTreeIter<'_> {
        ValueTreeIter::new(self)
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.kind.fmt(f)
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

/// An iterator that traverses a [`Value`] tree in depth-first order.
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

    fn take_item_value(&mut self, x: &'a Value) -> Option<(&'a Value, usize)> {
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
        Some((x, depth))
    }

    fn take_item(&mut self) -> Option<(&'a Value, usize)> {
        loop {
            match self.stack.pop()? {
                Frame::Value(x) => {
                    return self.take_item_value(x);
                }
                Frame::ArrayIter(vect, i) => {
                    if let Some(x) = vect.get(i) {
                        self.stack.push(Frame::ArrayIter(vect, i + 1));
                        return self.take_item_value(x);
                    }
                }
                Frame::ObjectIter(vect, i) => {
                    if let Some((k, v)) = vect.get(i / 2) {
                        self.stack.push(Frame::ObjectIter(vect, i + 1));
                        return self.take_item_value(if i % 2 == 0 { k } else { v });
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

    fn do_display_value_test(kind: ValueKind, expected: &str) {
        let start = CodeLocation::new(1, 1);
        let end = CodeLocation::new(start.line, start.column + expected.chars().count());
        let span = CodeSpan::new(start, end);
        let target = Value::new(kind, span);
        assert_eq!(&target.to_string(), expected);
    }

    #[test]
    fn new() {
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let kind = ValueKind::Literal(Literal::Null);
        let value = Value::new(kind.clone(), span.clone());
        assert_eq!(*value.kind(), kind);
        assert_eq!(*value.span(), span);
    }

    #[test]
    fn display_value_literal_null() {
        let expected = "null";
        let kind = ValueKind::Literal(Literal::Null);
        do_display_value_test(kind, expected)
    }

    #[test]
    fn display_value_array_empty() {
        let expected = "[]";
        let kind = ValueKind::Array(vec![]);
        do_display_value_test(kind, expected)
    }

    #[test]
    fn display_value_array_single_item() {
        let expected = "[null]";
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let item = Value::new(ValueKind::Literal(Literal::Null), span);
        let kind = ValueKind::Array(vec![Box::new(item)]);
        do_display_value_test(kind, expected)
    }

    #[test]
    fn display_value_array_multiple_item() {
        let expected = "[null, null]";
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let item = Value::new(ValueKind::Literal(Literal::Null), span);
        let kind = ValueKind::Array(vec![Box::new(item.clone()), Box::new(item)]);
        do_display_value_test(kind, expected)
    }

    #[test]
    fn display_value_object_empty() {
        let expected = "{}";
        let kind = ValueKind::Object(vec![]);
        do_display_value_test(kind, expected)
    }

    #[test]
    fn display_value_object_single_item() {
        let expected = r#"{"a": null}"#;
        let name_raw = "a".to_string();
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let name = Value::new(ValueKind::Literal(Literal::String(name_raw)), span.clone());
        let value = Value::new(ValueKind::Literal(Literal::Null), span.clone());
        let kind = ValueKind::Object(vec![(Box::new(name), Box::new(value))]);
        do_display_value_test(kind, expected)
    }

    #[test]
    fn display_value_object_multiple_item() {
        let expected = r#"{"a": null, "b": null}"#;
        let name0_raw = "a".to_string();
        let name1_raw = "b".to_string();
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let name0 = Value::new(ValueKind::Literal(Literal::String(name0_raw)), span.clone());
        let name1 = Value::new(ValueKind::Literal(Literal::String(name1_raw)), span.clone());
        let value = Value::new(ValueKind::Literal(Literal::Null), span.clone());
        let kind = ValueKind::Object(vec![(Box::new(name0), Box::new(value.clone())), (Box::new(name1), Box::new(value))]);
        do_display_value_test(kind, expected)
    }

    #[test]
    fn value_tree_iter_visits_values_in_depth_first_order() {
        // root = { "foo": [0, 1], "bar": "baz" }
        let loc = CodeLocation::new(1, 1);
        let span = CodeSpan::new(loc, loc);
        let number_zero = Value::new(ValueKind::Literal(Literal::Number("0".to_string())), span.clone());
        let number_one = Value::new(ValueKind::Literal(Literal::Number("1".to_string())), span.clone());
        let string_foo_raw = "foo".to_string();
        let string_bar_raw = "bar".to_string();
        let string_baz_raw = "baz".to_string();
        let string_foo_value = Value::new(ValueKind::Literal(Literal::String(string_foo_raw.clone())), span.clone());
        let string_bar_value = Value::new(ValueKind::Literal(Literal::String(string_bar_raw.clone())), span.clone());
        let string_baz_value = Value::new(ValueKind::Literal(Literal::String(string_baz_raw.clone())), span.clone());
        let array_zero_one = Value::new(ValueKind::Array(vec![Box::new(number_zero), Box::new(number_one)]), span.clone());
        let root = Value::new(
            ValueKind::Object(vec![
                (Box::new(string_foo_value), Box::new(array_zero_one)),
                (Box::new(string_bar_value), Box::new(string_baz_value)),
            ]),
            span.clone(),
        );

        #[derive(Debug, PartialEq)]
        enum Kind {
            Array,
            Object,
            Literal,
        }
        let kinds_actual = ValueTreeIter::new(&root)
            .map(|(value, _)| match value.kind() {
                ValueKind::Array(_) => Kind::Array,
                ValueKind::Object(_) => Kind::Object,
                ValueKind::Literal(_) => Kind::Literal,
            })
            .collect::<Vec<_>>();
        let kinds_expected = vec![
            Kind::Object,  // root
            Kind::Literal, // "foo"
            Kind::Array,   // [0, 1]
            Kind::Literal, // 0
            Kind::Literal, // 1
            Kind::Literal, // "bar"
            Kind::Literal, // "baz"
        ];
        assert_eq!(kinds_actual, kinds_expected);
    }
}
