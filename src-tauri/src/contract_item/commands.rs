use crate::application::state::ApplicationState;
use crate::auth::session::AuthState;
use crate::contract_item::model::{ContractItem, ContractItemData};
use crate::contract_item::service;
use crate::db;
use tauri::State;

#[tauri::command]
pub fn create_contract_item(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    data: ContractItemData,
) -> Result<ContractItem, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::create(&conn, data)
}

#[tauri::command]
pub fn update_contract_item(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
    data: ContractItemData,
) -> Result<ContractItem, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::update(&conn, id, data)
}

#[tauri::command]
pub fn delete_contract_item(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
) -> Result<(), String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::delete(&conn, id)
}

#[tauri::command]
pub fn get_contract_item(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
) -> Result<Option<ContractItem>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::get_by_id(&conn, id)
}

#[tauri::command]
pub fn list_contract_items(
    auth: State<AuthState>,
    app: State<ApplicationState>,
) -> Result<Vec<ContractItem>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::list_all(&conn)
}

#[tauri::command]
pub fn list_contract_items_by_contract(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    contract_id: i32,
) -> Result<Vec<ContractItem>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::list_by_contract(&conn, contract_id)
}
