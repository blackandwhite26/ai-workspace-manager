use crate::error::CoreResult;
use crate::repo::providers::{self, Provider};
use crate::store::Store;

pub fn list(store: &Store) -> CoreResult<Vec<Provider>> {
    store.with_conn(|c| providers::list(c))
}
