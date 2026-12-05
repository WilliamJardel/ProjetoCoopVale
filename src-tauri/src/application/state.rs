use crate::application::events::{AuditObserver, DomainEventPublisher, EventPublisher};
use crate::application::ports::{ConnectionFactory, UseCase};
use crate::contract::model::Contract;
use crate::contract::repository::SqliteContractRepository;
use crate::db::SqliteConnectionAdapter;
use crate::payment::model::ContractBalance;
use crate::payment::repository::{PaymentRepositoryPort, SqlitePaymentRepository};
use crate::payment::service::ContractBalanceUseCase;
use std::sync::Arc;

pub struct ApplicationState {
    pub connections: Arc<dyn ConnectionFactory>,
    pub events: Arc<dyn DomainEventPublisher>,
    pub contract_balance: Arc<dyn UseCase<i32, ContractBalance, Error = String>>,
}

impl ApplicationState {
    pub fn new() -> Result<Self, String> {
        let connections: Arc<dyn ConnectionFactory> = Arc::new(SqliteConnectionAdapter);
        let contracts: Arc<dyn crate::application::ports::Repository<Contract, i32>> =
            Arc::new(SqliteContractRepository);
        let payments: Arc<dyn PaymentRepositoryPort> = Arc::new(SqlitePaymentRepository);
        let contract_balance: Arc<dyn UseCase<i32, ContractBalance, Error = String>> =
            Arc::new(ContractBalanceUseCase::new(
                Arc::clone(&connections),
                contracts,
                payments,
            ));

        let publisher = Arc::new(EventPublisher::new());
        publisher.subscribe(Arc::new(AuditObserver))?;
        let events: Arc<dyn DomainEventPublisher> = publisher;

        Ok(Self {
            connections,
            events,
            contract_balance,
        })
    }

    pub fn connect(&self) -> Result<rusqlite::Connection, String> {
        self.connections
            .open()
            .map_err(crate::db::error_message)
    }
}
