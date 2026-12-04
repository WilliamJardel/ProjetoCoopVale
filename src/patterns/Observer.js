export class Observer {
  constructor(onUpdate) {
    if (typeof onUpdate !== "function") {
      throw new TypeError("Observer precisa receber uma função de atualização.");
    }
    this.onUpdate = onUpdate;
  }

  update(notification) {
    this.onUpdate(notification);
  }
}

export class NotificadorVencimento {
  constructor() {
    this.observers = new Set();
  }

  attach(observer) {
    if (!observer || typeof observer.update !== "function") {
      throw new TypeError("O observador precisa implementar update().");
    }

    this.observers.add(observer);
    return () => this.detach(observer);
  }

  detach(observer) {
    this.observers.delete(observer);
  }

  notify(notification) {
    for (const observer of this.observers) {
      observer.update(notification);
    }
  }
}

export const notificadorVencimento = new NotificadorVencimento();
