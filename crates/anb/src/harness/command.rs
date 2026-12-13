//! The words of a shell command and the paths it may name, read from its
//! text alone: nothing is expanded and nothing runs.

use std::iter::Peekable;
use std::str::Chars;

/// The quoting rules of the shell a command is written for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    /// sh, bash and zsh.
    Posix,
    PowerShell,
}

/// The characters that end a word outside quotes without being part of
/// any word: the shells' separators of commands, pipes, subshells and
/// redirections.
const OPERATORS: [char; 7] = [';', '&', '|', '(', ')', '<', '>'];

/// Each word of `command` and, for a word with an `=`, the text after
/// the first one, in the order they appear and each once.
pub(crate) fn paths(command: &str, shell: Shell) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for word in words(command, shell) {
        let value = word.split_once('=').map(|(_, value)| value.to_owned());
        for path in std::iter::once(word).chain(value) {
            if !path.is_empty() && !paths.contains(&path) {
                paths.push(path);
            }
        }
    }
    paths
}

/// The words of `command` with their quotes and escapes removed. A
/// PowerShell word reads a backslash as the separator of directories, as
/// PowerShell's own commands do on every system.
pub(crate) fn words(command: &str, shell: Shell) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut chars = command.chars().peekable();
    while let Some(character) = chars.next() {
        match character {
            '\\' if shell == Shell::Posix => {
                // A backslash before a newline continues the line.
                if let Some(next) = chars.next().filter(|next| *next != '\n') {
                    word.push(next);
                }
            }
            '`' if shell == Shell::PowerShell => word.extend(chars.next()),
            '\'' => single_quoted(&mut chars, shell, &mut word),
            '"' => double_quoted(&mut chars, shell, &mut word),
            character if character.is_whitespace() || OPERATORS.contains(&character) => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            }
            character => word.push(character),
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    if shell == Shell::PowerShell {
        for word in &mut words {
            *word = word.replace('\\', "/");
        }
    }
    words
}

/// Adds to `word` the text up to the single quote that closes the one
/// just read. In PowerShell two single quotes inside are one.
fn single_quoted(chars: &mut Peekable<Chars>, shell: Shell, word: &mut String) {
    while let Some(character) = chars.next() {
        if character != '\'' {
            word.push(character);
        } else if shell == Shell::PowerShell && chars.next_if_eq(&'\'').is_some() {
            word.push('\'');
        } else {
            return;
        }
    }
}

/// Adds to `word` the text up to the double quote that closes the one
/// just read. A POSIX backslash there escapes only `$`, a backtick, `"`,
/// a backslash and a newline, and stays before any other character; a
/// PowerShell backtick escapes any.
fn double_quoted(chars: &mut Peekable<Chars>, shell: Shell, word: &mut String) {
    while let Some(character) = chars.next() {
        match (character, shell) {
            ('"', _) => return,
            ('\\', Shell::Posix) => match chars.next() {
                Some('\n') | None => {}
                Some(next @ ('$' | '`' | '"' | '\\')) => word.push(next),
                Some(next) => {
                    word.push('\\');
                    word.push(next);
                }
            },
            ('`', Shell::PowerShell) => word.extend(chars.next()),
            (character, _) => word.push(character),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Shell, paths};

    fn posix(command: &str) -> Vec<String> {
        paths(command, Shell::Posix)
    }

    fn powershell(command: &str) -> Vec<String> {
        paths(command, Shell::PowerShell)
    }

    #[test]
    fn words_are_separated_by_blanks() {
        assert_eq!(
            posix("grep -n  x\tsrc/a.rs"),
            ["grep", "-n", "x", "src/a.rs"]
        );
    }

    #[test]
    fn single_quotes_keep_every_character_up_to_the_next_single_quote() {
        assert_eq!(
            posix(r#"cat 'src/a b.rs' 'x\y "z"'"#),
            ["cat", "src/a b.rs", r#"x\y "z""#]
        );
    }

    #[test]
    fn double_quotes_keep_blanks_and_a_backslash_escapes_only_what_posix_names() {
        assert_eq!(
            posix(r#"cat "src/a \"b\".rs" "x\y" "\$HOME""#),
            ["cat", r#"src/a "b".rs"#, r"x\y", "$HOME"]
        );
    }

    #[test]
    fn a_backslash_outside_quotes_keeps_the_next_character() {
        assert_eq!(posix(r"cat src/a\ b.rs"), ["cat", "src/a b.rs"]);
    }

    #[test]
    fn quoted_parts_join_the_word_around_them() {
        assert_eq!(posix(r#"cat src/'a b'".rs""#), ["cat", "src/a b.rs"]);
    }

    #[test]
    fn an_operator_or_a_newline_ends_a_word_and_is_no_word() {
        assert_eq!(
            posix("cat a.rs>out.txt;echo|x&&y\n(z)<in.txt"),
            ["cat", "a.rs", "out.txt", "echo", "x", "y", "z", "in.txt"]
        );
    }

    #[test]
    fn a_quoted_operator_stays_in_its_word() {
        assert_eq!(posix(r#"echo 'a;b' "c|d""#), ["echo", "a;b", "c|d"]);
    }

    #[test]
    fn a_word_with_an_equals_sign_also_names_what_follows_the_first_one() {
        assert_eq!(
            posix("sed --file=src/a.rs F=b=c"),
            ["sed", "--file=src/a.rs", "src/a.rs", "F=b=c", "b=c"]
        );
    }

    #[test]
    fn each_path_comes_once_in_the_order_it_first_appears() {
        assert_eq!(posix("diff b.rs a.rs b.rs"), ["diff", "b.rs", "a.rs"]);
    }

    #[test]
    fn empty_quotes_name_nothing() {
        assert_eq!(posix("grep '' a.rs \"\""), ["grep", "a.rs"]);
    }

    #[test]
    fn in_powershell_a_backslash_separates_directories() {
        assert_eq!(
            powershell(r"Get-Content src\a.rs"),
            ["Get-Content", "src/a.rs"]
        );
    }

    #[test]
    fn in_powershell_a_backtick_keeps_the_next_character() {
        assert_eq!(
            powershell(r#"Get-Content src/a` b.rs "c`"d.rs""#),
            ["Get-Content", "src/a b.rs", r#"c"d.rs"#]
        );
    }

    #[test]
    fn in_powershell_two_single_quotes_inside_single_quotes_are_one() {
        assert_eq!(
            powershell("Get-Content 'it''s.rs'"),
            ["Get-Content", "it's.rs"]
        );
    }
}
