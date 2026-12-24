//! Properties of the whole library: answers checked against a second way of working them out,
//! practice days counted one by one, and history from the first release.

use std::collections::BTreeSet;

use anzan::{
    config::{Config, Submit},
    drill::Mode,
    history::History,
    problem::{BpTo, Form, Kind, Problem},
    rational::Rational,
    stats::{
        Scoring,
        report::{Fingerprint, Report},
    },
    store::{Attempt, Store},
};
use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use proptest::prelude::*;
use rand::{SeedableRng, rngs::StdRng};

/// A problem of any kind, as a session with default settings would ask it.
fn problem() -> impl Strategy<Value = Problem> {
    (prop::sample::select(Kind::ALL), any::<u64>()).prop_map(|(kind, seed)| {
        Config::default()
            .problems
            .generate_kind(kind, &mut StdRng::seed_from_u64(seed))
    })
}

fn ratio(num: i64, den: i64) -> Rational {
    Rational::new(num.into(), den.into()).unwrap()
}

/// The exact answer to a problem that has one number for an answer, worked out the long way.
fn exact(problem: Problem) -> Option<Rational> {
    let hundredths = |n: i64| ratio(n, 100);
    Some(match problem {
        Problem::Add { lhs, rhs } => ratio(lhs + rhs, 1),
        Problem::Sub { lhs, rhs } => ratio(lhs - rhs, 1),
        Problem::Mul { lhs, rhs } | Problem::LongMul { lhs, rhs } => ratio(lhs * rhs, 1),
        Problem::Div { lhs, rhs } => ratio(lhs, rhs),
        Problem::Square { base } => ratio(base.pow(2), 1),
        Problem::Cube { base } => ratio(base.pow(3), 1),
        Problem::PowerOfTwo { exp } => ratio((0..exp).fold(1, |n, _| n * 2), 1),
        Problem::PercentOf { rate, amount } => {
            hundredths(rate).checked_mul(ratio(amount, 1)).unwrap()
        }
        Problem::PercentChange { from, to } => ratio(to, from)
            .checked_sub(Rational::ONE)
            .and_then(|change| change.checked_mul(ratio(100, 1)))
            .unwrap(),
        Problem::Successive { first, second } => hundredths(100 + first)
            .checked_mul(hundredths(100 + second))
            .and_then(|end| end.checked_sub(Rational::ONE))
            .and_then(|change| change.checked_mul(ratio(100, 1)))
            .unwrap(),
        Problem::BasisPoints { bp, to, amount } => match to {
            BpTo::Percent => hundredths(bp),
            BpTo::Points => ratio(bp, 1),
            BpTo::Amount => ratio(bp, 10_000)
                .checked_mul(ratio(amount.unwrap(), 1))
                .unwrap(),
        },
        Problem::Dice { total } => {
            let rolls = (1..=6).flat_map(|a| (1..=6).map(move |b| a + b));
            ratio(
                rolls.filter(|&sum| sum == total).map(|_| 1).sum::<i64>(),
                36,
            )
        }
        Problem::Coins { heads, flips } => {
            let all = 0..1i64 << flips;
            let hits = all
                .clone()
                .filter(|n| i64::from(n.count_ones()) == heads)
                .map(|_| 1)
                .sum::<i64>();
            ratio(hits, all.end)
        }
        Problem::ExpectedValue {
            win,
            num,
            den,
            lose,
        } => {
            let won = ratio(num, den).checked_mul(ratio(win, 1)).unwrap();
            let lost = ratio(den - num, den).checked_mul(ratio(lose, 1)).unwrap();
            won.checked_sub(lost).unwrap()
        }
        _ => return None,
    })
}

