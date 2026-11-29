// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-model queries for the screens (M3-D). The ledger owns the tables, so the
//! read-side SQL lives HERE (S3); app-services re-exports them as its api (RULE-UI-004).
//! Strict parsing: corrupt rows surface as BK codes, never defaults.

use std::str::FromStr;

use super::lifecycle::TxStatus;
use super::transactions::TxKind;
use super::{accounts, balances, catalog, transactions};
use bookkeepy_core::{CurrencyCode, EntityId, Money};
use bookkeepy_storage::{Db, StorageError};
use jiff::Timestamp;
use rusqlite::OptionalExtension;

use super::error::LedgerError;

fn parse_id(s: &str) -> Result<EntityId, StorageError> {
    EntityId::from_str(s).map_err(|e| StorageError::Foreign(Box::new(e)))
}

/// One accounts-screen row: the account + its derived balance.
#[derive(Debug, Clone)]
pub struct AccountBalanceRow {
    /// The account.
    pub account: accounts::Account,
    /// Derived balance as of `as_of` (None when the account has no postings yet).
    pub balance: Option<Money>,
}

/// Accounts with balances for the accounts screen (M3-38). `as_of = None` → now.
pub fn accounts_with_balances(
    db: &Db,
    as_of: Option<Timestamp>,
) -> Result<Vec<AccountBalanceRow>, LedgerError> {
    let list = accounts::list(db, false)?;
    let bals = balances::account_balances(db, as_of)?;
    Ok(list
        .into_iter()
        .map(|account| {
            let balance = bals
                .iter()
                .find(|(id, _)| *id == account.id)
                .map(|(_, m)| m.clone());
            AccountBalanceRow { account, balance }
        })
        .collect())
}

/// Filter for the transactions list (M3-41/M3-57): the central `Filters` state of the
/// app maps onto this seam. Empty vec = no restriction on that dimension.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TxFilter {
    /// Restrict to these accounts (via their postings).
    pub accounts: Vec<EntityId>,
    /// Value-time range start (inclusive, UTC) — the timeline scope's lane start.
    pub from_ts: Option<Timestamp>,
    /// Value-time range end (exclusive, UTC) — the timeline scope's lane end.
    pub to_ts: Option<Timestamp>,
    /// Status filter.
    pub statuses: Vec<TxStatus>,
    /// Payee filter.
    pub payees: Vec<EntityId>,
    /// Category filter.
    pub categories: Vec<EntityId>,
    /// Tag filter (a tx matches when it carries ANY of these tags).
    pub tags: Vec<EntityId>,
    /// Free-text search over the note and the payee name (case-insensitive).
    pub text: Option<String>,
}

/// Append `col IN (?,…)` for a non-empty id list; returns the SQL fragment.
fn in_clause(col: &str, ids: &[EntityId], args: &mut Vec<String>) -> Option<String> {
    if ids.is_empty() {
        return None;
    }
    for id in ids {
        args.push(id.to_string());
    }
    Some(format!(
        "{col} IN ({})",
        ids.iter().map(|_| "?").collect::<Vec<_>>().join(",")
    ))
}

/// Escape a user string for a SQL `LIKE … ESCAPE '\'` pattern.
fn like_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

/// One transactions-table row (M3-41): the tx + display amount + names.
#[derive(Debug, Clone)]
pub struct TxListRow {
    /// The transaction row.
    pub tx: transactions::TransactionRow,
    /// Display amount (the category-backing posting; transfers use the first posting).
    pub amount: Option<Money>,
    /// Payee name, if any.
    pub payee: Option<String>,
    /// Category name, if any.
    pub category: Option<String>,
}

