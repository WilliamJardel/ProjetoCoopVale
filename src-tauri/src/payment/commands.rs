use crate::application::events::DomainEvent;
use crate::application::state::ApplicationState;
use crate::auth::session::AuthState;
use crate::payment::model::{ContractBalance, Payment, PaymentData};
use crate::payment::service;
use tauri::State;

#[tauri::command]
pub fn create_payment(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    data: PaymentData,
) -> Result<Payment, String> {
    auth.require_authenticated()?;
    let mut conn = app.connect()?;
    let payment = service::create(&mut conn, data)?;
    app.events.publish(DomainEvent::PaymentCreated {
        payment_id: payment.id,
    })?;
    Ok(payment)
}

#[tauri::command]
pub fn update_payment(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
    data: PaymentData,
) -> Result<Payment, String> {
    auth.require_authenticated()?;
    let mut conn = app.connect()?;
    let payment = service::update(&mut conn, id, data)?;
    app.events.publish(DomainEvent::PaymentUpdated {
        payment_id: payment.id,
    })?;
    Ok(payment)
}

#[tauri::command]
pub fn delete_payment(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
) -> Result<(), String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::delete(&conn, id)?;
    app.events
        .publish(DomainEvent::PaymentDeleted { payment_id: id })
}

#[tauri::command]
pub fn get_payment(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    id: i32,
) -> Result<Option<Payment>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::get_by_id(&conn, id)
}

#[tauri::command]
pub fn list_payments(
    auth: State<AuthState>,
    app: State<ApplicationState>,
) -> Result<Vec<Payment>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::list_all(&conn)
}

#[tauri::command]
pub fn list_payments_by_contract(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    contract_id: i32,
) -> Result<Vec<Payment>, String> {
    auth.require_authenticated()?;
    let conn = app.connect()?;
    service::list_by_contract(&conn, contract_id)
}

#[tauri::command]
pub fn get_contract_balance(
    auth: State<AuthState>,
    app: State<ApplicationState>,
    contract_id: i32,
) -> Result<ContractBalance, String> {
    auth.require_authenticated()?;
    app.contract_balance.execute(contract_id)
}
