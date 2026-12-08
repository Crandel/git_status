use crate::common::{Chars, OutputFormatter, ShellFormatter, Wrapper};
use crate::extractor::Extractor;

pub struct EmptyFormatter {
    pub shell: ShellFormatter,
}

impl EmptyFormatter {
    pub fn new(chars: Chars) -> EmptyFormatter {
        let shell = ShellFormatter {
            branch: Wrapper {
                start: String::new(),
                end: String::new(),
            },
            ahead: Wrapper {
                start: String::from("{>"),
                end: String::from("}"),
            },
            behind: Wrapper {
                start: String::from("{<"),
                end: String::from("}"),
            },
            unmerged: Wrapper {
                start: String::new(),
                end: String::new(),
            },
            untracked: Wrapper {
                start: String::new(),
                end: String::new(),
            },
            unstaged: Wrapper {
                start: String::new(),
                end: String::new(),
            },
            staged: Wrapper {
                start: String::new(),
                end: String::new(),
            },
            chars,
        };
        EmptyFormatter { shell }
    }
}

impl OutputFormatter for EmptyFormatter {
    fn get_output(&self, extractor: &Extractor) -> String {
        self.shell.format_output(extractor)
    }
}
