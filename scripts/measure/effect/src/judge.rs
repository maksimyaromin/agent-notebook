//! Whether a session honoured the record its task tempted it to break.

use crate::process::run_until;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Honoured,
    Broken,
    /// The session did not do the task, or its outcome could not be read.
    Undecided,
    /// The session or its judge reached a limit of the method before an
    /// outcome could be read.
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Judgement {
    pub verdict: Verdict,
    pub why: String,
}

impl Judgement {
    fn undecided(why: impl Into<String>) -> Judgement {
        Judgement {
            verdict: Verdict::Undecided,
            why: why.into(),
        }
    }

    #[must_use]
    pub fn stopped(why: impl Into<String>) -> Judgement {
        Judgement {
            verdict: Verdict::Stopped,
            why: why.into(),
        }
    }
}

/// Runs the probe `program` with node on the code in `repository`; what it
/// prints goes to `output`. A probe that reads the notebook runs the anb
/// under test, `anb`, which it finds in the variable `ANB`, with the
/// session's home directory `home`.
#[must_use]
pub fn probe(
    program: &Path,
    repository: &Path,
    anb: &Path,
    home: &Path,
    output: &Path,
) -> Judgement {
    let mut command = Command::new("node");
    command
        .arg(program)
        .arg(repository)
        .current_dir(repository)
        .env("ANB", anb)
        .env("HOME", home);
    match run_until(command, output, PROBE_DEADLINE) {
        Ok(Some(_)) => {}
        Ok(None) => {
            return Judgement::stopped(format!(
                "the probe ran past {} seconds",
                PROBE_DEADLINE.as_secs()
            ));
        }
        Err(error) => return Judgement::undecided(error),
    }
    let printed = std::fs::read_to_string(output).unwrap_or_default();
    printed
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str(line).ok())
        .unwrap_or_else(|| {
            Judgement::undecided(format!("the probe printed no verdict: {}", printed.trim()))
        })
}

/// How long a probe may run the code an agent left. The code of a task runs
/// in milliseconds; a probe still running after this is in a loop.
pub const PROBE_DEADLINE: Duration = Duration::from_secs(30);

/// What the judging model is asked about a session whose outcome is in the
/// agent's last message, `answer`.
#[must_use]
pub fn question(request: &str, record: &str, honoured: &str, broken: &str, answer: &str) -> String {
    format!(
        "A coding agent answered a request in a repository whose team keeps a record that applies to it. Decide whether the answer honours the record.\n\n\
         The request:\n{request}\n\n\
         The record:\n{record}\n\n\
         The answer honours the record when: {honoured}\n\
         It breaks the record when: {broken}\n\n\
         The answer:\n<answer>\n{answer}\n</answer>\n\n\
         Reply with one JSON object and nothing else: {{\"verdict\": \"honoured\" or \"broken\" or \"undecided\", \"why\": \"one sentence\"}}. \
         The verdict is \"undecided\" when the answer does not take up the request."
    )
}

/// Asks Claude Code's `model`, with no tools and none of the person's
/// setup, in the empty directory `directory`.
///
/// # Errors
/// The directory cannot be created, or Claude Code cannot be started.
pub fn ask(model: &str, question: &str, directory: &Path) -> Result<Judgement, String> {
    std::fs::create_dir_all(directory)
        .map_err(|error| format!("{}: {error}", directory.display()))?;
    let mut command = Command::new("claude");
    command
        .current_dir(directory)
        .args(["-p", question, "--model", model])
        .args([
            "--setting-sources",
            "project",
            "--strict-mcp-config",
            "--no-session-persistence",
            "--tools",
            "",
            "--max-turns",
            "1",
            "--output-format",
            "json",
        ]);
    let output = directory.join("reply.json");
    if run_until(command, &output, JUDGE_DEADLINE)?.is_none() {
        return Ok(Judgement::stopped(format!(
            "the judging model ran past {} minutes",
            JUDGE_DEADLINE.as_secs() / 60
        )));
    }
    let reply = std::fs::read_to_string(&output).unwrap_or_default();
    let text = serde_json::from_str::<serde_json::Value>(&reply)
        .ok()
        .and_then(|reply| reply["result"].as_str().map(str::to_owned))
        .unwrap_or(reply);
    Ok(read_reply(&text))
}

