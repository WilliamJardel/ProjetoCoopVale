use crate::application::state::ApplicationState;
use crate::auth::session::AuthState;
use crate::dashboard::model::DashboardSummary;
use crate::dashboard::service;
use chrono::Local;
use tauri::State;

#[tauri::command]
pub fn get_dashboard_summary(
    auth: State<AuthState>,
    app: State<ApplicationState>,
) -> Result<DashboardSummary, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::get_summary(&conn, Local::now().date_naive())
}
