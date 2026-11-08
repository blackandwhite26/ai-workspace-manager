use crate::clock::Clock;
use crate::error::CoreResult;
use crate::repo::settings::{self, Setting};
use crate::store::Store;
use crate::validation;

pub fn get(store: &Store, key: &str) -> CoreResult<Option<Setting>> {
    validation::setting_key(key)?;
    store.with_conn(|c| settings::get(c, key))
}

/// Saves a user-chosen value. Values written here are `local`; imports use a separate path (US-0904).
pub fn set(store: &Store, clock: &dyn Clock, key: &str, value_json: &str) -> CoreResult<Setting> {
    validation::setting_key(key)?;
    validation::json_value(value_json)?;
    let now = clock.now();
    store.with_conn(|c| {
        let tx = c.transaction()?;
        settings::upsert(&tx, key, value_json, "local", &now)?;
        let saved = settings::get(&tx, key)?.expect("row exists after upsert");
        tx.commit()?;
        Ok(saved)
    })
}
