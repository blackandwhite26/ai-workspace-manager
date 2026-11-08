use crate::clock::Clock;
use crate::error::{CoreError, CoreResult};
use crate::ids::new_id;
use crate::repo::providers;
use crate::repo::workspaces::{self, NewWorkspace, Workspace};
use crate::store::Store;
use crate::validation;
use rusqlite::Connection;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterInput {
    pub name: String,
    pub provider_id: String,
    pub chrome_profile_directory: String,
    pub chrome_profile_name: Option<String>,
    pub account_label: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInput {
    pub name: String,
    pub provider_id: String,
    pub account_label: Option<String>,
}

fn require_provider(conn: &Connection, provider_id: &str) -> CoreResult<()> {
    if providers::list(conn)?.iter().any(|p| p.id == provider_id) {
        Ok(())
    } else {
        Err(CoreError::Validation(crate::validation::ValidationError {
            field: "provider",
            reason: "is not a known provider",
        }))
    }
}

/// Registers a discovered Chrome profile as a workspace. One active workspace per profile.
pub fn register(store: &Store, clock: &dyn Clock, input: RegisterInput) -> CoreResult<Workspace> {
    let name = validation::entity_name(&input.name)?;
    let directory =
        validation::chrome_profile_directory(&input.chrome_profile_directory)?.to_owned();
    let label = validation::optional_label(input.account_label.as_deref())?;
    let profile_name = validation::optional_label(input.chrome_profile_name.as_deref())?;
    let now = clock.now();
    let id = new_id();

    store.with_conn(|conn| {
        require_provider(conn, &input.provider_id)?;
        let tx = conn.transaction()?;
        if let Some(existing) = workspaces::find_by_profile(&tx, &directory)? {
            return Err(CoreError::Conflict(format!(
                "Chrome profile '{directory}' is already assigned to the workspace '{}'",
                existing.name
            )));
        }
        workspaces::insert(
            &tx,
            &NewWorkspace {
                id: &id,
                name: &name,
                provider_id: &input.provider_id,
                account_label: label.as_deref(),
                chrome_profile_directory: &directory,
                chrome_profile_name: profile_name.as_deref(),
                now: &now,
            },
        )?;
        let saved = workspaces::get(&tx, &id)?.expect("row exists after insert");
        tx.commit()?;
        Ok(saved)
    })
}

pub fn list(store: &Store) -> CoreResult<Vec<Workspace>> {
    store.with_conn(|c| workspaces::list_active(c))
}

pub fn update(
    store: &Store,
    clock: &dyn Clock,
    id: &str,
    input: UpdateInput,
) -> CoreResult<Workspace> {
    let name = validation::entity_name(&input.name)?;
    let label = validation::optional_label(input.account_label.as_deref())?;
    let now = clock.now();
    store.with_conn(|conn| {
        require_provider(conn, &input.provider_id)?;
        let changed =
            workspaces::update(conn, id, &name, &input.provider_id, label.as_deref(), &now)?;
        if changed == 0 {
            return Err(CoreError::NotFound(format!("workspace {id}")));
        }
        Ok(workspaces::get(conn, id)?.expect("row exists after update"))
    })
}
