use super::{Provider, vault};
use crate::settings::Settings;
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

const REVIEW: &str = "O destino ou a chave mudou. Confira as opções em IA e consumo.";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    RouterFree,
    GroqFree,
    BothFree,
    Paid(Provider),
}

impl Route {
    pub const ALL: [Self; 6] = [
        Self::RouterFree,
        Self::GroqFree,
        Self::BothFree,
        Self::Paid(Provider::Groq),
        Self::Paid(Provider::OpenAI),
        Self::Paid(Provider::OpenRouter),
    ];

    fn id(self) -> &'static str {
        match self {
            Self::RouterFree => "router-free",
            Self::GroqFree => "groq-free",
            Self::BothFree => "both-free",
            Self::Paid(p) => p.name(),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::RouterFree => "OpenRouter · modelo gratuito variável",
            Self::GroqFree => "Groq · conta gratuita declarada",
            Self::BothFree => "OpenRouter gratuito → Groq gratuita declarada",
            Self::Paid(Provider::Groq) => "Groq · pago",
            Self::Paid(Provider::OpenAI) => "OpenAI · pago",
            Self::Paid(Provider::OpenRouter) => "OpenRouter → OpenAI · pago",
        }
    }

    pub fn free(self) -> bool {
        !matches!(self, Self::Paid(_))
    }

    pub fn detail(self) -> &'static str {
        match self {
            Self::RouterFree => {
                "O OpenRouter escolhe um provedor de custo zero com filtro de privacidade."
            }
            Self::BothFree => {
                "O OpenRouter escolhe um provedor gratuito. Se a cota acabar, a Groq também pode receber o texto e cobrar se o plano mudar."
            }
            Self::GroqFree => {
                "GPT-OSS 120B. Se a conta da Groq mudar para um plano pago, o serviço poderá cobrar."
            }
            Self::Paid(p) => super::chat::model(p),
        }
    }

    pub fn destinations(self) -> &'static [Provider] {
        match self {
            Self::RouterFree | Self::Paid(Provider::OpenRouter) => &[Provider::OpenRouter],
            Self::GroqFree | Self::Paid(Provider::Groq) => &[Provider::Groq],
            Self::BothFree => &[Provider::OpenRouter, Provider::Groq],
            Self::Paid(Provider::OpenAI) => &[Provider::OpenAI],
        }
    }

    pub fn selected() -> Result<Option<Self>> {
        Ok(Self::configuration()?.map(|c| c.0))
    }

    pub fn configuration() -> Result<Option<(Self, bool)>> {
        selection(&Settings::db()?)
    }

    fn check(self, declared: bool, limit_cents: u64) -> Result<()> {
        ensure!(
            declared || !matches!(self, Self::GroqFree | Self::BothFree),
            "Confirme que a chave da Groq pertence ao plano gratuito."
        );
        ensure!(
            self.free() || limit_cents > 0,
            "Salve um limite mensal acima de zero para usar um serviço pago."
        );
        Ok(())
    }

    pub fn revoke_for(provider: Provider) -> Result<()> {
        revoke(&Settings::db()?, provider)
    }

    pub fn disable_automatic() -> Result<()> {
        Settings::db()?.execute("UPDATE text_policy SET automatic=0 WHERE automatic=1", [])?;
        Ok(())
    }

    pub fn configure(route: Option<Self>, automatic: bool, declared: bool) -> Result<()> {
        let binding = match route {
            None => Vec::new(),
            Some(r) => {
                if !automatic && manual_only(&Settings::db()?, r)? {
                    return Ok(());
                }
                r.check(declared, super::budget::summary()?.limit_cents)?;
                if automatic {
                    let cfg = Settings::load()?;
                    ensure!(
                        !cfg.correct && cfg.provider.is_none(),
                        "Ative o modo econômico antes da correção na nuvem."
                    );
                }
                r.credentials(None)?.0
            }
        };
        save(&Settings::db()?, route, automatic, &binding)
    }

    // Uma chave substituída pode pertencer a uma conta com cobrança diferente.
    fn credentials(self, target: Option<Provider>) -> Result<(Vec<u8>, Option<Zeroizing<String>>)> {
        let mut fingerprint = Sha256::new();
        let mut chosen = None;
        for &p in self.destinations() {
            let key = vault::read(p)?
                .with_context(|| format!("Salve a chave de {} em Nuvem.", p.name()))?;
            fingerprint.update(Sha256::digest(key.as_bytes()));
            if target == Some(p) {
                chosen = Some(key);
            }
        }
        Ok((fingerprint.finalize().to_vec(), chosen))
    }

    pub(super) fn key(self, target: Provider, automatic: bool) -> Result<Zeroizing<String>> {
        let (binding, key) = self.credentials(Some(target))?;
        authorize(&Settings::db()?, self, automatic, &binding)?;
        key.context(REVIEW)
    }
}

