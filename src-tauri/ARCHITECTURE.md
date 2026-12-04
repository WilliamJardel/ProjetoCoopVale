# Backend architecture

The existing domain modules remain the public organization of the backend, so the
Tauri command names and serialized payloads used by the React frontend stay
unchanged. Commands receive `ApplicationState` through Tauri `State`, obtain a
configured SQLite connection through its port, check authentication where
required, delegate to the module service, and return the service result.
Business validation and SQL remain outside command handlers.
The handler registry in `main.rs` is unchanged; the extra `State` arguments are
injected by Tauri and do not become frontend invoke parameters. Commands already
defined in source but not present in the registry remain unexposed.

The `application` module is the composition root and owns ports shared by the
modules. Its `ConnectionFactory` is dynamically injected through `ApplicationState`;
this makes the persistence adapter replaceable in the runtime and keeps commands
independent of how SQLite connections are configured. `Repository<Entity, Id>`
and `UseCase<Request, Response>` are the contracts for persistence and
application operations. The balance use case demonstrates runtime dependency
injection of these ports. Domain rules that do not need runtime replacement use
static dispatch.

## GoF patterns

| Pattern | Problem solved | Application and participants |
|---|---|---|
| **Adapter** | Keeps application code independent of SQLite connection setup and its initialization/seed steps. | `ConnectionFactory` is the port; `SqliteConnectionAdapter` adapts `db::connect`; `ApplicationState` injects the adapter into commands and `ContractBalanceUseCase`. |
| **Strategy** | Keeps the result/message calculation for invoice reconciliation replaceable, instead of embedding matching and divergence output in one conditional. | `InvoiceReconciliationStrategy` is the strategy contract; `InvoiceMatchStrategy` and `InvoiceDivergenceStrategy` are concrete strategies; `InvoiceCheck` delegates to `InvoiceCheckFactory`. |
| **Factory Method** | Centralizes construction of reconciliation behavior for an invoice status, keeping callers independent of concrete strategy types. | `InvoiceStrategyFactory::create` is the factory method; `InvoiceCheckFactory` implements it and chooses based on `InvoiceStatus`; the returned `Box<dyn InvoiceReconciliationStrategy>` supports runtime selection. |
| **Observer** | Allows post-operation observers (audit, notifications, metrics) without coupling delivery/payment services to each reaction. | `DomainEventPublisher` and `DomainEventObserver` are contracts; `EventPublisher` stores subscribers; `AuditObserver` records event details to the application log; delivery/payment commands publish typed `DomainEvent`s after the service commits. |

Repository and use-case contracts use traits; SQLite repositories implement the
repository contracts for contract/payment lookup, and `ContractBalanceUseCase`
implements the use-case contract with injected connection and repository ports.
Trait objects are used at composition points (connection factory, event
observers, use case, and reconciliation policy) where runtime replacement or
multiple implementations are useful. Existing per-domain CRUD service functions
continue to use static module dispatch and explicit `&Connection` parameters.

## Class diagram

