use crate::application::state::ApplicationState;
use crate::auth::rate_limit::LoginAttempts;
use crate::auth::service;
use crate::auth::session::{AuthState, Session};
use tauri::State;

#[tauri::command]
pub fn login(
    email: String,
    password: String,
    app: State<ApplicationState>,
    auth_state: State<AuthState>,
    login_attempts: State<LoginAttempts>,
) -> Result<Session, String> {
    let conn = app.connect()?;
    let session = service::login(&conn, &login_attempts, &email, &password)?;

    *auth_state
        .0
        .lock()
        .map_err(|_| "Erro interno ao atualizar a sessão".to_string())? = Some(session.clone());
    Ok(session)
}

#[tauri::command]
pub fn logout(auth_state: State<AuthState>) -> Result<(), String> {
    *auth_state
        .0
        .lock()
        .map_err(|_| "Erro interno ao encerrar a sessão".to_string())? = None;
    Ok(())
}

#[tauri::command]
pub fn current_session(auth_state: State<AuthState>) -> Result<Option<Session>, String> {
    Ok(auth_state
        .0
        .lock()
        .map_err(|_| "Erro interno ao verificar a sessão".to_string())?
        .clone())
}

#[tauri::command]
pub fn is_authenticated(auth_state: State<AuthState>) -> Result<bool, String> {
    Ok(auth_state
        .0
        .lock()
        .map_err(|_| "Erro interno ao verificar a sessão".to_string())?
        .is_some())
}
