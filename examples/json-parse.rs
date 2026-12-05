//! JSON parser.

fn main() -> anyhow::Result<()> {
    use clap::Parser as _;
    let args = app::Args::parse();
    app::run(args)
}

mod app {
    use anyhow::Result;
    use clap::Parser;
    use toy_json_parser::{Value, ValueKind};

    /// JSON parser.
    #[derive(Parser, Debug)]
    pub struct Args {
        /// JSON file
        #[arg(default_value = "-")]
        file: String,

        /// Indent width
        #[arg(short, long, default_value_t = 2)]
        indent: usize,
    }

    pub fn run(args: Args) -> Result<()> {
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
        ValuePrinter::new(args.indent).print(&value);
        Ok(())
    }

    struct ValuePrinter {
        indent_width: usize,
    }

    impl ValuePrinter {
        pub fn new(indent_width: usize) -> Self {
            Self { indent_width }
        }

        pub fn print(&self, value: &Value) {
            let mut stack = Vec::new();
            for (item, depth) in value.iter() {
                self.wipe_stack(&mut stack, depth);
                let s = match item.kind() {
                    ValueKind::Array(_) => {
                        stack.push(item);
                        "["
                    }
                    ValueKind::Object(_) => {
                        stack.push(item);
                        "{"
                    }
                    ValueKind::Literal(l) => &l.to_string(),
                };
                self.print_string(depth, s);
            }
            self.wipe_stack(&mut stack, 0);
        }

        fn wipe_stack(&self, stack: &mut Vec<&Value>, target_depth: usize) {
            while stack.len() > target_depth {
                let s = match stack.pop().unwrap().kind() {
                    ValueKind::Array(_) => "]",
                    _ /* ValueKind::Object(_) */ => "}",
                };
                self.print_string(stack.len(), s);
            }
        }

        fn print_string(&self, depth: usize, s: &str) {
            let pad_width = self.indent_width * depth;
            let pad = " ".repeat(pad_width);
            println!("{pad}{s}");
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
