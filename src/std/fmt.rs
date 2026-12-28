pub trait Write {
    fn write_str(&mut self, s: &str) -> Result<(), FmtError>;

    fn write_char(&mut self, c: char) -> Result<(), FmtError> {
        self.write_str(&c.to_string())
    }

    fn write_fmt(&mut self, args: Arguments<'_>) -> Result<(), FmtError> {
        deliver(args, |s: &str, one: bool| if one { self.write_char(first(s)) } else { self.write_str(s) })
    }
}

impl Write for String {
    fn write_str(&mut self, s: &str) -> Result<(), FmtError> {
        self.push_str(s);
        Ok(())
    }
}

impl Write for Formatter {
    fn write_str(&mut self, s: &str) -> Result<(), FmtError> {
        print(self, s)
    }
}

#[rb("$1.write_str($2)")]
fn print(f: &mut Formatter, s: &str) -> Result<(), FmtError>;

pub fn write(out: &mut dyn Write, args: Arguments<'_>) -> Result<(), FmtError> {
    deliver(args, |s: &str, one: bool| if one { out.write_char(first(s)) } else { out.write_str(s) })
}

#[rb("$1.to_sym")]
fn first(s: &str) -> char;

// Calls back with each piece of text, until one is refused. The flag is for what std hands over as
// a char.
#[rb("$1.deliver")]
fn deliver<F: Fn(&str, bool) -> Result<(), FmtError>>(args: Arguments<'_>, f: F) -> Result<(), FmtError>;
