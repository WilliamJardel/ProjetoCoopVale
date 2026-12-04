# Diagrama de classes

O bloco abaixo usa PlantUML e não contém declarações `package`. No frontend,
mostra apenas as telas principais e as interfaces TypeScript; os tipos do
backend e as relações entre módulos também estão representados. Cores e
estereótipos destacam os participantes dos padrões GoF.

```plantuml
@startuml
title Diagrama de classes - CoopVale
top to bottom direction

skinparam class {
  BackgroundColor<<observer>> #FFF2CC
  BorderColor<<observer>> #B8860B
  BackgroundColor<<subject>> #FFF2CC
  BorderColor<<subject>> #B8860B
  BackgroundColor<<iterator>> #DDEBF7
  BorderColor<<iterator>> #2F75B5
  BackgroundColor<<aggregate>> #DDEBF7
  BorderColor<<aggregate>> #2F75B5
  BackgroundColor<<decorator>> #E2F0D9
  BorderColor<<decorator>> #548235
  BackgroundColor<<strategy>> #FCE4D6
  BorderColor<<strategy>> #C65911
  BackgroundColor<<concrete_strategy>> #FCE4D6
  BorderColor<<concrete_strategy>> #C65911
}

' Telas principais do frontend
class Login <<tela>>
class Dashboard <<tela>>
class Contratos <<tela>>
class Financeiro <<tela>>
class CadastrarInstituicao <<tela>>
class Relatorios <<tela>>
class NotasFiscais <<tela>>
class Produtos <<tela>>
class Entregas <<tela>>
class Perfil <<tela>>

interface AuthSessionDTO {
  +user_id: number
  +name: string
  +email: string
  +logged_in_at: string
}

' Interfaces TypeScript preservadas em src/reference/backend/types
interface LegacySession {
  +user_id: number
  +name: string
  +email: string
  +logged_in_at: string
}
interface LegacyInstitution {
  +id: number?
  +name: string
  +cnpj: string
  +institution_type: string
  +telephone: string?
  +location: string?
}
interface LegacyProduct {
  +id: number
  +name: string
  +measurement_unit: string
  +category: string
  +reference_price_cents: number
  +status: string
}
interface LegacyContractItem {
  +id: number
  +contract_id: number?
  +item_qtd: number
  +delivered_qtd: number
  +unit_price: number
}
interface LegacyContract {
  +id: number
  +institution_id: number
  +total_value_cents: number
  +start_date: string
  +end_date: string
  +status: string
}
interface BackendDelivery {
  +id: number
  +solicited_quantity: number
  +delivered_qtd: number
  +delivery_date: string
  +note: string
  +status: string
}
interface LegacyDeliveryData {
  +contract_item_id: number
  +solicited_quantity: number
  +delivered_qtd: number
  +delivery_date: string
  +note: string
  +status: string
}
interface LegacyDelivery {
  +id: number
  +displayId: string
  +date: string
  +contract: string
  +institutionId: number
  +institution: string
  +product: string
  +unit: string
  +quantity: number
  +deliveredQuantity: number
  +contractItemId: number
  +note: string
  +status: LegacyDeliveryStatus
}
class LegacyDeliveryStatus <<type alias>> {
  Pendente
  Entregue
}

AuthSessionDTO ..> Session
LegacySession ..> Session
LegacyContractItem ..> LegacyProduct
BackendDelivery ..> LegacyContractItem
BackendDelivery ..> LegacyContract
LegacyDeliveryData ..> LegacyDeliveryStatus
LegacyDelivery ..> LegacyDeliveryStatus

' Padrão Observer
class Observer <<observer>> {
  +update(notification)
}
class NotificadorVencimento <<subject>> {
  +attach(observer)
  +detach(observer)
  +notify(notification)
}
NotificadorVencimento "1" o-- "0..*" Observer
Contratos ..> NotificadorVencimento
note right of Observer
  O componente de notificacoes instancia
  o observador; componentes de apoio
  foram omitidos desta vista.
end note

' Padrão Iterator
class ContractIterator <<iterator>> {
  -contracts: Contract[]
  -index: number
  +next()
}
class ContractCollection <<aggregate>> {
  -contracts: Contract[]
  +length
  +iterator(): ContractIterator
  +filter(predicate)
  +map(callback)
}
ContractCollection o-- ContractIterator : cria ao iterar
Contratos ..> ContractCollection : percorre contratos

' Padrão Decorator
class ContractItemDecorator <<decorator>> {
  -item: ContractItem
  +totalValueCents
  +remainingValueCents
}
ContractItemDecorator o-- ContractItem : envolve item base
ContractItemDecorator "0..1" o-- "0..1" ContractItemDecorator : encadeamento recursivo
Contratos ..> ContractItemDecorator : decora exibicao
note right of ContractItemDecorator
  A autoassociacao destaca a recursividade
  do padrao Decorator. A implementacao atual
  envolve ContractItem, mas ainda nao permite
  encadear outros decoradores.
end note

' Padrão Strategy
abstract class DashboardStrategy <<strategy>> {
  +createMetrics(summary, formatCurrency)
}
class OrganizarPorVendasStrategy <<concrete_strategy>> {
  +createMetrics(summary, formatCurrency)
}
Dashboard ..> DashboardStrategy : usa estrategia
class OrganizarPorDeliveriesStrategy <<concrete_strategy>> {
  +createMetrics(summary, formatCurrency)
}
DashboardStrategy <|-- OrganizarPorVendasStrategy
DashboardStrategy <|-- OrganizarPorDeliveriesStrategy
note right of DashboardStrategy
  DashboardStrategy define o contrato
  do algoritmo; OrganizarPorVendasStrategy
  fornece a estrategia de vendas atualmente usada.
  OrganizarPorDeliveriesStrategy organiza os indicadores pela entrega.
end note

' Tipos do backend: autenticação e usuário
class User {
  +id: i32?
  +name: String
  +email: String
  +password: String
  +created_at: String?
  +verify_password(raw_password)
}
class Session {
  +user_id: i32
  +name: String
  +email: String
  +logged_in_at: String
}
class AuthState {
  +session: Session?
  +require_authenticated()
}
class LoginAttempts {
  +check(email)
  +register_failure(email)
  +reset(email)
}

' Tipos do backend: instituições, contratos e produtos
class Institution {
  +id: i32?
  +name: String
  +cnpj: String
  +institution_type: InstitutionType
  +telephone: String?
  +location: String?
}
enum InstitutionType {
  Publica
  Privada
}
class Contract {
  +id: i32
  +institution_id: i32
  +total_value_cents: i64
  +start_date: NaiveDate
  +end_date: NaiveDate
  +status: ContractStatus
  +is_near_expiration(today)
}
class ContractData {
  +institution_id: i32
  +total_value_cents: i64
  +start_date: NaiveDate
  +end_date: NaiveDate
}
enum ContractStatus {
  EmAndamento
  QuaseFinalizando
  Concluido
}
class Product {
  +id: i32
  +name: String
  +measurement_unit: String
  +category: String
  +reference_price_cents: i64
  +status: Status
}
class ProductData {
  +name: String
  +measurement_unit: String
  +category: String
  +reference_price_cents: i64
}
enum Status {
  Ativo
  Desativado
}
class ContractItem {
  +id: i32
  +contract_id: i32?
  +product: Product
  +item_qtd: i32
  +delivered_qtd: i32
  +unit_price: i64
  +calcular_valor_total_item()
  +calcular_saldo_item()
  +registrar_entrega(qtd)
}
class ContractItemData {
  +contract_id: i32
  +product: Product
  +item_qtd: i32
  +delivered_qtd: i32
  +unit_price: i64
}

' Tipos do backend: entregas e comprovantes
class Delivery {
  +id: i32
  +contract_item: ContractItem
  +solicited_quantity: i64
  +delivered_qtd: i64
  +delivery_date: NaiveDate
  +note: String
  +status: DeliveryStatus
  +contract: Contract
}
class DeliveryData {
  +contract_item_id: i32
  +solicited_quantity: i64
  +delivered_qtd: i64
  +delivery_date: NaiveDate
  +note: String
  +status: DeliveryStatus
}
enum DeliveryStatus {
  Pendente
  Entregue
}
class Proof {
  +id: i32
  +delivery_id: i32
  +file_name: String
  +mime_type: String?
  +size_bytes: i64
  +created_at: String
}
class ProofData {
  +delivery_id: i32
  +file_name: String
  +mime_type: String?
  +content: Bytes
}
class ProofFile {
  +proof: Proof
  +content: Bytes
}
class DeliveryProofStatus {
  +delivery: Delivery
  +proofs: Proof[]
  +status_message: String
}

' Tipos do backend: pagamentos e notas fiscais
class Payment {
  +id: i32
  +contract_id: i32
  +amount_cents: i64
  +payment_date: NaiveDate
  +note: String
}
class PaymentData {
  +contract_id: i32
  +amount_cents: i64
  +payment_date: NaiveDate
  +note: String
}
class ContractBalance {
  +contract_id: i32
  +total_value_cents: i64
  +total_paid_cents: i64
  +remaining_cents: i64
  +calculate(contract, total_paid_cents)
}
class Invoice {
  +payment_id: i32
  +contract_id: i32
  +payment_amount_cents: i64
  +payment_date: NaiveDate
  +number: String?
  +amount_cents: i64?
  +issue_date: NaiveDate?
  +status: InvoiceStatus
  +difference_cents()
}
class InvoiceData {
  +number: String
  +amount_cents: i64
  +issue_date: NaiveDate
}
enum InvoiceStatus {
  Pendente
  Conferida
  Divergente
}
class InvoiceCheck {
  +invoice: Invoice
  +matches: bool
  +difference_cents: i64
  +message: String
  +from_invoice(invoice)
}

' Tipos do backend: dashboard
class DashboardSummary {
  +reference_date: NaiveDate
  +week_start: NaiveDate
  +week_end: NaiveDate
  +deliveries: WeeklyDeliveries
  +finance: FinanceSummary
  +contracts_near_limit: NearLimitContract[]
  +alerts: DashboardAlert[]
}
class WeeklyDeliveries {
  +total_count: i64
  +by_day: DailyDeliveries[]
}
class DailyDeliveries {
  +date: NaiveDate
  +count: i64
}
class FinanceSummary {
  +week_delivered_cents: i64
  +open_contracts_receivable_cents: i64
  +open_contracts_count: i64
}
class NearLimitContract {
  +contract_id: i32
  +institution_name: String
  +total_value_cents: i64
  +remaining_value_cents: i64
  +remaining_percent: f64
}
enum AlertKind {
  ContractExpiring
  ContractOverdue
  PendingPayment
}
enum AlertSeverity {
  Critical
  Warning
}
class DashboardAlert {
  +kind: AlertKind
  +severity: AlertSeverity
  +contract_id: i32
  +message: String
}
class DailyDeliveryRow {
  +date: NaiveDate
  +count: i64
}
class OpenReceivableRow {
  +contracts_count: i64
  +receivable_cents: i64
}
class ContractProgressRow {
  +contract_id: i32
  +institution_name: String
  +total_value_cents: i64
  +remaining_value_cents: i64
}
class ContractPaymentRow {
  +contract_id: i32
  +institution_name: String
  +delivered_value_cents: i64
  +paid_cents: i64
}
class ContractWithInstitution {
  +contract: Contract
  +institution_name: String
}

' Trait padrão da biblioteca Rust
interface FromStr {
  +from_str(value)
}
ContractStatus ..|> FromStr
InstitutionType ..|> FromStr
Status ..|> FromStr
DeliveryStatus ..|> FromStr
InvoiceStatus ..|> FromStr

' Relacionamentos entre os modelos
AuthState *-- Session
Institution "1" --> "0..*" Contract : institution_id
Contract "1" --> "0..*" ContractItem : contract_id
Product "1" --> "0..*" ContractItem
ContractItem "1" --> "0..*" Delivery
Contract "1" --> "0..*" Delivery
Contract "1" --> "0..*" Payment : contract_id
Payment "1" --> "0..1" Invoice : payment_id
ContractBalance ..> Contract : contract_id
Delivery "1" --> "0..*" Proof : delivery_id
ProofFile *-- Proof
DeliveryProofStatus *-- Delivery
DeliveryProofStatus o-- Proof
InvoiceCheck *-- Invoice
DashboardSummary *-- WeeklyDeliveries
DashboardSummary *-- FinanceSummary
DashboardSummary o-- NearLimitContract
DashboardSummary o-- DashboardAlert
WeeklyDeliveries o-- DailyDeliveries
DashboardAlert ..> AlertKind
DashboardAlert ..> AlertSeverity
ContractWithInstitution *-- Contract

' Correspondência dos tipos legados com os modelos Rust ativos
LegacyInstitution ..> Institution : schema equivalente
LegacyProduct ..> Product : schema equivalente
LegacyContractItem ..> ContractItem : schema equivalente
LegacyContract ..> Contract : schema equivalente

' Módulos Rust representados como módulos, não como tipos de domínio
class TauriRuntime <<module>>
class Database <<module>>
class AuthCommands <<module>>
class AuthService <<module>>
class UserCommands <<module>>
class UserService <<module>>
class UserRepository <<module>>
class InstitutionCommands <<module>>
class InstitutionService <<module>>
class InstitutionRepository <<module>>
class ContractCommands <<module>>
class ContractService <<module>>
class ContractRepository <<module>>
class ContractItemCommands <<module>>
class ContractItemService <<module>>
class ContractItemRepository <<module>>
class DeliveryCommands <<module>>
class DeliveryService <<module>>
class DeliveryRepository <<module>>
class ProofCommands <<module>>
class ProofService <<module>>
class ProofRepository <<module>>
class PaymentCommands <<module>>
class PaymentService <<module>>
class PaymentRepository <<module>>
class InvoiceCommands <<module>>
class InvoiceService <<module>>
class InvoiceRepository <<module>>
class ProductCommands <<module>>
class ProductService <<module>>
class ProductRepository <<module>>
class DashboardCommands <<module>>
class DashboardService <<module>>
class DashboardRepository <<module>>

TauriRuntime ..> AuthState
TauriRuntime ..> LoginAttempts
TauriRuntime ..> AuthCommands
TauriRuntime ..> UserCommands
AuthCommands ..> AuthService
AuthCommands ..> AuthState
AuthCommands ..> LoginAttempts
AuthService ..> UserService
UserCommands ..> UserService
UserService ..> UserRepository
InstitutionCommands ..> InstitutionService
InstitutionService ..> InstitutionRepository
ContractCommands ..> ContractService
ContractService ..> ContractRepository
ContractItemCommands ..> ContractItemService
ContractItemService ..> ContractItemRepository
DeliveryCommands ..> DeliveryService
DeliveryService ..> DeliveryRepository
ProofCommands ..> ProofService
ProofService ..> ProofRepository
PaymentCommands ..> PaymentService
PaymentService ..> PaymentRepository
InvoiceCommands ..> InvoiceService
InvoiceService ..> InvoiceRepository
ProductCommands ..> ProductService
ProductService ..> ProductRepository
DashboardCommands ..> DashboardService
DashboardService ..> DashboardRepository
UserRepository ..> Database
InstitutionRepository ..> Database
ContractRepository ..> Database
ContractItemRepository ..> Database
DeliveryRepository ..> Database
ProofRepository ..> Database
PaymentRepository ..> Database
InvoiceRepository ..> Database
ProductRepository ..> Database
DashboardRepository ..> Database

' Chamadas das telas para os comandos Tauri
Login ..> AuthCommands
Login ..> UserCommands
Dashboard ..> DashboardCommands
Contratos ..> ContractCommands
Contratos ..> ContractItemCommands
Contratos ..> InstitutionCommands
Contratos ..> ProductCommands
Financeiro ..> ContractCommands
Financeiro ..> PaymentCommands
CadastrarInstituicao ..> InstitutionCommands
Relatorios ..> ContractCommands
Relatorios ..> DeliveryCommands
Relatorios ..> PaymentCommands
Relatorios ..> InvoiceCommands
Relatorios ..> ProductCommands
Relatorios ..> InstitutionCommands
NotasFiscais ..> InvoiceCommands
NotasFiscais ..> ContractCommands
NotasFiscais ..> PaymentCommands
NotasFiscais ..> InstitutionCommands
Produtos ..> ProductCommands
Entregas ..> DeliveryCommands
Entregas ..> ContractCommands
Entregas ..> ContractItemCommands
Entregas ..> InstitutionCommands
Perfil ..> UserCommands
Perfil ..> AuthCommands
@enduml
```

O código do projeto não declara traits próprios. `FromStr` aparece como
interface porque os enums de status implementam esse trait da biblioteca
padrão do Rust. Os módulos `commands`, `service` e `repository` foram marcados
como módulos para distingui-los dos tipos de domínio. As interfaces legadas
estão identificadas pelo prefixo `Legacy`.
