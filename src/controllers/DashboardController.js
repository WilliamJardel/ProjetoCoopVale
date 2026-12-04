import {
  DashboardMetricsStrategy,
  FinancialMetricsStrategy,
  OperationalMetricsStrategy,
} from "../domain/dashboard/DashboardMetricsStrategy";
import { dashboardService } from "../services/dashboardService";

export class DashboardController {
  constructor({
    service,
    strategies = [
      new OperationalMetricsStrategy(),
      new FinancialMetricsStrategy(),
    ],
  }) {
    if (!strategies.every((strategy) => strategy instanceof DashboardMetricsStrategy)) {
      throw new TypeError("Todas as métricas devem implementar DashboardMetricsStrategy.");
    }
    this.service = service;
    this.strategies = [...strategies];
  }

  async loadSummary() {
    const summary = await this.service.getSummary();
    const metrics = Object.fromEntries(
      this.strategies.map((strategy) => [
        strategy.key,
        strategy.calculate(summary),
      ]),
    );
    return Object.freeze({ summary, metrics: Object.freeze(metrics) });
  }
}

export const dashboardController = new DashboardController({
  service: dashboardService,
});
