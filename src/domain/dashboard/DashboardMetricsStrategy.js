export class DashboardMetricsStrategy {
  constructor(key) {
    this.key = key;
  }

  calculate() {
    throw new Error("A estratégia deve implementar calculate(summary).");
  }
}

export class OperationalMetricsStrategy extends DashboardMetricsStrategy {
  constructor() {
    super("operations");
  }

  calculate(summary) {
    return Object.freeze({
      activeContracts: summary.finance.open_contracts_count,
      weeklyDeliveries: summary.deliveries.total_count,
      receivableCents: summary.finance.open_contracts_receivable_cents,
      nearLimitContracts: summary.contracts_near_limit.length,
      pendingAlerts: summary.alerts.length,
    });
  }
}

export class FinancialMetricsStrategy extends DashboardMetricsStrategy {
  constructor() {
    super("finance");
  }

  calculate(summary) {
    return Object.freeze({
      deliveredThisWeekCents: summary.finance.week_delivered_cents,
      openContracts: summary.finance.open_contracts_count,
      receivableCents: summary.finance.open_contracts_receivable_cents,
    });
  }
}
