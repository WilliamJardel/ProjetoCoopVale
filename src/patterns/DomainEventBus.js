const observersByEvent = new WeakMap();

export const DOMAIN_EVENTS = Object.freeze({
  CONTRACTS_CHANGED: "contracts.changed",
});

export class DomainEventBus {
  constructor() {
    observersByEvent.set(this, new Map());
  }

  subscribe(eventName, observer) {
    if (typeof observer !== "function") {
      throw new TypeError("O observador deve ser uma função.");
    }

    const observers = observersByEvent.get(this);
    const subscribers = observers.get(eventName) ?? new Set();
    subscribers.add(observer);
    observers.set(eventName, subscribers);

    return () => {
      subscribers.delete(observer);
      if (subscribers.size === 0) observers.delete(eventName);
    };
  }

  publish(eventName, event) {
    const subscribers = observersByEvent.get(this).get(eventName);
    const errors = [];
    for (const observer of [...(subscribers ?? [])]) {
      try {
        observer(event);
      } catch (error) {
        errors.push(error);
      }
    }
    return errors;
  }
}

export const domainEventBus = new DomainEventBus();
