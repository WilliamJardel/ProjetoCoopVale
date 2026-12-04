use crate::application::state::ApplicationState;
use crate::auth::session::AuthState;
use crate::institution::model::Institution;
use crate::institution::service;
use tauri::State;

#[tauri::command]
pub fn create_institution(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    institution: Institution,
) -> Result<Institution, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::create(&conn, institution)
}

#[tauri::command]
pub fn update_institution(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    institution: Institution,
) -> Result<Institution, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::update(&conn, institution)
}

#[tauri::command]
pub fn delete_institution(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
) -> Result<(), String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::delete(&conn, id)
}

#[tauri::command]
pub fn get_institution(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
) -> Result<Option<Institution>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::get_by_id(&conn, id)
}

#[tauri::command]
pub fn list_institutions(
    auth: State<AuthState>,
    app: State<ApplicationState>,
) -> Result<Vec<Institution>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::list_all(&conn)
}
