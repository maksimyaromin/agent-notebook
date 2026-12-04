//! The questions an interactive command asks, and the two adapters that
//! ask them: [`Cliclack`] on a terminal and [`Scripted`] in tests.

use crate::catalog;
use std::collections::VecDeque;

/// One option of a question.
#[derive(Debug, Clone)]
pub struct Choice<T> {
    pub value: T,
    pub label: &'static str,
    /// Shown beside the option under the cursor.
    pub hint: &'static str,
}

/// Asks a person, one question after another, inside one frame that
/// [`Prompter::open`] begins and [`Prompter::close`] or
/// [`Prompter::cancel`] ends. A question answers `None` when the person
/// cancelled it, and the adapter has then drawn the cancel.
pub trait Prompter {
    fn open(&mut self, title: &str);
    fn note(&mut self, title: &str, text: &str);
    fn choose_several<T: Clone + Eq>(
        &mut self,
        question: &str,
        choices: &[Choice<T>],
        selected: &[T],
    ) -> Option<Vec<T>>;
    fn choose_one<T: Clone + Eq>(
        &mut self,
        question: &str,
        choices: &[Choice<T>],
        selected: &T,
    ) -> Option<T>;
    /// Yes is selected when the question appears.
    fn confirm(&mut self, question: &str) -> Option<bool>;
    fn close(&mut self, text: &str);
    fn cancel(&mut self, text: &str);
}

/// The prompter of a terminal, drawn by `cliclack` on standard error.
///
/// A line that cannot be drawn is not reported: the question after it
/// fails on the same terminal, and that failure is a cancel.
pub struct Cliclack;

impl Cliclack {
    /// `styled`: whether the frame is drawn in colour.
    #[must_use]
    pub fn new(styled: bool) -> Cliclack {
        // cliclack styles its text with console's styles for standard
        // output, so that setting decides the colour on standard error too.
        console::set_colors_enabled(styled);
        console::set_colors_enabled_stderr(styled);
        cliclack::set_theme(CatalogTheme);
        Cliclack
    }
}

impl Prompter for Cliclack {
    fn open(&mut self, title: &str) {
        let _ = cliclack::intro(title);
    }

    fn note(&mut self, title: &str, text: &str) {
        let _ = cliclack::note(title, text);
    }

    fn choose_several<T: Clone + Eq>(
        &mut self,
        question: &str,
        choices: &[Choice<T>],
        selected: &[T],
    ) -> Option<Vec<T>> {
        let mut prompt = cliclack::multiselect(question).required(false);
        for choice in choices {
            prompt = prompt.item(choice.value.clone(), choice.label, choice.hint);
        }
        prompt.initial_values(selected.to_vec()).interact().ok()
    }

    fn choose_one<T: Clone + Eq>(
        &mut self,
        question: &str,
        choices: &[Choice<T>],
        selected: &T,
    ) -> Option<T> {
        let mut prompt = cliclack::select(question);
        for choice in choices {
            prompt = prompt.item(choice.value.clone(), choice.label, choice.hint);
        }
        prompt.initial_value(selected.clone()).interact().ok()
    }

    fn confirm(&mut self, question: &str) -> Option<bool> {
        cliclack::confirm(question)
            .initial_value(true)
            .interact()
            .ok()
    }

    fn close(&mut self, text: &str) {
        let _ = cliclack::outro(text);
    }

    fn cancel(&mut self, text: &str) {
        let _ = cliclack::outro_cancel(text);
    }
}

/// `cliclack`'s own theme with the catalog's line under a cancelled
/// question in place of the crate's. A method that overrides a default of
/// the trait cannot call that default, so the other states draw here what
/// the crate's theme draws for them in 0.5.7; an update of `cliclack`
/// compares them again.
struct CatalogTheme;

