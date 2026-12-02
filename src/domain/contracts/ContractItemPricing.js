export class ItemPrice {
  calculateCents(item) {
    if (!Number.isSafeInteger(item.unit_price) || item.unit_price < 0) {
      throw new RangeError("O preço unitário do item deve ser válido.");
    }
    return item.unit_price;
  }
}

export class PriceDecorator {
  constructor(price) {
    this.price = price;
  }

  calculateCents(item) {
    return this.price.calculateCents(item);
  }
}

export class QuantityDecorator extends PriceDecorator {
  calculateCents(item) {
    if (!Number.isSafeInteger(item.item_qtd) || item.item_qtd < 0) {
      throw new RangeError("A quantidade do item deve ser válida.");
    }
    const total = super.calculateCents(item) * item.item_qtd;
    if (!Number.isSafeInteger(total)) {
      throw new RangeError("O valor total do item excede o limite numérico.");
    }
    return total;
  }
}

export class PercentageAdjustmentDecorator extends PriceDecorator {
  constructor(price, field, direction) {
    super(price);
    if (direction !== -1 && direction !== 1) {
      throw new RangeError("A direção do ajuste deve ser -1 ou 1.");
    }
    this.field = field;
    this.direction = direction;
  }

  calculateCents(item) {
    const percentage = item[this.field] ?? 0;
    if (!Number.isFinite(percentage) || percentage < 0 || percentage > 100) {
      throw new RangeError(`O percentual ${this.field} deve estar entre 0 e 100.`);
    }
    const adjusted = super.calculateCents(item) *
      (1 + (percentage / 100) * this.direction);
    if (!Number.isSafeInteger(Math.round(adjusted))) {
      throw new RangeError("O valor ajustado do item excede o limite numérico.");
    }
    return Math.round(adjusted);
  }
}

const defaultAdjustments = Object.freeze([
  Object.freeze({ field: "discount_percent", direction: -1 }),
  Object.freeze({ field: "tax_percent", direction: 1 }),
]);

export function calculateContractItemTotalCents(item, adjustments = defaultAdjustments) {
  const price = adjustments.reduce(
    (currentPrice, adjustment) => new PercentageAdjustmentDecorator(
      currentPrice,
      adjustment.field,
      adjustment.direction,
    ),
    new QuantityDecorator(new ItemPrice()),
  );
  return price.calculateCents(item);
}
