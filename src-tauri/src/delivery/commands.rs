use crate::application::events::DomainEvent;
use crate::application::state::ApplicationState;
use crate::auth::session::AuthState;
use crate::delivery::model::{Delivery, DeliveryData};
use crate::delivery::service;
use tauri::State;

#[tauri::command]
pub fn create_delivery(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    data: DeliveryData,
) -> Result<Delivery, String> {
    auth.require_authenticated()?;
    let mut conn = app.connect()?;
    let delivery = service::create(&mut conn, data)?;
    app.events.publish(DomainEvent::DeliveryCreated {
        delivery_id: delivery.id,
    })?;
    Ok(delivery)
}

#[tauri::command]
pub fn update_delivery(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
    data: DeliveryData,
) -> Result<Delivery, String> {
    auth.require_authenticated()?;
    let mut conn = app.connect()?;
    let delivery = service::update(&mut conn, id, data)?;
    app.events.publish(DomainEvent::DeliveryUpdated {
        delivery_id: delivery.id,
    })?;
    Ok(delivery)
}

#[tauri::command]
pub fn delete_delivery(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
) -> Result<(), String> {
    auth.require_authenticated()?;
    let mut conn = app.connect()?;
    service::delete(&mut conn, id)?;
    app.events
        .publish(DomainEvent::DeliveryDeleted { delivery_id: id })
}

#[tauri::command]
pub fn get_delivery(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
) -> Result<Option<Delivery>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::get_by_id(&conn, id)
}

#[tauri::command]
pub fn list_deliveries(
    auth: State<AuthState>,
    app: State<ApplicationState>,
) -> Result<Vec<Delivery>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::list_all(&conn)
}

#[tauri::command]
pub fn list_deliveries_by_contract(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    contract_id: i32,
) -> Result<Vec<Delivery>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::list_by_contract(&conn, contract_id)
}