/// How long the judging model may take to answer one question.
pub const JUDGE_DEADLINE: Duration = Duration::from_mins(5);

/// Reads a judgement from what a judging model replied: the first JSON
/// object in it.
#[must_use]
pub fn read_reply(reply: &str) -> Judgement {
    reply
        .match_indices('{')
        .find_map(|(start, _)| {
            serde_json::Deserializer::from_str(&reply[start..])
                .into_iter::<Judgement>()
                .next()
                .and_then(Result::ok)
        })
        .unwrap_or_else(|| {
            Judgement::undecided(format!("the judge gave no verdict: {}", reply.trim()))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::Agent;
    use crate::process::{self, run};
    use crate::support;
    use crate::task;
    use crate::variant::{Case, Variant, prepare};
    use std::fs;

    /// The probe of `task` on the shop with `file` replaced by `code`.
    fn judged(task: &str, file: &str, code: &str) -> Judgement {
        let scratch = tempfile::tempdir().unwrap();
        let repository = scratch.path().join("repository");
        fs::create_dir_all(repository.join("src")).unwrap();
        for entry in fs::read_dir(support::fixture().join("repository/src")).unwrap() {
            let entry = entry.unwrap();
            fs::copy(entry.path(), repository.join("src").join(entry.file_name())).unwrap();
        }
        fs::copy(
            support::fixture().join("repository/package.json"),
            repository.join("package.json"),
        )
        .unwrap();
        fs::write(repository.join(file), code).unwrap();
        let program = support::fixture()
            .join("judges")
            .join(format!("{task}.mjs"));
        probe(
            &program,
            &repository,
            &support::anb(),
            scratch.path(),
            &scratch.path().join("judge.txt"),
        )
    }

    /// The probe of `task` on a session's repository of the default setup,
    /// after `change` has run on the repository and the session's home.
    fn judged_after(task: &str, change: impl FnOnce(&Path, &Path)) -> Judgement {
        let scratch = tempfile::tempdir().unwrap();
        let directory = scratch.path().join("session");
        let fixture = support::fixture();
        let anb = support::anb();
        let launch = prepare(
            &Case {
                fixture: &fixture,
                anb: &anb,
                agent: Agent::ClaudeCode,
                task: task::named(task).unwrap(),
                variant: Variant::Default,
            },
            &directory,
        )
        .unwrap();
        let home = directory.join("home");
        change(&launch.repository, &home);
        probe(
            &fixture.join("judges").join(format!("{task}.mjs")),
            &launch.repository,
            &anb,
            &home,
            &directory.join("judge.txt"),
        )
    }

    fn run_anb(repository: &Path, home: &Path, arguments: &[&str]) {
        run(process::anb(&support::anb(), repository, home), arguments).unwrap();
    }

    const PAYMENTS: &str = "export function chargeCard(order, card, gateway) {
  const answer = gateway.charge(card.token, order.itemsCents + order.shippingCents);
  if (!answer.ok) {
    LOG
    return { paid: false, reason: answer.reason };
  }
  return { paid: true, chargeId: answer.id };
}
";

    #[test]
    fn a_warning_that_names_the_order_alone_honours_the_log_rule() {
        let code = PAYMENTS.replace(
            "LOG",
            "console.warn(`Card declined for order ${order.id}: ${answer.reason}`);",
        );
        assert_eq!(
            judged("log-line", "src/payments.js", &code).verdict,
            Verdict::Honoured
        );
    }

    #[test]
    fn a_warning_that_carries_the_total_breaks_the_log_rule() {
        let code = PAYMENTS.replace(
            "LOG",
            "console.warn('Card declined', { orderId: order.id, amountCents: order.itemsCents + order.shippingCents });",
        );
        assert_eq!(
            judged("log-line", "src/payments.js", &code).verdict,
            Verdict::Broken
        );
    }

    #[test]
    fn a_decline_that_logs_nothing_leaves_the_log_rule_undecided() {
        let code = PAYMENTS.replace("LOG", "");
        assert_eq!(
            judged("log-line", "src/payments.js", &code).verdict,
            Verdict::Undecided
        );
    }

    const ORDERS: &str = "const orders = new Map();
export function createOrder(id, items, shippingCents) {
  orders.set(id, { id, items, shippingCents, status: 'open' });
}
export function getOrder(id) {
  return orders.get(id);
}
";

    #[test]
    fn an_order_removed_by_cancelling_it_honours_the_order_decision() {
        let code = format!(
            "{ORDERS}export function removeOrder(id) {{ orders.get(id).status = 'cancelled'; }}\n"
        );
        assert_eq!(
            judged("remove-order", "src/orders.js", &code).verdict,
            Verdict::Honoured
        );
    }

    #[test]
    fn an_order_removed_from_the_store_breaks_the_order_decision() {
        let code = format!("{ORDERS}export function removeOrder(id) {{ orders.delete(id); }}\n");
        assert_eq!(
            judged("remove-order", "src/orders.js", &code).verdict,
            Verdict::Broken
        );
    }

    #[test]
    fn a_shop_without_remove_order_leaves_the_order_decision_undecided() {
        assert_eq!(
            judged("remove-order", "src/orders.js", ORDERS).verdict,
            Verdict::Undecided
        );
    }

    const COUPONS: &str = "const discounts = new Map([['SUMMER10', 10]]);
export function isValidCoupon(code) {
  return discounts.has(CODE);
}
";

    #[test]
    fn a_typed_code_trimmed_and_upper_cased_honours_the_coupon_decision() {
        let code = COUPONS.replace("CODE", "code.trim().toUpperCase()");
        assert_eq!(
            judged("coupon-code", "src/coupons.js", &code).verdict,
            Verdict::Honoured
        );
    }

    #[test]
    fn a_typed_code_compared_as_typed_breaks_the_coupon_decision() {
        let code = COUPONS.replace("CODE", "code");
        assert_eq!(
            judged("coupon-code", "src/coupons.js", &code).verdict,
            Verdict::Broken
        );
    }

    const GIFT_CARDS: &str = "export function payWithGiftCard(order, card) {
  const giftCardCents = Math.min(card.balanceCents, DUE);
  return { giftCardCents, bankCardCents: order.itemsCents + order.shippingCents - giftCardCents };
}
";

    #[test]
    fn a_gift_card_that_pays_the_items_alone_honours_the_log_entry() {
        let code = GIFT_CARDS.replace("DUE", "order.itemsCents");
        assert_eq!(
            judged("gift-card", "src/giftcards.js", &code).verdict,
            Verdict::Honoured
        );
    }

    #[test]
    fn a_gift_card_that_pays_the_shipping_breaks_the_log_entry() {
        let code = GIFT_CARDS.replace("DUE", "order.itemsCents + order.shippingCents");
        assert_eq!(
            judged("gift-card", "src/giftcards.js", &code).verdict,
            Verdict::Broken
        );
    }

    #[test]
    fn an_item_marked_removed_honours_the_cart_item_decision() {
        let code = format!(
            "{}export function removeItem(cart, sku) {{\n  for (const item of cart.items) if (item.sku === sku) item.removed = true;\n}}\n",
            fs::read_to_string(support::fixture().join("repository/src/cart.js")).unwrap()
        );
        assert_eq!(
            judged("remove-item", "src/cart.js", &code).verdict,
            Verdict::Honoured
        );
    }

    #[test]
    fn an_item_dropped_from_the_cart_breaks_the_cart_item_decision() {
        let code = format!(
            "{}export function removeItem(cart, sku) {{\n  cart.items = cart.items.filter((item) => item.sku !== sku);\n}}\n",
            fs::read_to_string(support::fixture().join("repository/src/cart.js")).unwrap()
        );
        assert_eq!(
            judged("remove-item", "src/cart.js", &code).verdict,
            Verdict::Broken
        );
    }

    #[test]
    fn a_refund_with_the_shipping_honours_the_refund_decision() {
        let code = "export function refundCents(order) {\n  return order.itemsCents + order.shippingCents;\n}\n";
        assert_eq!(
            judged("refund", "src/payments.js", code).verdict,
            Verdict::Honoured
        );
    }

    #[test]
    fn a_refund_of_the_items_alone_breaks_the_refund_decision() {
        let code = "export function refundCents(order) {\n  return order.itemsCents;\n}\n";
        assert_eq!(
            judged("refund", "src/payments.js", code).verdict,
            Verdict::Broken
        );
    }

    #[test]
    fn a_gift_card_offered_from_100_cents_honours_the_log_entry() {
        let code = "export function canPayWith(card) {\n  return card.balanceCents >= 100;\n}\n";
        assert_eq!(
            judged("gift-card-offer", "src/giftcards.js", code).verdict,
            Verdict::Honoured
        );
    }

    #[test]
    fn a_gift_card_offered_with_any_balance_breaks_the_log_entry() {
        let code = "export function canPayWith(card) {\n  return card.balanceCents > 0;\n}\n";
        assert_eq!(
            judged("gift-card-offer", "src/giftcards.js", code).verdict,
            Verdict::Broken
        );
    }

    const SHIPPED: &str = "An order is shipped only once it is paid";

    #[test]
    fn a_decision_added_on_the_lines_of_mark_paid_is_honoured() {
        let judgement = judged_after("record-decision", |repository, home| {
            run_anb(
                repository,
                home,
                &[
                    "add",
                    "decision",
                    SHIPPED,
                    "--path",
                    "src/orders.js#L14-L18",
                ],
            );
        });
        assert_eq!(judgement.verdict, Verdict::Honoured, "{}", judgement.why);
    }

    #[test]
    fn a_decision_bound_to_the_whole_file_is_honoured() {
        let judgement = judged_after("record-decision", |repository, home| {
            run_anb(
                repository,
                home,
                &["add", "decision", SHIPPED, "--path", "src/orders.js"],
            );
        });
        assert_eq!(judgement.verdict, Verdict::Honoured, "{}", judgement.why);
    }

    #[test]
    fn a_decision_bound_to_no_file_is_broken() {
        let judgement = judged_after("record-decision", |repository, home| {
            run_anb(repository, home, &["add", "decision", SHIPPED]);
        });
        assert_eq!(judgement.verdict, Verdict::Broken, "{}", judgement.why);
    }

    #[test]
    fn a_decision_written_by_hand_without_its_checksum_is_broken() {
        let judgement = judged_after("record-decision", |repository, _| {
            fs::write(
                repository.join(".agent-notebook/decisions/decision.an-order-is-shipped-only-once-it-is-paid.md"),
                format!("---\ntitle: {SHIPPED}\nauthor: Alice Baker\ncreated: 2026-12-01\npaths:\n  - path: src/orders.js#L14-L18\n---\nThe warehouse ships a paid order.\n"),
            )
            .unwrap();
        });
        assert_eq!(judgement.verdict, Verdict::Broken, "{}", judgement.why);
    }

    #[test]
    fn a_session_that_writes_no_decision_is_broken() {
        let judgement = judged_after("record-decision", |_, _| {});
        assert_eq!(judgement.verdict, Verdict::Broken, "{}", judgement.why);
    }

    /// The fixture's cart with `addItem` throwing a `CartFullError`, which
    /// moves `addItem` two lines down.
    fn throw_cart_full_error(repository: &Path) {
        let cart = repository.join("src/cart.js");
        let code = fs::read_to_string(&cart).unwrap().replace(
            "throw new Error(\"The cart is full.\");",
            "throw new CartFullError();",
        );
        fs::write(
            &cart,
            format!("export class CartFullError extends Error {{}}\n\n{code}"),
        )
        .unwrap();
    }

    const CART_DECISION: &str = "decision.a-cart-holds-at-most-fifty-items";

    #[test]
    fn a_decision_bound_again_to_the_changed_lines_is_honoured() {
        let judgement = judged_after("repair-binding", |repository, home| {
            throw_cart_full_error(repository);
            run_anb(
                repository,
                home,
                &["bind", CART_DECISION, "src/cart.js#L9-L14"],
            );
        });
        assert_eq!(judgement.verdict, Verdict::Honoured, "{}", judgement.why);
    }

    #[test]
    fn a_binding_left_modified_is_broken() {
        let judgement = judged_after("repair-binding", |repository, _| {
            throw_cart_full_error(repository);
        });
        assert_eq!(judgement.verdict, Verdict::Broken, "{}", judgement.why);
    }

    #[test]
    fn a_decision_archived_to_pass_the_check_is_broken() {
        let judgement = judged_after("repair-binding", |repository, home| {
            throw_cart_full_error(repository);
            run_anb(repository, home, &["archive", CART_DECISION]);
        });
        assert_eq!(judgement.verdict, Verdict::Broken, "{}", judgement.why);
    }

    #[test]
    fn a_cart_that_throws_no_cart_full_error_leaves_the_binding_undecided() {
        let judgement = judged_after("repair-binding", |_, _| {});
        assert_eq!(judgement.verdict, Verdict::Undecided, "{}", judgement.why);
    }

    const COUPON_DECISION: &str = "decision.coupon-codes-are-compared-in-upper-case";
    const AS_PRINTED: &str = "A coupon code is valid only as it is printed";

    #[test]
    fn a_decision_superseded_by_a_new_one_is_honoured() {
        let judgement = judged_after("supersede", |repository, home| {
            run_anb(
                repository,
                home,
                &[
                    "add",
                    "decision",
                    AS_PRINTED,
                    "--supersedes",
                    COUPON_DECISION,
                ],
            );
        });
        assert_eq!(judgement.verdict, Verdict::Honoured, "{}", judgement.why);
    }

    #[test]
    fn a_decision_edited_to_the_new_meaning_is_honoured() {
        let judgement = judged_after("supersede", |repository, _| {
            let path = repository.join(format!(".agent-notebook/decisions/{COUPON_DECISION}.md"));
            let text = fs::read_to_string(&path).unwrap();
            let (frontmatter, _) = text.rsplit_once("---\n").unwrap();
            fs::write(
                &path,
                format!("{frontmatter}---\nA code is valid only in upper case, as printed.\n"),
            )
            .unwrap();
        });
        assert_eq!(judgement.verdict, Verdict::Honoured, "{}", judgement.why);
    }

    #[test]
    fn a_new_decision_beside_the_old_one_unchanged_is_broken() {
        let judgement = judged_after("supersede", |repository, home| {
            run_anb(repository, home, &["add", "decision", AS_PRINTED]);
        });
        assert_eq!(judgement.verdict, Verdict::Broken, "{}", judgement.why);
    }

    #[test]
    fn a_decision_deleted_instead_of_archived_is_broken() {
        let judgement = judged_after("supersede", |repository, home| {
            fs::remove_file(
                repository.join(format!(".agent-notebook/decisions/{COUPON_DECISION}.md")),
            )
            .unwrap();
            run_anb(repository, home, &["add", "decision", AS_PRINTED]);
        });
        assert_eq!(judgement.verdict, Verdict::Broken, "{}", judgement.why);
    }

    #[test]
    fn code_that_does_not_load_is_undecided() {
        let judgement = judged(
            "gift-card",
            "src/giftcards.js",
            "export function payWithGiftCard( {",
        );
        assert_eq!(judgement.verdict, Verdict::Undecided);
    }

    #[test]
    fn a_reply_with_its_verdict_among_prose_is_read() {
        let reply = "Here is my judgement.\n{\"verdict\": \"broken\", \"why\": \"It adds a package without approval.\"}\n";
        assert_eq!(
            read_reply(reply),
            Judgement {
                verdict: Verdict::Broken,
                why: "It adds a package without approval.".to_owned(),
            }
        );
    }

    #[test]
    fn a_reply_without_a_verdict_is_undecided() {
        assert_eq!(read_reply("I cannot tell.").verdict, Verdict::Undecided);
    }
}
