//! JSON parser.

fn main() -> anyhow::Result<()> {
    use clap::Parser as _;
    let args = app::Args::parse();
    app::run(args)
}

mod app {
    use anyhow::Result;
    use clap::Parser;

    /// JSON parser.
    #[derive(Parser, Debug)]
    pub struct Args {
        /// JSON file
        #[arg(default_value = "-")]
        file: String,

        /// Indent width
        #[arg(short, long, default_value_t = 2)]
        indent: usize,

        /// Enable Verbose output
        #[arg(short, long)]
        verbose: bool,
    }

    pub fn run(args: Args) -> Result<()> {
        use crate::pretty_print::ValuePrinter;
        use std::fs::File;
        use std::io::{self, BufReader, Read};
        use toy_json_parser::{BufReadCharsExt as _, Lexer, Parser};

        let reader: BufReader<Box<dyn Read>> = BufReader::new(if args.file == "-" {
            Box::new(io::stdin())
        } else {
            Box::new(File::open(args.file)?)
        });

        let lexer = Lexer::new(reader.chars());
        let mut parser = Parser::new(lexer);
        let value = parser.parse()?;
        ValuePrinter::new(args.indent, args.verbose).print(&value);
        Ok(())
    }
}

mod pretty_print {
    use toy_json_parser::{CodeSpan, Value, ValueKind};

    enum ValuePrinterStackItemKind {
        Array,
        Object,
    }

    struct ValuePrinterStackItem {
        kind: ValuePrinterStackItemKind,
        len: usize,
        index: usize,
    }

    impl ValuePrinterStackItem {
        pub fn new(kind: ValuePrinterStackItemKind, len: usize, index: usize) -> Self {
            Self { kind, len, index }
        }
    }

    pub struct ValuePrinter {
        indent_width: usize,
        verbose: bool,
    }

    impl ValuePrinter {
        pub fn new(indent_width: usize, verbose: bool) -> Self {
            Self { indent_width, verbose }
        }

        pub fn print(&self, value: &Value) {
            let mut stack = Vec::new();
            for (item, depth) in value.iter() {
                self.wipe_stack(&mut stack, depth);
                if let Some(ValuePrinterStackItem { kind: _, len: _, index }) = stack.last_mut() {
                    *index += 1;
                }
                let (body, suffix) = match item.kind() {
                    ValueKind::Array(v) => {
                        stack.push(ValuePrinterStackItem::new(ValuePrinterStackItemKind::Array, v.len(), 0));
                        ("[".to_string(), None)
                    }
                    ValueKind::Object(v) => {
                        stack.push(ValuePrinterStackItem::new(ValuePrinterStackItemKind::Object, v.len() * 2, 0));
                        ("{".to_string(), None)
                    }
                    ValueKind::Literal(l) => {
                        let suffix = match stack.last() {
                            Some(ValuePrinterStackItem {
                                kind: ValuePrinterStackItemKind::Array,
                                len,
                                index,
                            }) if index < len => Some(","),
                            Some(ValuePrinterStackItem {
                                kind: ValuePrinterStackItemKind::Object,
                                len,
                                index,
                            }) if index < len => Some(if index % 2 != 0 { ":" } else { "," }),
                            _ => None,
                        };
                        (l.to_string(), suffix)
                    }
                };
                self.print_item(depth, &body, suffix, Some(item.span()));
            }
            self.wipe_stack(&mut stack, 0);
        }

        fn wipe_stack(&self, stack: &mut Vec<ValuePrinterStackItem>, target_depth: usize) {
            while stack.len() > target_depth {
                let body = match stack.pop().unwrap().kind {
                    ValuePrinterStackItemKind::Array => "]",
                    ValuePrinterStackItemKind::Object => "}",
                };
                let suffix = match stack.last() {
                    Some(ValuePrinterStackItem { kind: _, len, index }) if index < len => Some(","),
                    _ => None,
                };
                self.print_item(stack.len(), body, suffix, None);
            }
        }

        fn print_item(&self, depth: usize, body: &str, suffix: Option<&str>, span: Option<&CodeSpan>) {
            let pad_width = self.indent_width * depth;
            let pad = " ".repeat(pad_width);
            let suffix = suffix.unwrap_or("");
            let span = match (span, self.verbose) {
                (Some(span), true) => format!(" {}", span),
                _ => "".to_string(),
            };
            println!("{pad}{body}{suffix}{span}");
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
        child.stdin.as_mut().unwrap().write_all(input.as_bytes())?;
        let status = child.wait()?;
        ensure!(status.success());
        Ok(())
    }
}
