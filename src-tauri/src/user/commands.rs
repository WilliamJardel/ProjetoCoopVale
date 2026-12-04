use crate::application::state::ApplicationState;
use crate::auth::session::{AuthState, Session};
use crate::user::model::User;
use crate::user::service;
use tauri::State;

#[tauri::command]
pub fn register_user(
    app: State<ApplicationState>,
    name: String,
    email: String,
    password: String,
) -> Result<i32, String> {
    let conn = app.connect()?;
    service::register(&conn, &name, &email, &password)
}

#[tauri::command]
pub fn authenticate_user(
    app: State<ApplicationState>,
    email: String,
    password: String,
) -> Result<bool, String> {
    let conn = app.connect()?;
    let user_opt = service::authenticate(&conn, &email, &password)?;
    Ok(user_opt.is_some())
}

#[tauri::command]
pub fn get_user(app: State<ApplicationState>, id: i32) -> Result<Option<User>, String> {
    let conn = app.connect()?;
    service::get_by_id(&conn, id)
}

#[tauri::command]
pub fn list_users(app: State<ApplicationState>) -> Result<Vec<User>, String> {
    let conn = app.connect()?;
    service::list_all(&conn)
}

#[tauri::command]
pub fn update_profile_name(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    name: String,
) -> Result<Session, String> {
    let active_session = auth.require_authenticated()?;
    let conn = app.connect()?;
    let updated_name = service::update_name(&conn, active_session.user_id, &name)?;

    let mut state = auth
        .0
        .lock()
        .map_err(|_| "Erro interno ao atualizar a sessão".to_string())?;
    let session = state
        .as_mut()
        .filter(|session| session.user_id == active_session.user_id)
        .ok_or_else(|| "A sessão expirou. Entre novamente.".to_string())?;
    session.name = updated_name;
    Ok(session.clone())
}

#[tauri::command]
pub fn change_password(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    current_password: String,
    new_password: String,
) -> Result<(), String> {
    let active_session = auth.require_authenticated()?;
    let conn = app.connect()?;
    service::change_password(
        &conn,
        active_session.user_id,
        &current_password,
        &new_password,
    )
}
