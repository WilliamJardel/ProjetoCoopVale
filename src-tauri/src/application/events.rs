use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainEvent {
    DeliveryCreated { delivery_id: i32 },
    DeliveryUpdated { delivery_id: i32 },
    DeliveryDeleted { delivery_id: i32 },
    PaymentCreated { payment_id: i32 },
    PaymentUpdated { payment_id: i32 },
    PaymentDeleted { payment_id: i32 },
}

pub trait DomainEventObserver: Send + Sync {
    fn on_event(&self, event: &DomainEvent);
}

pub trait DomainEventPublisher: Send + Sync {
    fn publish(&self, event: DomainEvent) -> Result<(), String>;
}

#[derive(Default)]
pub struct EventPublisher {
    observers: Mutex<Vec<Arc<dyn DomainEventObserver>>>,
}

impl EventPublisher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(&self, observer: Arc<dyn DomainEventObserver>) -> Result<(), String> {
        self.observers
            .lock()
            .map_err(|_| "Erro interno ao registrar observador de eventos".to_string())?
            .push(observer);
        Ok(())
    }
}

impl DomainEventPublisher for EventPublisher {
    fn publish(&self, event: DomainEvent) -> Result<(), String> {
        let observers = self
            .observers
            .lock()
            .map_err(|_| "Erro interno ao publicar evento".to_string())?
            .clone();
        for observer in observers {
            observer.on_event(&event);
        }
        Ok(())
    }
}

pub struct AuditObserver;

impl DomainEventObserver for AuditObserver {
    fn on_event(&self, event: &DomainEvent) {
        eprintln!("Evento de domínio: {event:?}");
    }
}
