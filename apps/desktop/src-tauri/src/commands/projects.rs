use crate::error::CommandError;
use awm_core::clock::SystemClock;
use awm_core::repo::activity::ActivityEvent;
use awm_core::repo::notes::Note;
use awm_core::repo::projects::{Project, ProjectFilter, ProjectListItem};
use awm_core::service::notes::NoteInput;
use awm_core::service::projects::{
    ActiveProject, CreateProjectInput, ProjectOverview, UpdateProjectInput,
};
use awm_core::service::{handoff, notes, projects};
use awm_core::Store;
use tauri::State;

type Res<T> = Result<T, CommandError>;

#[tauri::command]
pub fn list_projects(
    filter: Option<ProjectFilter>,
    store: State<'_, Store>,
) -> Res<Vec<ProjectListItem>> {
    Ok(projects::list(&store, &filter.unwrap_or_default())?)
}

#[tauri::command]
pub fn get_project(id: String, store: State<'_, Store>) -> Res<Project> {
    Ok(projects::get(&store, &id)?)
}

#[tauri::command]
pub fn create_project(input: CreateProjectInput, store: State<'_, Store>) -> Res<Project> {
    Ok(projects::create(&store, &SystemClock, input)?)
}

#[tauri::command]
pub fn update_project(
    id: String,
    input: UpdateProjectInput,
    store: State<'_, Store>,
) -> Res<Project> {
    Ok(projects::update(&store, &SystemClock, &id, input)?)
}

#[tauri::command]
pub fn set_project_status(id: String, status: String, store: State<'_, Store>) -> Res<Project> {
    Ok(projects::set_status(&store, &SystemClock, &id, &status)?)
}

#[tauri::command]
pub fn restore_project(id: String, store: State<'_, Store>) -> Res<Project> {
    Ok(projects::restore(&store, &SystemClock, &id)?)
}

#[tauri::command]
pub fn delete_project(id: String, store: State<'_, Store>) -> Res<()> {
    Ok(projects::delete(&store, &SystemClock, &id)?)
}

#[tauri::command]
pub fn set_active_project(
    workspace_id: String,
    project_id: Option<String>,
    store: State<'_, Store>,
) -> Res<ActiveProject> {
    Ok(projects::set_active(
        &store,
        &SystemClock,
        &workspace_id,
        project_id.as_deref(),
    )?)
}

#[tauri::command]
pub fn get_project_overview(id: String, store: State<'_, Store>) -> Res<ProjectOverview> {
    Ok(projects::overview(&store, &id)?)
}

#[tauri::command]
pub fn get_project_history(
    id: String,
    limit: Option<u32>,
    store: State<'_, Store>,
) -> Res<Vec<ActivityEvent>> {
    Ok(projects::history(&store, &id, limit.unwrap_or(50))?)
}

#[tauri::command]
pub fn get_handoff_context(project_id: String, store: State<'_, Store>) -> Res<String> {
    Ok(handoff::handoff_context(&store, &project_id)?)
}

#[tauri::command]
pub fn list_notes(project_id: String, store: State<'_, Store>) -> Res<Vec<Note>> {
    Ok(notes::list(&store, &project_id)?)
}

#[tauri::command]
pub fn create_note(project_id: String, input: NoteInput, store: State<'_, Store>) -> Res<Note> {
    Ok(notes::create(&store, &SystemClock, &project_id, input)?)
}

#[tauri::command]
pub fn update_note(id: String, input: NoteInput, store: State<'_, Store>) -> Res<Note> {
    Ok(notes::update(&store, &SystemClock, &id, input)?)
}

#[tauri::command]
pub fn delete_note(id: String, store: State<'_, Store>) -> Res<()> {
    Ok(notes::delete(&store, &id)?)
}