impl cliclack::Theme for CatalogTheme {
    fn format_footer_with_message(&self, state: &cliclack::ThemeState, message: &str) -> String {
        let end = console::Emoji("└", "—");
        let line = match state {
            cliclack::ThemeState::Active => format!("{end}  {message}"),
            cliclack::ThemeState::Cancel => format!("{end}  {}", catalog::WIZARD_CANCELLED),
            cliclack::ThemeState::Submit => console::Emoji("│", "|").to_string(),
            cliclack::ThemeState::Error(error) => format!("{end}  {error}"),
        };
        format!("{}\n", self.bar_color(state).apply_to(line))
    }
}

/// An answer a [`Scripted`] prompter gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Takes what is selected when the question appears, and yes to a
    /// confirmation.
    Enter,
    /// The options at these positions, in the order the question lists
    /// them; a question that takes one option takes the first.
    Choose(Vec<usize>),
    Yes,
    No,
    Cancel,
}

/// A question a [`Scripted`] prompter was asked, with the positions of the
/// options selected when it appeared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    Several { selected: Vec<usize> },
    One { selected: usize },
    Confirm,
}

/// A prompter that answers from a list and keeps what it was asked. Once
/// the list runs out, every question is cancelled.
#[derive(Debug, Default)]
pub struct Scripted {
    answers: VecDeque<Answer>,
    pub asked: Vec<Asked>,
    /// Each note shown, as its title and its text.
    pub notes: Vec<(String, String)>,
    pub closed: Option<String>,
    pub cancelled: Option<String>,
}

impl Scripted {
    #[must_use]
    pub fn new(answers: Vec<Answer>) -> Scripted {
        Scripted {
            answers: answers.into(),
            ..Scripted::default()
        }
    }

    fn answer(&mut self) -> Answer {
        self.answers.pop_front().unwrap_or(Answer::Cancel)
    }
}

fn positions<T: Eq>(choices: &[Choice<T>], values: &[&T]) -> Vec<usize> {
    choices
        .iter()
        .enumerate()
        .filter(|(_, choice)| values.contains(&&choice.value))
        .map(|(position, _)| position)
        .collect()
}

impl Prompter for Scripted {
    fn open(&mut self, _title: &str) {}

    fn note(&mut self, title: &str, text: &str) {
        self.notes.push((title.to_owned(), text.to_owned()));
    }

    fn choose_several<T: Clone + Eq>(
        &mut self,
        _question: &str,
        choices: &[Choice<T>],
        selected: &[T],
    ) -> Option<Vec<T>> {
        let selected: Vec<&T> = selected.iter().collect();
        self.asked.push(Asked::Several {
            selected: positions(choices, &selected),
        });
        match self.answer() {
            Answer::Enter => Some(selected.into_iter().cloned().collect()),
            Answer::Choose(chosen) => Some(
                chosen
                    .into_iter()
                    .map(|position| choices[position].value.clone())
                    .collect(),
            ),
            Answer::Yes | Answer::No | Answer::Cancel => None,
        }
    }

    fn choose_one<T: Clone + Eq>(
        &mut self,
        _question: &str,
        choices: &[Choice<T>],
        selected: &T,
    ) -> Option<T> {
        self.asked.push(Asked::One {
            selected: positions(choices, &[selected])[0],
        });
        match self.answer() {
            Answer::Enter => Some(selected.clone()),
            Answer::Choose(chosen) => Some(choices[chosen[0]].value.clone()),
            Answer::Yes | Answer::No | Answer::Cancel => None,
        }
    }

    fn confirm(&mut self, _question: &str) -> Option<bool> {
        self.asked.push(Asked::Confirm);
        match self.answer() {
            Answer::Enter | Answer::Yes => Some(true),
            Answer::No => Some(false),
            Answer::Choose(_) | Answer::Cancel => None,
        }
    }

    fn close(&mut self, text: &str) {
        self.closed = Some(text.to_owned());
    }

    fn cancel(&mut self, text: &str) {
        self.cancelled = Some(text.to_owned());
    }
}
