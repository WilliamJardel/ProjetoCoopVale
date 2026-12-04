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
    pub fn subscribe(&self, observer: Arc<dyn DomainEventObserver>) -> Result<(), String> {
        self.observers
            .lock()
            .map_err(|_| "Não foi possível registrar o observador de eventos".to_string())?
            .push(observer);
        Ok(())
    }
}

impl DomainEventPublisher for EventPublisher {
    fn publish(&self, event: DomainEvent) -> Result<(), String> {
        let observers = self
            .observers
            .lock()
            .map_err(|_| "Não foi possível publicar o evento de domínio".to_string())?
            .clone();
        for observer in observers.iter() {
            observer.on_event(&event);
        }
        Ok(())
    }
}

pub struct AuditObserver;

impl DomainEventObserver for AuditObserver {
    fn on_event(&self, event: &DomainEvent) {
        eprintln!("coopvale domain event: {event:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct CountingObserver(AtomicUsize);

    impl DomainEventObserver for CountingObserver {
        fn on_event(&self, _: &DomainEvent) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn publisher_notifies_each_subscriber() {
        let publisher = EventPublisher::default();
        let observer = Arc::new(CountingObserver(AtomicUsize::new(0)));
        publisher.subscribe(observer.clone()).unwrap();

        publisher
            .publish(DomainEvent::PaymentCreated { payment_id: 7 })
            .unwrap();

        assert_eq!(observer.0.load(Ordering::SeqCst), 1);
    }
}
