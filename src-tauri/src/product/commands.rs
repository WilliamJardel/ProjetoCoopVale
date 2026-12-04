use crate::application::state::ApplicationState;
use crate::auth::session::AuthState;
use crate::product::model::{Product, ProductData};
use crate::product::service;
use tauri::State;

#[tauri::command]
pub fn create_product(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    data: ProductData,
) -> Result<Product, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::create(&conn, data)
}

#[tauri::command]
pub fn update_product(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
    data: ProductData,
) -> Result<Product, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::update(&conn, id, data)
}

#[tauri::command]
pub fn deactivate_product(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
) -> Result<Product, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::deactivate(&conn, id)
}

#[tauri::command]
pub fn get_product(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
) -> Result<Option<Product>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::get_by_id(&conn, id)
}

#[tauri::command]
pub fn list_products(
    auth: State<AuthState>,
    app: State<ApplicationState>,
) -> Result<Vec<Product>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::list_all(&conn)
}