/// One page of the transactions list, newest first (M3-41). `limit` clamped to [1, 500].
pub fn transactions_page(
    db: &Db,
    filter: &TxFilter,
    limit: i64,
    offset: i64,
) -> Result<Vec<TxListRow>, LedgerError> {
    let mut sql = String::from(
        "SELECT t.id, t.kind, t.status, t.value_ts, t.payee_id, t.category_id, t.entry_id
         FROM transactions t WHERE t.replaces IS NULL",
    );
    let mut args: Vec<String> = Vec::new();
    if !filter.accounts.is_empty() {
        // A tx "belongs" to an account when one of its postings hits that account.
        let marks = filter
            .accounts
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(",");
        for a in &filter.accounts {
            args.push(a.to_string());
        }
        sql.push_str(&format!(
            " AND EXISTS (SELECT 1 FROM postings p WHERE p.entry_id=t.entry_id AND p.account_id IN ({marks}))"
        ));
    }
    if !filter.statuses.is_empty() {
        let marks = filter
            .statuses
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(",");
        for s in &filter.statuses {
            args.push(s.as_str().to_string());
        }
        sql.push_str(&format!(" AND t.status IN ({marks})"));
    }
    if let Some(frag) = in_clause("t.payee_id", &filter.payees, &mut args) {
        sql.push_str(&format!(" AND {frag}"));
    }
    if let Some(frag) = in_clause("t.category_id", &filter.categories, &mut args) {
        sql.push_str(&format!(" AND {frag}"));
    }
    if !filter.tags.is_empty() {
        let marks = filter
            .tags
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(",");
        for t in &filter.tags {
            args.push(t.to_string());
        }
        sql.push_str(&format!(
            " AND EXISTS (SELECT 1 FROM tx_tags tt WHERE tt.tx_id=t.id AND tt.tag_id IN ({marks}))"
        ));
    }
    if let Some(text) = filter.text.as_deref().filter(|t| !t.trim().is_empty()) {
        let pat = format!("%{}%", like_escape(text.trim()));
        args.push(pat.clone());
        args.push(pat);
        sql.push_str(
            " AND (t.note LIKE ? ESCAPE '\\' OR EXISTS (SELECT 1 FROM parties p WHERE p.id=t.payee_id AND p.name LIKE ? ESCAPE '\\'))",
        );
    }
    if let Some(f) = filter.from_ts {
        sql.push_str(" AND t.value_ts>=?");
        args.push(f.to_string());
    }
    if let Some(t) = filter.to_ts {
        sql.push_str(" AND t.value_ts<?");
        args.push(t.to_string());
    }
    sql.push_str(" ORDER BY t.value_ts DESC, t.created_at DESC LIMIT ? OFFSET ?");
    let limit = limit.clamp(1, 500);
    let offset = offset.max(0);
    args.push(limit.to_string());
    args.push(offset.to_string());

    let raw = db.with_conn(|c| {
        let mut stmt = c.prepare(&sql)?;
        let mut q = stmt.query(rusqlite::params_from_iter(args.iter()))?;
        let mut out = Vec::new();
        while let Some(r) = q.next()? {
            out.push((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
            ));
        }
        Ok(out)
    })?;

    let mut list = Vec::new();
    for (id_s, kind_s, status_s, ts_s, payee_s, cat_s, entry_s) in raw {
        let kind = match kind_s.as_str() {
            "income" => TxKind::Income,
            "expense" => TxKind::Expense,
            "transfer" => TxKind::Transfer,
            other => {
                return Err(LedgerError::InvalidTransaction(format!(
                    "corrupt kind {other:?}"
                )));
            }
        };
        let status = TxStatus::from_db(&status_s).ok_or_else(|| {
            LedgerError::InvalidTransaction(format!("corrupt status {status_s:?}"))
        })?;
        let value_ts: Timestamp = ts_s
            .parse()
            .map_err(|e: jiff::Error| LedgerError::InvalidTransaction(e.to_string()))?;
        let tx = transactions::TransactionRow {
            id: parse_id(&id_s)?,
            kind,
            status,
            value_ts,
            entry_id: entry_s.as_deref().map(parse_id).transpose()?,
            replaces: None,
            schedule_id: None,
            occurrence_date: None,
        };
        let amount = tx_amount(db, tx.entry_id)?;
        let payee = payee_s
            .as_deref()
            .map(|p| name_of(db, "parties", p))
            .transpose()?
            .flatten();
        let category = cat_s
            .as_deref()
            .map(|c| name_of(db, "categories", c))
            .transpose()?
            .flatten();
        list.push(TxListRow {
            tx,
            amount,
            payee,
            category,
        });
    }
    Ok(list)
}

