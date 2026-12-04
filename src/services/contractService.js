import { invoke } from "@tauri-apps/api/core";

export const contractService = {
  listContracts: () => invoke("list_contracts"),
  listInstitutions: () => invoke("list_institutions"),
  listProducts: () => invoke("list_products"),
  listItemsByContract: (contractId) =>
    invoke("list_contract_items_by_contract", { contractId }),
  createContract: (data) => invoke("create_contract", { data }),
  updateContract: (id, data) => invoke("update_contract", { id, data }),
  createContractItem: (data) => invoke("create_contract_item", { data }),
  updateContractItem: (id, data) =>
    invoke("update_contract_item", { id, data }),
  deleteContractItem: (id) => invoke("delete_contract_item", { id }),
};
