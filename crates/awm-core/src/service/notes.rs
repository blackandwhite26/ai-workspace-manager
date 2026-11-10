use crate::clock::Clock;
use crate::domain::NoteKind;
use crate::error::{CoreError, CoreResult};
use crate::ids::new_id;
use crate::repo::notes::{self, Note};
use crate::repo::projects;
use crate::store::Store;
use crate::validation::{self, invalid_value};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteInput {
    pub kind: String,
    pub body_md: String,
}

pub fn list(store: &Store, project_id: &str) -> CoreResult<Vec<Note>> {
    store.with_conn(|c| {
        projects::get(c, project_id)?
            .ok_or_else(|| CoreError::NotFound(format!("project {project_id}")))?;
        notes::list(c, project_id)
    })
}

pub fn create(
    store: &Store,
    clock: &dyn Clock,
    project_id: &str,
    input: NoteInput,
) -> CoreResult<Note> {
    let kind = NoteKind::parse(&input.kind).ok_or_else(|| invalid_value("note kind"))?;
    validation::note_body(&input.body_md)?;
    let (id, now) = (new_id(), clock.now());
    store.with_conn(|conn| {
        let tx = conn.transaction()?;
        projects::get(&tx, project_id)?
            .ok_or_else(|| CoreError::NotFound(format!("project {project_id}")))?;
        notes::insert(&tx, &id, project_id, kind.as_str(), &input.body_md, &now)?;
        let saved = notes::get(&tx, &id)?.expect("row exists after insert");
        tx.commit()?;
        Ok(saved)
    })
}

pub fn update(store: &Store, clock: &dyn Clock, id: &str, input: NoteInput) -> CoreResult<Note> {
    let kind = NoteKind::parse(&input.kind).ok_or_else(|| invalid_value("note kind"))?;
    validation::note_body(&input.body_md)?;
    let now = clock.now();
    store.with_conn(|conn| {
        if notes::update(conn, id, kind.as_str(), &input.body_md, &now)? == 0 {
            return Err(CoreError::NotFound(format!("note {id}")));
        }
        Ok(notes::get(conn, id)?.expect("row exists after update"))
    })
}

pub fn delete(store: &Store, id: &str) -> CoreResult<()> {
    store.with_conn(|conn| {
        if notes::delete(conn, id)? == 0 {
            return Err(CoreError::NotFound(format!("note {id}")));
        }
        Ok(())
    })
}
