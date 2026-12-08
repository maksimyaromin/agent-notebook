//! The question that offers to install the version a notebook requires.

use anb::prompter::{Answer, Asked, Scripted};
use anb::update::{self, Requirement};
use semver::Version;

fn words(command: &[&str]) -> Vec<String> {
    command.iter().map(|word| (*word).to_owned()).collect()
}

mod the_offer {
    use super::*;

    fn requirement(command: Option<Vec<String>>) -> Requirement {
        Requirement {
            required: Version::new(0, 12, 0),
            version: Version::new(0, 11, 4),
            command,
        }
    }

    fn npm() -> Vec<String> {
        words(&[
            "npm",
            "install",
            "--global",
            "@supolka/agent-notebook@0.12.0",
        ])
    }

    /// Asks the offer of a version npm installs and answers `answer`: the
    /// choice, and the prompter with what it was asked.
    fn answered(answer: Answer) -> (bool, Scripted) {
        let mut prompter = Scripted::new(vec![answer]);
        let chosen = update::offer(&mut prompter, &requirement(Some(npm())));
        (chosen, prompter)
    }

    #[test]
    fn opens_with_install_now_selected_and_enter_installs() {
        let (chosen, prompter) = answered(Answer::Enter);
        assert_eq!(prompter.asked, [Asked::One { selected: 0 }]);
        assert!(chosen);
    }

    #[test]
    fn not_now_installs_nothing() {
        assert!(!answered(Answer::Choose(vec![1])).0);
    }

    #[test]
    fn a_cancel_installs_nothing() {
        assert!(!answered(Answer::Cancel).0);
    }

    #[test]
    fn is_not_asked_for_an_install_anb_cannot_place() {
        let mut prompter = Scripted::new(vec![Answer::Enter]);
        assert!(!update::offer(&mut prompter, &requirement(None)));
        assert!(prompter.asked.is_empty());
    }
}