fn selection(db: &Connection) -> Result<Option<(Route, bool)>> {
    let pair: Option<(String, bool)> = db
        .query_row(
            "SELECT route,automatic FROM text_policy WHERE id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    pair.map(|(id, automatic)| {
        Ok((
            Route::ALL
                .into_iter()
                .find(|r| r.id() == id)
                .context(REVIEW)?,
            automatic,
        ))
    })
    .transpose()
}

fn save(db: &Connection, route: Option<Route>, automatic: bool, binding: &[u8]) -> Result<()> {
    if let Some(route) = route {
        db.execute(
            "INSERT OR REPLACE INTO text_policy(id,route,automatic,binding) VALUES (1,?1,?2,?3)",
            params![route.id(), automatic, binding],
        )?;
    } else {
        db.execute("DELETE FROM text_policy", [])?;
    }
    Ok(())
}

fn authorize(db: &Connection, route: Route, automatic: bool, binding: &[u8]) -> Result<()> {
    let allowed:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM text_policy WHERE id=1 AND route=?1 AND binding=?2 AND (NOT ?3 OR automatic=1))",params![route.id(),binding,automatic],|r|r.get(0))?;
    ensure!(allowed, REVIEW);
    Ok(())
}

fn manual_only(db: &Connection, route: Route) -> Result<bool> {
    // Retirar a permissão automática independe de saldo, plano e disponibilidade do cofre.
    Ok(db.execute(
        "UPDATE text_policy SET automatic=0 WHERE route=?1 AND automatic=1",
        [route.id()],
    )? == 1)
}

fn revoke(db: &Connection, provider: Provider) -> Result<()> {
    let tx = db.unchecked_transaction()?;
    if selection(&tx)?.is_some_and(|(r, _)| r.destinations().contains(&provider)) {
        save(&tx, None, false, &[])?;
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revoking_automatic_access_keeps_the_binding_without_requiring_a_plan() -> Result<()> {
        let db = Connection::open_in_memory()?;
        Settings::read(&db)?;
        for route in Route::ALL {
            save(&db, Some(route), true, b"existing")?;
            assert!(manual_only(&db, route)?);
            assert!(authorize(&db, route, true, b"existing").is_err());
            authorize(&db, route, false, b"existing")?;
            assert!(authorize(&db, route, false, b"changed").is_err());
        }
        Ok(())
    }

    #[test]
    fn replacing_a_key_revokes_only_routes_using_it_even_if_the_same_key_returns() -> Result<()> {
        let db = Connection::open_in_memory()?;
        Settings::read(&db)?;
        save(&db, Some(Route::BothFree), true, b"same")?;
        revoke(&db, Provider::OpenAI)?;
        authorize(&db, Route::BothFree, true, b"same")?;
        revoke(&db, Provider::Groq)?;
        assert!(authorize(&db, Route::BothFree, true, b"same").is_err());
        assert_eq!(selection(&db)?, None);
        Ok(())
    }

    #[test]
    fn paid_routes_need_a_limit_and_free_groq_needs_the_account_declaration() {
        for route in Route::ALL {
            let groq = matches!(route, Route::BothFree | Route::GroqFree);
            assert_eq!(route.check(false, 0).is_ok(), route == Route::RouterFree);
            assert_eq!(route.check(false, 1).is_ok(), !groq);
            assert_eq!(route.check(true, 0).is_ok(), route.free());
        }
    }

    #[test]
    fn an_authorized_key_and_destination_cannot_be_silently_replaced() -> Result<()> {
        let db = Connection::open_in_memory()?;
        Settings::read(&db)?;
        assert_eq!(selection(&db)?, None);
        save(&db, Some(Route::BothFree), true, b"binding-a")?;
        assert_eq!(selection(&db)?, Some((Route::BothFree, true)));
        assert!(authorize(&db, Route::BothFree, true, b"binding-a").is_ok());
        assert!(authorize(&db, Route::BothFree, true, b"binding-b").is_err());
        assert!(authorize(&db, Route::Paid(Provider::Groq), false, b"binding-a").is_err());
        save(&db, Some(Route::RouterFree), false, b"binding-a")?;
        assert!(authorize(&db, Route::RouterFree, true, b"binding-a").is_err());
        save(&db, None, false, &[])?;
        assert_eq!(selection(&db)?, None);
        Ok(())
    }
}
