// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-model queries for the screens (M3-D) — the app-services api the UI calls
//! (RULE-UI-004). The SQL itself lives in `bookkeepy-ledger::api::queries` (S3: the
//! ledger owns the tables); this module only wraps with AppError mapping.

use bookkeepy_ledger::api::queries as lq;
use bookkeepy_storage::Db;
use jiff::Timestamp;

use super::app::AppError;

pub use lq::{AccountBalanceRow, CatalogSnapshot, TxFilter, TxListRow};

/// Accounts with balances (M3-38).
pub fn accounts_with_balances(
    db: &Db,
    as_of: Option<Timestamp>,
) -> Result<Vec<AccountBalanceRow>, AppError> {
    Ok(lq::accounts_with_balances(db, as_of)?)
}

/// One page of the transactions list (M3-41).
pub fn transactions_page(
    db: &Db,
    filter: &TxFilter,
    limit: i64,
    offset: i64,
) -> Result<Vec<TxListRow>, AppError> {
    Ok(lq::transactions_page(db, filter, limit, offset)?)
}

/// Catalog snapshot for pickers (M3-51).
pub fn catalog_snapshot(db: &Db) -> Result<CatalogSnapshot, AppError> {
    Ok(lq::catalog_snapshot(db)?)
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
}
