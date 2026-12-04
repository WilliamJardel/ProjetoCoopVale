export class ContractItemDecorator {
  constructor(item) {
    this.item = item;
  }

  get totalValueCents() {
    return Number(this.item.item_qtd) * Number(this.item.unit_price);
  }

  get remainingValueCents() {
    return (
      Number(this.item.item_qtd) - Number(this.item.delivered_qtd)
    ) * Number(this.item.unit_price);
  }
}