/// The display amount of a transaction: the posting on a system (category-backing)
/// account; transfers fall back to the first posting.
fn tx_amount(db: &Db, entry_id: Option<EntityId>) -> Result<Option<Money>, LedgerError> {
    let Some(e) = entry_id else { return Ok(None) };
    let found = db.with_conn(|c| {
        let mut stmt = c.prepare(
            "SELECT p.amount_minor, p.currency FROM postings p
             JOIN accounts a ON a.id = p.account_id
             WHERE p.entry_id=?1 AND a.is_system=1 ORDER BY p.rowid LIMIT 1",
        )?;
        let hit = stmt
            .query_row([e.to_string()], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            })
            .optional()?;
        if hit.is_some() {
            return Ok(hit);
        }
        let mut stmt2 = c.prepare(
            "SELECT amount_minor, currency FROM postings WHERE entry_id=?1 ORDER BY rowid LIMIT 1",
        )?;
        Ok(stmt2
            .query_row([e.to_string()], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            })
            .optional()?)
    })?;
    found
        .map(|(minor, cur)| -> Result<Money, LedgerError> {
            let code = CurrencyCode::new(&cur)
                .map_err(|e| LedgerError::InvalidTransaction(e.to_string()))?;
            Ok(Money::new(minor, code))
        })
        .transpose()
}

/// Name of a catalog row (payee/category) — small helper so the list can join names.
fn name_of(db: &Db, table: &str, id: &str) -> Result<Option<String>, LedgerError> {
    let t = match table {
        "parties" | "categories" | "tags" => table,
        _ => {
            return Err(LedgerError::InvalidTransaction(format!(
                "bad table {table:?}"
            )));
        }
    };
    Ok(db.with_conn(|c| {
        Ok(
            c.query_row(&format!("SELECT name FROM {t} WHERE id=?1"), [id], |r| {
                r.get::<_, String>(0)
            })
            .optional()?,
        )
    })?)
}

/// Catalog snapshot for pickers (M3-51): categories, tags, parties (non-archived).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CatalogSnapshot {
    /// Categories (id + name).
    pub categories: Vec<(EntityId, String)>,
    /// Tags (id + name).
    pub tags: Vec<(EntityId, String)>,
    /// Parties/payees (id + name).
    pub parties: Vec<(EntityId, String)>,
}

