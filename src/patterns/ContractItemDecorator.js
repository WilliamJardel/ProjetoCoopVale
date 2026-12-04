export class ContractItemDecorator {
  constructor(item) {
    if (!item) {
      throw new TypeError("O decorador precisa envolver um item de contrato.");
    }
    this.item = item;
  }

  get baseItem() {
    if (this.item instanceof ContractItemDecorator) {
      return this.item.baseItem;
    }
    return this.item;
  }

  get totalValueCents() {
    const item = this.baseItem;
    return Number(item.item_qtd) * Number(item.unit_price);
  }

  get remainingValueCents() {
    const item = this.baseItem;
    return (
      Number(item.item_qtd) - Number(item.delivered_qtd)
    ) * Number(item.unit_price);
  }
}
