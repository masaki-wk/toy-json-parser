//! JSON parser.

fn main() -> anyhow::Result<()> {
    use clap::Parser as _;
    let args = app::Args::parse();
    app::run(args)
}

mod app {
    use anyhow::Result;
    use toy_json_parser::Value;

    /// JSON parser.
    #[derive(clap::Parser, Debug)]
    pub struct Args {
        /// JSON file
        #[arg(default_value = "-")]
        file: String,

        /// Indent width
        #[arg(short, long, default_value_t = 2)]
        indent: usize,

        /// Enable Compact output
        #[arg(short, long)]
        compact: bool,

        /// Enable Verbose output
        #[arg(short, long)]
        verbose: bool,
    }

    pub fn run(args: Args) -> Result<()> {
        use std::fs::File;
        use std::io::{self, BufReader, BufWriter, Read};
        use toy_json_parser::{BufReadCharsExt as _, Lexer, Parser};

        let reader: BufReader<Box<dyn Read>> = BufReader::new(if args.file == "-" {
            Box::new(io::stdin())
        } else {
            Box::new(File::open(args.file)?)
        });

        let lexer = Lexer::new(reader.chars());
        let mut parser = Parser::new(lexer);
        let value = parser.parse()?;
        let out = BufWriter::new(io::stdout().lock());
        if args.compact {
            parse_compact(out, value)
        } else {
            parse_normal(args.indent, args.verbose, out, value)
        }
    }

    fn parse_compact<W>(mut out: W, value: Value) -> Result<()>
    where
        W: std::io::Write,
    {
        writeln!(out, "{}", value)?;
        Ok(())
    }

    fn parse_normal<W>(indent: usize, verbose: bool, out: W, value: Value) -> Result<()>
    where
        W: std::io::Write,
    {
        use crate::pretty_printer::PrettyPrinter;
        PrettyPrinter::new(indent, verbose).print(out, &value)?;
        Ok(())
    }
}

mod pretty_printer {
    use toy_json_parser::{CodeSpan, Value, ValueKind};

    enum StackItemKind {
        Array,
        Object,
    }

    struct StackItem {
        kind: StackItemKind,
        len: usize,
        index: usize,
    }

    impl StackItem {
        pub fn new(kind: StackItemKind, len: usize, index: usize) -> Self {
            Self { kind, len, index }
        }
    }

    /// Pretty-printer for formatting a parsed JSON value.
    #[derive(Debug, Clone)]
    pub struct PrettyPrinter {
        indent_width: usize,
        verbose: bool,
    }

    impl PrettyPrinter {
        /// Creates a new `PrettyPrinter`.
        pub fn new(indent_width: usize, verbose: bool) -> Self {
            Self { indent_width, verbose }
        }

        /// Prints the given value.
        pub fn print<W>(&self, mut out: W, value: &Value) -> std::io::Result<()>
        where
            W: std::io::Write,
        {
            let mut stack = Vec::new();
            for (item, depth) in value.iter() {
                self.wipe_stack(&mut out, &mut stack, depth)?;
                if let Some(StackItem { kind: _, len: _, index }) = stack.last_mut() {
                    *index += 1;
                }
                let (body, suffix) = match item.kind() {
                    ValueKind::Array(v) => {
                        stack.push(StackItem::new(StackItemKind::Array, v.len(), 0));
                        ("[".to_string(), None)
                    }
                    ValueKind::Object(v) => {
                        stack.push(StackItem::new(StackItemKind::Object, v.len() * 2, 0));
                        ("{".to_string(), None)
                    }
                    ValueKind::Literal(l) => {
                        let suffix = match stack.last() {
                            Some(StackItem {
                                kind: StackItemKind::Array,
                                len,
                                index,
                            }) if index < len => Some(","),
                            Some(StackItem {
                                kind: StackItemKind::Object,
                                len,
                                index,
                            }) if index < len => Some(if index % 2 != 0 { ":" } else { "," }),
                            _ => None,
                        };
                        (l.to_string(), suffix)
                    }
                };
                self.print_item(&mut out, depth, &body, suffix, Some(item.span()))?;
            }
            self.wipe_stack(&mut out, &mut stack, 0)?;
            Ok(())
        }

        // Helper function of print(): wipes the given stack.
        fn wipe_stack<W>(&self, out: &mut W, stack: &mut Vec<StackItem>, target_depth: usize) -> std::io::Result<()>
        where
            W: std::io::Write,
        {
            while stack.len() > target_depth {
                let body = match stack.pop().unwrap().kind {
                    StackItemKind::Array => "]",
                    StackItemKind::Object => "}",
                };
                let suffix = match stack.last() {
                    Some(StackItem { kind: _, len, index }) if index < len => Some(","),
                    _ => None,
                };
                self.print_item(out, stack.len(), body, suffix, None)?;
            }
            Ok(())
        }

        // Helper function of print(): prints the given item.
        fn print_item<W>(&self, out: &mut W, depth: usize, body: &str, suffix: Option<&str>, span: Option<&CodeSpan>) -> std::io::Result<()>
        where
            W: std::io::Write,
        {
            let pad_width = self.indent_width * depth;
            let pad = " ".repeat(pad_width);
            let suffix = suffix.unwrap_or("");
            let span = match (span, self.verbose) {
                (Some(span), true) => format!(" {}", span),
                _ => "".to_string(),
            };
            writeln!(out, "{pad}{body}{suffix}{span}")
        }
    }
}

#[cfg(test)]
mod tests {
    use anyhow::{Result, ensure};
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    #[test]
    fn test() -> Result<()> {
        let input = String::from("[0, 1]");
        let mut child = Command::new("cargo").args(["run", "--example", "json-parse"]).stdin(Stdio::piped()).spawn()?;
        child.stdin.take().expect("failed to open stdin").write_all(input.as_bytes())?;
        let status = child.wait()?;
        ensure!(status.success());
        Ok(())
    }
}