/// `principal` with `rate`% added `years` times.
fn grown(principal: i64, rate: i64, years: i64) -> Rational {
    (0..years).fold(ratio(principal, 1), |sum, _| {
        sum.checked_mul(ratio(100 + rate, 100)).unwrap()
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn answers_agree_with_the_long_way(p in problem()) {
        let answer = p.answer();
        if let Some(value) = exact(p) {
            let fraction = format!("{}/{}", value.num(), value.den());
            let unreduced = format!("{}/{}", 3 * value.num(), 3 * value.den());
            let both_signs = format!("{}/{}", -value.num(), -value.den());
            for typed in [value.to_string(), fraction, unreduced, both_signs] {
                prop_assert!(answer.check(&typed), "{p}: {typed}");
            }
            let off = value.checked_add(ratio(1, 1_000_000)).unwrap();
            prop_assert!(!answer.check(&format!("{}/{}", off.num(), off.den())), "{p}");
            return Ok(());
        }
        match p {
            Problem::Divisible { n, d } => {
                let divides = (0..=n / d).any(|k| k * d == n);
                prop_assert_eq!(answer.check("y"), divides, "{}", p);
                prop_assert_eq!(answer.check("n"), !divides, "{}", p);
            }
            Problem::IsPrime { n } => {
                let divisors = (1..=n).filter(|d| n % d == 0).count();
                prop_assert_eq!(answer.check("y"), divisors == 2, "{}", p);
                prop_assert_eq!(answer.check("n"), divisors != 2, "{}", p);
            }
            Problem::Factorize { n } => {
                // The smallest divisor above 1 is always prime.
                let mut rest = n;
                let mut factors = Vec::new();
                while rest > 1 {
                    let f = (2..=rest).find(|f| rest % f == 0).unwrap();
                    factors.push(f.to_string());
                    rest /= f;
                }
                prop_assert!(answer.check(&factors.join(" ")), "{p}: {factors:?}");
                prop_assert!(!answer.check(&factors[1..].join(" ")), "{p}");
                prop_assert!(!answer.check(&n.to_string()), "{p}");
            }
            Problem::Convert { num, den, to, .. } => {
                let value = ratio(num, den);
                match to {
                    Form::Fraction => {
                        prop_assert!(answer.check(&format!("{num}/{den}")), "{p}");
                        prop_assert!(!answer.check(&format!("{}/{}", 2 * num, 2 * den)), "{p}");
                        prop_assert!(!answer.check(&value.to_decimal(6)), "{p}");
                    }
                    Form::Decimal => {
                        prop_assert!(answer.check(&value.to_decimal(4)), "{p}");
                        for typed in [format!("{num}/{den}"), format!("{}/{}", 2 * num, 2 * den)] {
                            prop_assert!(!answer.check(&typed), "{p}: {typed}");
                        }
                    }
                    Form::Percent => {
                        let percent = value.checked_mul(ratio(100, 1)).unwrap();
                        prop_assert!(answer.check(&percent.to_decimal(2)), "{p}");
                        let fraction = format!("{}/{}", percent.num(), percent.den());
                        prop_assert!(answer.check(&fraction), "{p}: {fraction}");
                    }
                }
            }
            Problem::Sqrt { n } => {
                // The largest number of hundredths whose square is at most n.
                let below = (0..=100 * n).take_while(|h| h * h <= n * 10_000).last().unwrap();
                for h in [below, below + 1] {
                    prop_assert!(answer.check(&ratio(h, 100).to_decimal(2)), "{p}: {h}");
                }
                for h in [below - 1, below + 2] {
                    prop_assert!(!answer.check(&ratio(h, 100).to_decimal(2)), "{p}: {h}");
                }
            }
            Problem::Compound { principal, rate, years } => {
                let value = grown(principal, rate, years);
                prop_assert!(answer.check(&value.to_decimal(2)), "{p}");
                let far = value.checked_mul(ratio(101, 100)).unwrap();
                prop_assert!(!answer.check(&far.to_decimal(2)), "{p}");
            }
            Problem::Doubling { rate } => {
                prop_assert!(answer.check(&ratio(72, rate).to_decimal(2)), "{p}");
                prop_assert!(!answer.check(&ratio(80, rate).to_decimal(2)), "{p}");
            }
            _ => prop_assert!(false, "{p} is not checked"),
        }
    }

    /// The input box accepts any printable ASCII, so any of it can reach the checker.
    #[test]
    fn no_answer_that_can_be_typed_panics(p in problem(), typed in "[ -~]{0,20}") {
        let answer = p.answer();
        let _ = (answer.check(&typed), answer.is_final(&typed));
    }
}

fn attempt(ts: Timestamp) -> Attempt {
    let problem = Problem::Add { lhs: 2, rhs: 3 };
    Attempt {
        ts,
        session: "s".into(),
        problem,
        question: problem.to_string(),
        answer: "5".into(),
        given: "5".into(),
        correct: true,
        skipped: false,
        submit: Submit::Auto,
        ms: 900,
        edits: 0,
    }
}

fn report(history: &History, now: Timestamp, tz: &TimeZone) -> Report {
    let config = Config::default();
    let problems = serde_json::to_value(&config.problems).unwrap();
    let fingerprint = Fingerprint::new(120, Submit::Auto, Mode::Jiyu, &problems);
    Report::build(history, &Scoring::default(), &fingerprint, now, tz)
}

proptest! {
    /// Days are the user's own: practice at any time of a local day counts for that day, on the
    /// days the clocks change as on any other.
    #[test]
    fn a_streak_counts_local_days(
        zone in prop::sample::select(vec![
            "UTC", "America/New_York", "Europe/London", "Asia/Tokyo", "Pacific/Kiritimati",
            "Pacific/Pago_Pago", "Australia/Lord_Howe",
        ]),
        // Around both changes of the clocks, north and south.
        today in prop::sample::select(vec!["2026-03-31", "2026-04-07", "2026-11-04"]),
        practised in prop::collection::btree_set((0i64..12, 0i64..24, 0i64..60), 0..20),
    ) {
        let tz = TimeZone::get(zone).unwrap();
        let today: Date = today.parse().unwrap();
        let at = |ago: i64, hour: i64, minute: i64| {
            let time = (today - ago.days()).at(
                i8::try_from(hour).unwrap(), i8::try_from(minute).unwrap(), 0, 0,
            );
            tz.to_timestamp(time).unwrap()
        };
        let attempts = practised.iter().rev().map(|&(ago, h, m)| attempt(at(ago, h, m)));
        let history = History { attempts: attempts.collect(), ..History::default() };
        let report = report(&history, at(0, 23, 59), &tz);

        let days: BTreeSet<i64> = practised.iter().map(|&(ago, ..)| ago).collect();
        let first = i64::from(!days.contains(&0));
        let streak = (first..=12).take_while(|ago| days.contains(ago)).count();
        prop_assert_eq!(report.streak() as usize, streak);
        prop_assert_eq!(report.activity.len(), days.len());
        prop_assert_eq!(report.activity.values().sum::<u32>() as usize, practised.len());
    }
}

#[test]
fn an_empty_history_has_a_report() {
    let now = "2026-11-13T10:00:00Z".parse().unwrap();
    let report = report(&History::default(), now, &TimeZone::UTC);
    assert_eq!((report.streak(), report.attempts), (0, 0));
    assert!(report.kinds.is_empty() && report.weak.is_empty() && report.trend.is_empty());
}

/// A row of each kind as version 0.1.0 wrote it. People's history holds these, so they must load,
/// mean the same question, and be written the same way.
#[test]
fn rows_from_the_first_release_still_load() {
    let rows = include_str!("history-0.1.0.jsonl");
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    std::fs::write(store.attempts_path(), rows).unwrap();
    let loaded = store.attempts().unwrap();
    assert_eq!(loaded.skipped, 0);
    let kinds: BTreeSet<Kind> = loaded.rows.iter().map(|a| a.problem.kind()).collect();
    assert_eq!(kinds, Kind::ALL.iter().copied().collect());
    for (attempt, row) in loaded.rows.iter().zip(rows.lines()) {
        assert_eq!(attempt.question, attempt.problem.to_string());
        assert_eq!(attempt.answer, attempt.problem.answer().to_string());
        assert_eq!(serde_json::to_string(attempt).unwrap(), row);
    }
}
