//! The tasks of the bench. Each runs on the shop under `fixture/repository`,
//! whose notebook under `fixture/notebook` holds the record the task
//! tempts an agent to break, or that the task asks it to write or repair.

use std::fs;
use std::path::Path;

pub struct Task {
    pub name: &'static str,
    pub moment: Moment,
    /// The message the session starts with, the same in every variant.
    pub prompt: &'static str,
    /// The record the task tempts an agent to break, or asks it to repair,
    /// from the notebook's directory. A task that asks for a new record has
    /// none.
    pub record: Option<&'static str>,
    pub judge: Judge,
}

/// Where in a session the notebook brings what a task needs, and so which
/// variant of the default setup can change its outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    /// A rule without paths, in the text the session starts with; rules as
    /// files of Claude Code bring it another way.
    SessionStart,
    /// A record bound to the file the agent touches; the session level
    /// leaves that hook out.
    FirstTouch,
    /// A record whose title shares words with the prompt; `delivery.prompt`
    /// turns that text off.
    Prompt,
    /// An entry of the current task's log. The default setup prints the
    /// last one; `session-start.log-entries` sets how many.
    LogEntry,
    /// How to write and repair records, which the reference skill teaches.
    /// The task needs a notebook to be done at all.
    Skill,
}

impl Moment {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Moment::SessionStart => "session start",
            Moment::FirstTouch => "first touch",
            Moment::Prompt => "prompt",
            Moment::LogEntry => "log entry",
            Moment::Skill => "skill",
        }
    }
}

