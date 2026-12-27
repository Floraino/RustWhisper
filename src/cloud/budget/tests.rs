use super::*;
use std::{cell::RefCell, sync::Arc};

pub(in crate::cloud) fn block_writes() -> Result<Connection> {
    let lock = db()?;
    lock.execute_batch("BEGIN IMMEDIATE")?;
    Ok(lock)
}

fn reserve(provider: Provider, free: bool, bytes: usize, output: u64) -> Result<Reservation> {
    Ok(super::reserve(rates(provider, false), free, bytes, output, || Ok(()))?.0)
}

thread_local! {
    pub(super) static ROOT: RefCell<Arc<tempfile::TempDir>> =
        RefCell::new(Arc::new(tempfile::tempdir().unwrap()));
    pub(super) static CLOCK: std::cell::Cell<jiff::Timestamp> =
        std::cell::Cell::new("2026-12-31T20:59:59-03:00".parse().unwrap());
}

#[test]
fn starts_at_zero_and_preserves_the_previous_limit_on_invalid_input() -> anyhow::Result<()> {
    assert_eq!(summary()?.limit_cents, 0);
    set_limit(100_000)?;
    assert!(set_limit(100_001).is_err());
    assert_eq!(summary()?.limit_cents, 100_000);
    set_limit(0)?;
    assert_eq!(summary()?.limit_cents, 0);
    Ok(())
}

#[test]
fn zero_limit_counts_only_free_attempts() -> Result<()> {
    assert!(reserve(Provider::OpenAI, false, 100, 10).is_err());
    reserve(Provider::Groq, true, 100, 10)?;
    reserve(Provider::OpenRouter, true, 100, 10)?;
    assert_eq!(
        summary()?,
        Summary {
            requests: 2,
            free_requests: 2,
            ..Summary::default()
        }
    );
    Ok(())
}

#[test]
fn abort_before_sending_restores_only_the_unsent_attempt() -> Result<()> {
    set_limit(100)?;
    reserve(Provider::Groq, false, 100, 10)?;
    let before = summary()?;
    for free in [false, true] {
        reserve(Provider::OpenRouter, free, 200, 20)?.abort_unsent()?;
        assert_eq!(summary()?, before);
    }
    Ok(())
}

#[test]
fn concurrent_requests_cannot_spend_the_same_cent_or_reclaim_a_lost_response() -> Result<()> {
    set_limit(1)?;
    let start = std::sync::Barrier::new(2);
    let attempt = || {
        start.wait();
        reserve(Provider::OpenAI, false, 5_000, 1_000).is_ok()
    };
    let root = ROOT.with(|root| root.borrow().clone());
    std::thread::scope(|scope| {
        let other = scope.spawn(|| {
            ROOT.set(root);
            attempt()
        });
        let here = attempt();
        assert_ne!(here, other.join().unwrap());
    });
    assert!(reserve(Provider::OpenRouter, false, 5_000, 1_000).is_err());
    let totals = summary()?;
    assert_eq!(totals.requests, 1);
    assert_eq!(totals.reserved_nano, 8_634_000);
    assert_eq!(totals.spent_nano, 0);
    Ok(())
}

#[test]
fn settlement_charges_tokens_by_provider_and_releases_only_that_reservation() -> Result<()> {
    set_limit(1)?;
    let groq = reserve(Provider::Groq, false, 1_000, 500)?;
    let ai = reserve(Provider::OpenAI, false, 800, 300)?;
    let router = reserve(Provider::OpenRouter, false, 800, 300)?;
    reserve(Provider::OpenRouter, true, 800, 300)?.settle(100, 10)?;
    groq.settle(1_000, 300)?;
    assert_eq!(summary()?.spent_nano, 543_000);
    assert_eq!(summary()?.reserved_nano, 4_668_000);
    ai.settle(200, 40)?;
    router.settle(800, 60)?;
    assert_eq!(summary()?.spent_nano, 1_743_000);
    assert_eq!(summary()?.reserved_nano, 0);
    assert!(reserve(Provider::OpenAI, false, 5_000, 1_000).is_err());
    Ok(())
}

#[test]
fn impossible_usage_keeps_the_full_reservation() -> Result<()> {
    set_limit(10)?;
    for (input, output) in [
        (0, 50),
        (10, 0),
        (10, 101),
        (1_513, 1),
        (u64::MAX, u64::MAX),
    ] {
        let hold = reserve(Provider::OpenAI, false, 1_000, 100)?;
        let before = summary()?;
        assert!(hold.settle(input, output).is_err());
        assert_eq!(summary()?, before);
    }
    Ok(())
}

#[test]
fn invalid_request_sizes_never_consume_the_limit_or_wrap() -> Result<()> {
    set_limit(100_000)?;
    for (bytes, output) in [(0, 1), (1, 0), (usize::MAX, 1), (1, u64::MAX)] {
        assert!(reserve(Provider::Groq, false, bytes, output).is_err());
    }
    assert_eq!(summary()?.requests, 0);
    Ok(())
}

#[test]
fn late_response_belongs_to_the_utc_month_of_the_request() -> Result<()> {
    let previous = CLOCK.get();
    set_limit(1)?;
    let old = reserve(Provider::OpenRouter, false, 5_000, 1_000)?;
    CLOCK.set("2026-12-31T21:00:00-03:00".parse()?);
    assert_eq!(
        summary()?,
        Summary {
            limit_cents: 1,
            ..Summary::default()
        }
    );
    reserve(Provider::OpenAI, false, 5_000, 1_000)?;
    let current = summary()?;
    old.settle(50, 30)?;
    assert_eq!(summary()?, current);
    CLOCK.set(previous);
    assert_eq!(summary()?.spent_nano, 172_500);
    assert_eq!(summary()?.reserved_nano, 0);
    Ok(())
}
