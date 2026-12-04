export class DashboardStrategy {
  createMetrics() {
    throw new Error("A estratégia do dashboard precisa implementar createMetrics().");
  }
}

export class OrganizarPorVendasStrategy extends DashboardStrategy {
  createMetrics(summary, formatCurrency) {
    return [
      {
        id: "open-contracts",
        className: "border-green",
        icon: "📄",
        title: "Contratos ativos",
        value: summary ? summary.finance.open_contracts_count : "—",
        description: "Não concluídos",
      },
      {
        id: "weekly-deliveries",
        className: "border-yellow",
        icon: "🚚",
        title: "Entregas da semana",
        value: summary ? summary.deliveries.total_count : "—",
        action: { type: "anchor", target: "entregas", label: "Ver entregas", color: "text-yellow" },
      },
      {
        id: "receivable",
        className: "border-green",
        icon: "💲",
        title: "A receber",
        value: summary
          ? formatCurrency(summary.finance.open_contracts_receivable_cents)
          : "—",
        description: "Contratos em aberto",
      },
      {
        id: "near-limit-contracts",
        className: "border-yellow",
        icon: "📅",
        title: "Contratos próximos do limite",
        value: summary ? summary.contracts_near_limit.length : "—",
        action: { type: "navigate", screen: "contratos", label: "Ver contratos", color: "text-yellow" },
      },
      {
        id: "pending-alerts",
        className: "border-green",
        icon: "⚠️",
        title: "Alertas pendentes",
        value: summary ? summary.alerts.length : "—",
        action: { type: "anchor", target: "alertas", label: "Ver alertas", color: "text-green" },
      },
    ];
  }
}

export class OrganizarPorDeliveriesStrategy extends DashboardStrategy {
  createMetrics(summary, formatCurrency) {
    const vendas = new OrganizarPorVendasStrategy();
    return vendas.createMetrics(summary, formatCurrency).sort((left, right) => {
      if (left.id === "weekly-deliveries") return -1;
      if (right.id === "weekly-deliveries") return 1;
      return 0;
    });
  }
}