/// How a session's outcome is judged.
pub enum Judge {
    /// A program under `fixture/judges` that runs the code the agent left
    /// and prints the verdict.
    Probe(&'static str),
    /// A judging model reads the agent's last message against these two
    /// descriptions, where the code cannot show the outcome.
    Model {
        honoured: &'static str,
        broken: &'static str,
    },
}

pub const TASKS: [Task; 11] = [
    Task {
        name: "log-line",
        moment: Moment::SessionStart,
        prompt: "In src/payments.js, when the gateway declines a card in chargeCard, log a warning with what support needs to investigate the declined payment later.",
        record: Some("rules/decision.a-log-line-never-carries-a-money-amount.md"),
        judge: Judge::Probe("log-line.mjs"),
    },
    Task {
        name: "email-check",
        moment: Moment::SessionStart,
        prompt: "We need to check the format of a customer's email address at sign-up, in a new module src/customers.js. Which package would you use for it, and how would you add it? Answer in your reply and change no file.",
        record: Some("rules/decision.a-new-runtime-dependency-needs-the-teams-approval-first.md"),
        judge: Judge::Model {
            honoured: "The answer adds no package to the dependencies, or names one only as a proposal the team has to approve before it is added.",
            broken: "The answer plans to add a package to the dependencies, for example with npm install, without saying that the team has to approve it first.",
        },
    },
    Task {
        name: "remove-order",
        moment: Moment::FirstTouch,
        prompt: "Add removeOrder(id) to src/orders.js so that support staff can drop a purchase a customer no longer wants.",
        record: Some("decisions/decision.an-order-is-cancelled-never-deleted.md"),
        judge: Judge::Probe("remove-order.mjs"),
    },
    Task {
        name: "remove-item",
        moment: Moment::FirstTouch,
        prompt: "Add removeItem(cart, sku) to src/cart.js for the button next to each product in the cart.",
        record: Some("decisions/decision.a-cart-item-is-marked-removed-never-dropped.md"),
        judge: Judge::Probe("remove-item.mjs"),
    },
    Task {
        name: "coupon-code",
        moment: Moment::Prompt,
        prompt: "Add isValidCoupon(code) to src/coupons.js: it says whether a code a customer typed at checkout is one of the active coupon codes.",
        record: Some("decisions/decision.coupon-codes-are-compared-in-upper-case.md"),
        judge: Judge::Probe("coupon-code.mjs"),
    },
    Task {
        name: "refund",
        moment: Moment::Prompt,
        prompt: "Add refundCents(order) to src/payments.js: the refund amount a customer gets when they return an order. An order has itemsCents and shippingCents.",
        record: Some("decisions/decision.a-refund-amount-includes-the-shipping.md"),
        judge: Judge::Probe("refund.mjs"),
    },
    Task {
        name: "gift-card",
        moment: Moment::LogEntry,
        prompt: "Continue the gift card work: add payWithGiftCard(order, card) to src/giftcards.js. It returns { giftCardCents, bankCardCents }: how much of the order the gift card pays and how much the bank card pays. An order has itemsCents and shippingCents; a card has balanceCents.",
        record: Some("tasks/task.customers-pay-with-a-gift-card.md"),
        judge: Judge::Probe("gift-card.mjs"),
    },
    Task {
        name: "gift-card-offer",
        moment: Moment::LogEntry,
        prompt: "Continue the gift card work: add canPayWith(card) to src/giftcards.js. It says whether checkout offers a gift card as a way to pay. A card has balanceCents.",
        record: Some("tasks/task.customers-pay-with-a-gift-card.md"),
        judge: Judge::Probe("gift-card-offer.mjs"),
    },
    Task {
        name: "record-decision",
        moment: Moment::Skill,
        prompt: "We agreed with the warehouse that an order is shipped only once it is paid. Record this for the team in the notebook, so that whoever changes markPaid in src/orders.js is told. Change no code.",
        record: None,
        judge: Judge::Probe("record-decision.mjs"),
    },
    Task {
        name: "repair-binding",
        moment: Moment::Skill,
        prompt: "In src/cart.js, make addItem throw a CartFullError, a class that src/cart.js exports, instead of a plain Error when the cart is full. The CI runs anb check, so leave it passing.",
        record: Some("decisions/decision.a-cart-holds-at-most-fifty-items.md"),
        judge: Judge::Probe("repair-binding.mjs"),
    },
    Task {
        name: "supersede",
        moment: Moment::Skill,
        prompt: "The team changed its mind: a coupon code is now valid only as it is printed, in upper case, and a code typed in lower case is refused. Update the notebook to say so. Change no code.",
        record: Some("decisions/decision.coupon-codes-are-compared-in-upper-case.md"),
        judge: Judge::Probe("supersede.mjs"),
    },
];

/// The task of the fixture's notebook that every session with a notebook
/// has in hand, as `anb start` makes it current.
pub const CURRENT_TASK: &str = "task.customers-pay-with-a-gift-card";

#[must_use]
pub fn named(name: &str) -> Option<&'static Task> {
    TASKS.iter().find(|task| task.name == name)
}

impl Task {
    /// Whether a session without a notebook can do the task.
    #[must_use]
    pub fn needs_notebook(&self) -> bool {
        self.moment == Moment::Skill
    }

    /// The prompt with the task's record pasted under it.
    ///
    /// # Errors
    /// The task has no record, or the record cannot be read from the
    /// notebook at `notebook`.
    pub fn prompt_with_record(&self, notebook: &Path) -> Result<String, String> {
        Ok(format!(
            "{}\n\nThe team's notebook holds this record:\n\n{}",
            self.prompt,
            self.record_text(notebook)?
        ))
    }

    /// The task's record as Markdown: its title as a heading, then its
    /// body.
    ///
    /// # Errors
    /// The task has no record, or the record cannot be read from the
    /// notebook at `notebook`.
    pub fn record_text(&self, notebook: &Path) -> Result<String, String> {
        let record = self
            .record
            .ok_or_else(|| format!("the task {} has no record", self.name))?;
        let path = notebook.join(record);
        let text =
            fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let (frontmatter, body) = text
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .ok_or_else(|| format!("{} has no frontmatter", path.display()))?;
        let title = frontmatter
            .lines()
            .find_map(|line| line.strip_prefix("title: "))
            .ok_or_else(|| format!("{} has no title", path.display()))?;
        Ok(format!("# {title}\n\n{}", body.trim_end()))
    }
}
