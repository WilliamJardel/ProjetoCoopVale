use crate::application::events::{AuditObserver, DomainEventPublisher, EventPublisher};
use crate::application::ports::ConnectionFactory;
use crate::application::ports::UseCase;
use crate::contract::repository::SqliteContractRepository;
use crate::db::SqliteConnectionAdapter;
use crate::payment::model::ContractBalance;
use crate::payment::repository::SqlitePaymentRepository;
use crate::payment::service::ContractBalanceUseCase;
use std::sync::Arc;

pub struct ApplicationState {
    pub connections: Arc<dyn ConnectionFactory>,
    pub events: Arc<dyn DomainEventPublisher>,
    pub contract_balance: Arc<dyn UseCase<i32, ContractBalance, Error = String> + Send + Sync>,
}

impl ApplicationState {
    pub fn new() -> Result<Self, String> {
        let publisher = Arc::new(EventPublisher::default());
        publisher.subscribe(Arc::new(AuditObserver))?;
        let events: Arc<dyn DomainEventPublisher> = publisher;
        let connections: Arc<dyn ConnectionFactory> = Arc::new(SqliteConnectionAdapter);
        let contracts = Arc::new(SqliteContractRepository);
        let payments = Arc::new(SqlitePaymentRepository);
        Ok(Self {
            contract_balance: Arc::new(ContractBalanceUseCase::new(
                connections.clone(),
                contracts,
                payments,
            )),
            connections,
            events,
        })
    }

    pub fn connect(&self) -> Result<rusqlite::Connection, String> {
        self.connections.open().map_err(crate::db::error_message)
    }
}
