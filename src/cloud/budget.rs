use super::Provider;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, TransactionBehavior, params};

const INVALID: &str = "Consumo de IA de texto inválido.";
const NANO_PER_CENT: u64 = 10_000_000;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub limit_cents: u64,
    pub requests: u64,
    pub free_requests: u64,
    pub reserved_nano: u64,
    pub spent_nano: u64,
}

fn db() -> Result<Connection> {
    #[cfg(not(test))]
    let root = crate::engine::data_dir()?;
    #[cfg(test)]
    let root = tests::ROOT.with(|root| root.borrow().path().to_owned());
    std::fs::create_dir_all(&root)?;
    let db = Connection::open(root.join("usage.sqlite3"))?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS budget(
            id INTEGER PRIMARY KEY CHECK(id=1),
            cents INTEGER NOT NULL CHECK(cents BETWEEN 0 AND 100000)
        ) STRICT;
        CREATE TABLE IF NOT EXISTS monthly(
            month TEXT PRIMARY KEY,
            requests INTEGER NOT NULL,
            free_requests INTEGER NOT NULL,
            reserved INTEGER NOT NULL CHECK(reserved >= 0),
            spent INTEGER NOT NULL CHECK(spent >= 0)
        ) STRICT;",
    )?;
    Ok(db)
}

pub fn set_limit(cents: u64) -> Result<()> {
    ensure!(cents <= 100_000, "O limite máximo é US$ 1.000,00 por mês.");
    db()?.execute("REPLACE INTO budget VALUES(1, ?1)", [cents])?;
    Ok(())
}

pub fn summary() -> Result<Summary> {
    read(&db()?, &month())
}

fn read(db: &Connection, month: &str) -> Result<Summary> {
    Ok(db.query_row(
        "SELECT coalesce((SELECT cents FROM budget WHERE id=1), 0),
                coalesce(requests, 0), coalesce(free_requests, 0),
                coalesce(reserved, 0), coalesce(spent, 0)
         FROM (SELECT ?1 AS month) LEFT JOIN monthly USING(month)",
        [month],
        |r| {
            Ok(Summary {
                limit_cents: r.get(0)?,
                requests: r.get(1)?,
                free_requests: r.get(2)?,
                reserved_nano: r.get(3)?,
                spent_nano: r.get(4)?,
            })
        },
    )?)
}

fn month() -> String {
    #[cfg(not(test))]
    let now = jiff::Timestamp::now();
    #[cfg(test)]
    let now = tests::CLOCK.get();
    now.strftime("%Y-%m").to_string()
}

pub struct Reservation {
    month: String,
    rates: Rates,
    amount: u64,
    max_input: u64,
    max_output: u64,
}

impl Reservation {
    // Só antes de abrir a conexão. Depois do envio o custo pode ser incerto.
    pub(super) fn abort_unsent(self) -> Result<()> {
        let changed = db()?.execute(
            "UPDATE monthly SET reserved=reserved-?1, requests=requests-1,
             free_requests=free_requests-?2 WHERE month=?3",
            params![self.amount, self.amount == 0, self.month],
        )?;
        ensure!(changed == 1, INVALID);
        Ok(())
    }

    pub fn settle(self, input: u64, output: u64) -> Result<()> {
        if self.amount == 0 {
            return Ok(());
        }
        ensure!(
            (1..=self.max_input).contains(&input) && (1..=self.max_output).contains(&output),
            INVALID
        );
        let spent = cost(self.rates, input, output)?;
        let changed = db()?.execute(
            "UPDATE monthly SET reserved=reserved-?1, spent=spent+?2 WHERE month=?3",
            params![self.amount, spent, self.month],
        )?;
        ensure!(changed == 1, INVALID);
        Ok(())
    }
}

/// Entrada e saída, em bilionésimos de dólar por token.
pub(super) type Rates = (u128, u128);

pub(super) fn rates(provider: Provider, dev: bool) -> Rates {
    match provider {
        Provider::Groq => (330, 710),
        Provider::OpenAI if dev => (100, 500),
        Provider::OpenAI | Provider::OpenRouter => (750, 4_500),
    }
}

fn cost((prompt, completion): Rates, input: u64, output: u64) -> Result<u64> {
    u64::try_from(u128::from(input) * prompt + u128::from(output) * completion).context(INVALID)
}

pub(super) fn reserve<T>(
    rates: Rates,
    free: bool,
    bytes: usize,
    max_output: u64,
    authorize: impl FnOnce() -> Result<T>,
) -> Result<(Reservation, T)> {
    ensure!(bytes > 0 && max_output > 0, INVALID);
    // Um token por byte do pedido e margem para a formatação do provedor.
    let max_input = (bytes as u64).checked_add(512).context(INVALID)?;
    let mut db = db()?;
    // Esperar também pelos leitores antes de validar a autorização para este envio.
    let tx = db.transaction_with_behavior(TransactionBehavior::Exclusive)?;
    let month = month();
    let amount = if free {
        0
    } else {
        let amount = cost(rates, max_input, max_output)?;
        let totals = read(&tx, &month)?;
        let available = (totals.limit_cents * NANO_PER_CENT)
            .saturating_sub(totals.spent_nano)
            .saturating_sub(totals.reserved_nano);
        ensure!(
            amount <= available,
            "O limite mensal de IA de texto é insuficiente."
        );
        amount
    };
    tx.execute(
        "INSERT INTO monthly VALUES (?1, 1, ?2, ?3, 0) ON CONFLICT(month) DO UPDATE SET
         requests=requests+1, free_requests=free_requests+?2, reserved=reserved+?3",
        params![month, free, amount],
    )?;
    let authorized = authorize()?;
    tx.commit()?;
    Ok((
        Reservation {
            month,
            rates,
            amount,
            max_input,
            max_output,
        },
        authorized,
    ))
}

#[cfg(test)]
pub(super) mod tests;