```mermaid
classDiagram
direction LR

class ApplicationState {
  +Arc~dyn ConnectionFactory~ connections
  +Arc~dyn DomainEventPublisher~ events
  +Arc~dyn UseCase~ contract_balance
  +new() Result
  +connect() Result~Connection,String~
}
class DbModule {
  <<SQLite persistence>>
  +connect() Result~Connection~
  +init(connection) Result
  +create_tables(connection) Result
}
class AuthState {
  +Mutex~Option~Session~~ session
  +require_authenticated() Result~Session,String~
}
class LoginAttempts {
  -Mutex~HashMap~String,Attempt~~ attempts
  +check(email) Result
  +register_failure(email) Result
  +reset(email) Result
}
class ConnectionFactory {
  <<interface>>
  +open() Result~Connection~
}
class DeliveryData {
  +i32 contract_item_id
  +i64 solicited_quantity
  +i64 delivered_qtd
  +NaiveDate delivery_date
  +String note
  +DeliveryStatus status
}
class SqliteConnectionAdapter {
  +open() Result~Connection~
}
class PaymentData {
  +i32 contract_id
  +i64 amount_cents
  +NaiveDate payment_date
  +String note
}
class Repository {
  <<interface>>
  +find_by_id(connection, id) Result~Option~Entity~~
}
class InvoiceData {
  +String number
  +i64 amount_cents
  +NaiveDate issue_date
}
class UseCase {
  <<interface>>
  +execute(request) Result~Response,Error~
}
class ProductData {
  +String name
  +String measurement_unit
  +String category
  +i64 reference_price_cents
}
class SqliteContractRepository {
  +find_by_id(connection, id) Result~Option~Contract~~
}
class SqlitePaymentRepository {
  +find_by_id(connection, id) Result~Option~Payment~~
  +sum_by_contract(connection, id, exclude) Result~i64~
}
class PaymentRepositoryPort {
  <<interface>>
  +sum_by_contract(connection, id, exclude) Result~i64~
}
class ContractBalanceUseCase {
  -ConnectionFactory connections
  -Repository~Contract,i32~ contracts
  -PaymentRepositoryPort payments
  +new(connections, contracts, payments)
  +execute(contract_id) Result~ContractBalance,String~
}
class DomainEvent {
  <<enum>>
  DeliveryCreated
  DeliveryUpdated
  DeliveryDeleted
  PaymentCreated
  PaymentUpdated
  PaymentDeleted
}
class DomainEventObserver {
  <<interface>>
  +on_event(event)
}
class DomainEventPublisher {
  <<interface>>
  +publish(event) Result
}
class EventPublisher {
  -Mutex~Vec~Observer~~ observers
  +subscribe(observer) Result
  +publish(event) Result
}
class AuditObserver {
  +on_event(event)
}
class InvoiceReconciliationStrategy {
  <<interface>>
  +evaluate(invoice) InvoiceCheck
}
class InvoiceMatchStrategy {
  +evaluate(invoice) InvoiceCheck
}
class InvoiceDivergenceStrategy {
  +evaluate(invoice) InvoiceCheck
}
class InvoiceCheckFactory {
  +create(status) Box~dyn InvoiceReconciliationStrategy~
}
class InvoiceStrategyFactory {
  <<interface>>
  +create(status) Box~dyn InvoiceReconciliationStrategy~
}

class AuthCommands {
  <<Tauri commands>>
  +login(email, password) Result~Session,String~
  +logout() Result
  +current_session() Result~Option~Session~,String~
  +is_authenticated() Result~bool,String~
}
class UserCommands {
  <<Tauri commands>>
  +register_user(name, email, password)
  +authenticate_user(email, password)
  +get_user(id)
  +list_users()
  +update_profile_name(name)
  +change_password(current, new)
}
class InstitutionCommands {
  <<Tauri commands>>
  +create_institution(institution)
  +update_institution(institution)
  +delete_institution(id)
  +get_institution(id)
  +list_institutions()
}
class ContractCommands {
  <<Tauri commands>>
  +create_contract(data)
  +update_contract(id, data)
  +list_contracts()
}
class ContractItemCommands {
  <<Tauri commands>>
  +create_contract_item(data)
  +update_contract_item(id, data)
  +delete_contract_item(id)
  +get_contract_item(id)
  +list_contract_items()
  +list_contract_items_by_contract(id)
}
class DeliveryCommands {
  <<Tauri commands>>
  +create_delivery(data)
  +update_delivery(id, data)
  +delete_delivery(id)
  +get_delivery(id)
  +list_deliveries()
  +list_deliveries_by_contract(id)
}
class PaymentCommands {
  <<Tauri commands>>
  +create_payment(data)
  +update_payment(id, data)
  +delete_payment(id)
  +get_payment(id)
  +list_payments()
  +list_payments_by_contract(id)
  +get_contract_balance(id)
}
class InvoiceCommands {
  <<Tauri commands>>
  +register_invoice(payment_id, data)
  +update_invoice(payment_id, data)
  +remove_invoice(payment_id)
  +get_invoice(payment_id)
  +list_invoices(status)
  +list_invoices_by_contract(id)
}
class ProductCommands {
  <<Tauri commands>>
  +create_product(data)
  +update_product(id, data)
  +deactivate_product(id)
  +get_product(id)
  +list_products()
}
class DashboardCommands {
  <<Tauri commands>>
  +get_dashboard_summary()
}
class DomainServiceModules {
  <<service modules>>
  +auth::service::login(connection, attempts, email, password)
  +contract::service CRUD/list
  +contractItem::service CRUD/list
  +delivery::service CRUD/list
  +payment::service CRUD/list
  +invoice::service CRUD/list
  +institution::service CRUD/list
  +product::service CRUD/list
  +user::service CRUD/profile/password
  +dashboard::service::get_summary(connection, date)
}

class User {
  +Option~i32~ id
  +String name
  +String email
  -String password
  +Option~String~ created_at
  +new(name, email, password)
  +verify_password(password) bool
}
class Session {
  +i32 user_id
  +String name
  +String email
  +String logged_in_at
}
class Institution {
  +Option~i32~ id
  +String name
  +String cnpj
  +InstitutionType institution_type
  +Option~String~ telephone
  +Option~String~ location
}
class InstitutionType {
  <<enum>>
  Publica
  Privada
}
class Contract {
  +i32 id
  +i32 institution_id
  +i64 total_value_cents
  +NaiveDate start_date
  +NaiveDate end_date
  +ContractStatus status
  +is_near_expiration(today) bool
}
class ContractData {
  +i32 institution_id
  +i64 total_value_cents
  +NaiveDate start_date
  +NaiveDate end_date
}
class ContractStatus {
  <<enum>>
  EmAndamento
  QuaseFinalizando
  Concluido
}
class Product {
  +i32 id
  +String name
  +String measurement_unit
  +String category
  +i64 reference_price_cents
  +Status status
}
class Status {
  <<enum>>
  Ativo
  Desativado
}
class ContractItem {
  +i32 id
  +Option~i32~ contract_id
  +Product product
  +i32 item_qtd
  +i32 delivered_qtd
  +i64 unit_price
  +calcular_valor_total_item() Option~i64~
  +calcular_saldo_item() Option~i64~
  +registrar_entrega(qtd) Result
}
class ContractItemData {
  +i32 contract_id
  +Product product
  +i32 item_qtd
  +i32 delivered_qtd
  +i64 unit_price
}
class Delivery {
  +i32 id
  +ContractItem contract_item
  +i64 solicited_quantity
  +i64 delivered_qtd
  +NaiveDate delivery_date
  +String note
  +DeliveryStatus status
  +Contract contract
}
class DeliveryStatus {
  <<enum>>
  Pendente
  Entregue
}
class Payment {
  +i32 id
  +i32 contract_id
  +i64 amount_cents
  +NaiveDate payment_date
  +String note
}
class ContractBalance {
  +i32 contract_id
  +i64 total_value_cents
  +i64 total_paid_cents
  +i64 remaining_cents
  +calculate(contract, total_paid) ContractBalance
}
class Invoice {
  +i32 payment_id
  +i32 contract_id
  +i64 payment_amount_cents
  +NaiveDate payment_date
  +Option~String~ number
  +Option~i64~ amount_cents
  +Option~NaiveDate~ issue_date
  +InvoiceStatus status
  +difference_cents() Option~i64~
}
class InvoiceCheck {
  +Invoice invoice
  +bool matches
  +i64 difference_cents
  +String message
  +from_invoice(invoice) InvoiceCheck
}
class InvoiceStatus {
  <<enum>>
  Pendente
  Conferida
  Divergente
}
class DashboardSummary {
  +NaiveDate reference_date
  +NaiveDate week_start
  +NaiveDate week_end
  +WeeklyDeliveries deliveries
  +FinanceSummary finance
  +Vec~NearLimitContract~ contracts_near_limit
  +Vec~DashboardAlert~ alerts
}
class WeeklyDeliveries {
  +i64 total_count
  +Vec~DailyDeliveries~ by_day
}
class FinanceSummary {
  +i64 week_delivered_cents
  +i64 open_contracts_receivable_cents
  +i64 open_contracts_count
}
class NearLimitContract {
  +i32 contract_id
  +String institution_name
  +i64 total_value_cents
  +i64 remaining_value_cents
  +f64 remaining_percent
}
class DashboardAlert {
  +AlertKind kind
  +AlertSeverity severity
  +i32 contract_id
  +String message
}
class AlertKind {
  <<enum>>
  ContractExpiring
  ContractOverdue
  PendingPayment
}
class AlertSeverity {
  <<enum>>
  Critical
  Warning
}

ConnectionFactory <|.. SqliteConnectionAdapter
SqliteConnectionAdapter ..> DbModule : delegates
Repository <|.. SqliteContractRepository
Repository <|.. SqlitePaymentRepository
PaymentRepositoryPort <|.. SqlitePaymentRepository
UseCase <|.. ContractBalanceUseCase
DomainEventObserver <|.. AuditObserver
DomainEventPublisher <|.. EventPublisher
InvoiceReconciliationStrategy <|.. InvoiceMatchStrategy
InvoiceReconciliationStrategy <|.. InvoiceDivergenceStrategy
InvoiceStrategyFactory <|.. InvoiceCheckFactory
ApplicationState o-- ConnectionFactory : injects
ApplicationState *-- EventPublisher
ApplicationState o-- UseCase : contract_balance
AuthCommands --> AuthState
AuthCommands --> LoginAttempts
UserCommands --> AuthState
ContractBalanceUseCase --> ConnectionFactory
ContractBalanceUseCase --> Repository : Contract lookup
ContractBalanceUseCase --> PaymentRepositoryPort
ContractBalanceUseCase --> ContractBalance
SqliteContractRepository --> Contract
SqlitePaymentRepository --> Payment
EventPublisher o-- DomainEventObserver : subscribers
EventPublisher ..> DomainEvent : publishes
AuditObserver ..> DomainEvent : logs
DeliveryCommands ..> ApplicationState
PaymentCommands ..> ApplicationState
DeliveryCommands ..> DomainServiceModules
PaymentCommands ..> DomainServiceModules
InvoiceCommands ..> ApplicationState
InvoiceCommands ..> DomainServiceModules
ContractCommands ..> ApplicationState
ContractItemCommands ..> ApplicationState
InstitutionCommands ..> ApplicationState
ProductCommands ..> ApplicationState
DashboardCommands ..> ApplicationState
UserCommands ..> ApplicationState
AuthCommands ..> ApplicationState
DeliveryCommands ..> DomainEventPublisher : publishes after success
PaymentCommands ..> DomainEventPublisher : publishes after success
DomainServiceModules ..> Repository : module repositories
DomainServiceModules ..> Contract
DomainServiceModules ..> ContractItem
DomainServiceModules ..> Delivery
DomainServiceModules ..> Payment
DomainServiceModules ..> Invoice
DomainServiceModules ..> Institution
DomainServiceModules ..> Product
DomainServiceModules ..> User
DomainServiceModules ..> DashboardSummary
InvoiceCheckFactory ..> InvoiceReconciliationStrategy : selects
InvoiceCheckFactory ..> InvoiceStatus
InvoiceCheck ..> InvoiceStrategyFactory : delegates
InvoiceCheck ..> Invoice
ContractItem *-- Product
Delivery *-- ContractItem
Delivery --> Contract
Payment --> Contract
Invoice --> Payment
Contract --> Institution
ContractItemData --> Product
DashboardSummary *-- WeeklyDeliveries
DashboardSummary *-- FinanceSummary
DashboardSummary o-- NearLimitContract
DashboardSummary o-- DashboardAlert
DashboardAlert --> AlertKind
DashboardAlert --> AlertSeverity
UserCommands ..> Session
AuthCommands ..> Session
ContractCommands ..> ContractData
DeliveryCommands ..> DeliveryData
PaymentCommands ..> PaymentData
InvoiceCommands ..> InvoiceData
ProductCommands ..> ProductData
```
