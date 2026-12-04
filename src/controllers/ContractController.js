import { parseCurrencyInput } from "../utils/inputFormatters";
import { DOMAIN_EVENTS, domainEventBus } from "../patterns/DomainEventBus";
import { contractService } from "../services/contractService";

function reportObserverErrors(errors) {
  errors.forEach((error) => {
    console.error("Erro ao notificar observador de contratos:", error);
  });
}

export class ContractController {
  constructor({ service, events }) {
    this.service = service;
    this.events = events;
  }

  listContracts() {
    return this.service.listContracts();
  }

  listInstitutions() {
    return this.service.listInstitutions();
  }

  listProducts() {
    return this.service.listProducts();
  }

  listItemsByContract(contractId) {
    return this.service.listItemsByContract(contractId);
  }

  async saveContract({
    formData,
    contractId,
    items,
    originalItems,
  }) {
    const totalValue = parseCurrencyInput(formData.total_value);
    const institutionId = Number(formData.institution_id);
    if (!Number.isFinite(totalValue) || totalValue <= 0) {
      throw new Error("Informe um valor de contrato maior que zero.");
    }
    if (!Number.isInteger(institutionId) || institutionId <= 0) {
      throw new Error("Selecione a instituição contratante.");
    }
    if (!formData.start_date || !formData.end_date) {
      throw new Error("Informe as datas de início e término do contrato.");
    }
    if (formData.end_date <= formData.start_date) {
      throw new Error("A data de término deve ser posterior à data de início.");
    }

    const data = {
      institution_id: institutionId,
      total_value_cents: Math.round(totalValue * 100),
      start_date: formData.start_date,
      end_date: formData.end_date,
    };
    const action = contractId === null ? "created" : "updated";
    const savedContract = contractId === null
      ? await this.service.createContract(data)
      : await this.service.updateContract(contractId, data);
    const savedContractId = contractId ?? savedContract.id;

    const currentItemIds = new Set(
      items
        .filter((item) => Number.isInteger(item.id))
        .map((item) => item.id),
    );
    for (const item of originalItems) {
      if (!currentItemIds.has(item.id) && item.delivered_qtd === 0) {
        await this.service.deleteContractItem(item.id);
      }
    }
    for (const item of items) {
      const itemData = {
        contract_id: savedContractId,
        product: item.product,
        item_qtd: Number(item.item_qtd),
        delivered_qtd: Number(item.delivered_qtd),
        unit_price: Number(item.unit_price),
      };
      if (Number.isInteger(item.id)) {
        await this.service.updateContractItem(item.id, itemData);
      } else {
        await this.service.createContractItem(itemData);
      }
    }

    reportObserverErrors(this.events.publish(DOMAIN_EVENTS.CONTRACTS_CHANGED, {
      action,
      contractId: savedContractId,
    }));
    return { contractId: savedContractId, action };
  }
}

export const contractController = new ContractController({
  service: contractService,
  events: domainEventBus,
});