/// Load the catalog snapshot.
pub fn catalog_snapshot(db: &Db) -> Result<CatalogSnapshot, LedgerError> {
    let cats = catalog::list_categories(db, false)?
        .into_iter()
        .map(|c| (c.id, c.name))
        .collect();
    let pick = |table: &str| -> Result<Vec<(EntityId, String)>, LedgerError> {
        Ok(catalog::list_simple(db, table, false)?
            .into_iter()
            .map(|(id, name, _archived)| (id, name))
            .collect())
    };
    Ok(CatalogSnapshot {
        categories: cats,
        tags: pick("tags")?,
        parties: pick("parties")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db() -> (tempfile::TempDir, Db) {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("app.db")).expect("open");
        (dir, db)
    }

    #[test]
    fn empty_profile_queries_return_empty_not_error() {
        let (_d, db) = temp_db();
        assert!(accounts_with_balances(&db, None).expect("q").is_empty());
        assert!(
            transactions_page(&db, &TxFilter::default(), 50, 0)
                .expect("q")
                .is_empty()
        );
        let snap = catalog_snapshot(&db).expect("snap");
        assert!(snap.categories.is_empty() && snap.tags.is_empty() && snap.parties.is_empty());
    }

    #[test]
    fn tx_filter_clamps_limit() {
        let (_d, db) = temp_db();
        // limit 0 / negative clamp to 1; huge clamps to 500 — no error on empty db
        assert!(transactions_page(&db, &TxFilter::default(), 0, -5).is_ok());
        assert!(transactions_page(&db, &TxFilter::default(), 99999, 0).is_ok());
    }

    /// M3-57 guard: the multi-dimension filter (accounts/statuses/payees/categories/
    /// tags/text + time range) composes correctly in SQL.
    #[test]
    fn tx_filter_multi_dimensions_compose() {
        let (_d, db) = temp_db();
        db.with_conn(|c| {
            c.execute(
                "INSERT INTO accounts (id,name,type,currency,archived,created_at) VALUES ('00000000-0000-7000-8000-0000000000a1','Wallet','asset','RON',0,'2026-01-01')",
                [],
            )?;
            c.execute(
                "INSERT INTO journal_entries (id,tx_id,kind,value_ts,booked_ts,prev_hash,hash,created_at)
                 VALUES ('00000000-0000-7000-8000-0000000000e1','00000000-0000-7000-8000-0000000000bb','entry','2026-10-05T10:00:00Z','2026-10-05T10:00:00Z','p','h','2026-10-05')",
                [],
            )?;
            c.execute(
                "INSERT INTO postings (id,entry_id,account_id,side,amount_minor,currency,prev_hash,hash)
                 VALUES ('00000000-0000-7000-8000-0000000000b1','00000000-0000-7000-8000-0000000000e1','00000000-0000-7000-8000-0000000000a1','debit',14250,'RON','p','h')",
                [],
            )?;
            c.execute(
                "INSERT INTO parties (id,name,archived,created_at) VALUES ('00000000-0000-7000-8000-0000000000aa','MegaMart',0,'2026-01-01')",
                [],
            )?;
            c.execute(
                "INSERT INTO categories (id,name,parent_id,account_id,archived,created_at) VALUES ('00000000-0000-7000-8000-0000000000cc','Groceries',NULL,'00000000-0000-7000-8000-0000000000a1',0,'2026-01-01')",
                [],
            )?;
            c.execute(
                "INSERT INTO tags (id,name,archived,created_at) VALUES ('00000000-0000-7000-8000-0000000000dd','food',0,'2026-01-01')",
                [],
            )?;
            c.execute(
                "INSERT INTO transactions (id,kind,status,value_ts,entry_ts,payee_id,category_id,note,entry_id,replaces,created_at)
                 VALUES ('00000000-0000-7000-8000-0000000000bb','expense','cleared','2026-10-05T10:00:00Z','2026-10-05T10:00:00Z','00000000-0000-7000-8000-0000000000aa','00000000-0000-7000-8000-0000000000cc','weekly shop','00000000-0000-7000-8000-0000000000e1',NULL,'2026-10-05')",
                [],
            )?;
            c.execute("INSERT INTO tx_tags (tx_id,tag_id) VALUES ('00000000-0000-7000-8000-0000000000bb','00000000-0000-7000-8000-0000000000dd')", [])?;
            Ok(())
        })
        .expect("seed");

        let all = transactions_page(&db, &TxFilter::default(), 50, 0).expect("page");
        assert_eq!(all.len(), 1);

        // matching dimensions (ids read back from the seeded rows)
        let payee = id_of(
            &db,
            "SELECT payee_id FROM transactions WHERE id='00000000-0000-7000-8000-0000000000bb'",
        );
        let cat = id_of(
            &db,
            "SELECT category_id FROM transactions WHERE id='00000000-0000-7000-8000-0000000000bb'",
        );
        let ok = transactions_page(
            &db,
            &TxFilter {
                statuses: vec![TxStatus::Cleared],
                payees: vec![payee],
                categories: vec![cat],
                tags: vec![id_tag(&db)],
                text: Some("weekly".into()),
                from_ts: Some("2026-10-01T00:00:00Z".parse().unwrap()),
                to_ts: Some("2026-11-01T00:00:00Z".parse().unwrap()),
                ..Default::default()
            },
            50,
            0,
        )
        .expect("page");
        assert_eq!(ok.len(), 1, "all dimensions match t1");

        // one wrong dimension excludes the row
        let miss = transactions_page(
            &db,
            &TxFilter {
                statuses: vec![TxStatus::Voided],
                ..Default::default()
            },
            50,
            0,
        )
        .expect("page");
        assert!(miss.is_empty());
        let miss = transactions_page(
            &db,
            &TxFilter {
                text: Some("no-such-text".into()),
                ..Default::default()
            },
            50,
            0,
        )
        .expect("page");
        assert!(miss.is_empty());
        let miss = transactions_page(
            &db,
            &TxFilter {
                to_ts: Some("2026-10-01T00:00:00Z".parse().unwrap()),
                ..Default::default()
            },
            50,
            0,
        )
        .expect("page");
        assert!(miss.is_empty(), "range end is exclusive");
    }

    fn id_of(db: &Db, sql: &str) -> EntityId {
        let s = db
            .with_conn(|c| Ok(c.query_row(sql, [], |r| r.get::<_, String>(0))?))
            .expect("id query");
        EntityId::from_str(&s).expect("id")
    }

    fn id_tag(db: &Db) -> EntityId {
        id_of(db, "SELECT id FROM tags WHERE name='food'")
    }
}
