const collections = new WeakMap();

export class ContractCollection {
  constructor(contracts = []) {
    collections.set(this, Object.freeze([...contracts]));
    Object.freeze(this);
  }

  *[Symbol.iterator]() {
    yield* collections.get(this);
  }

  filter(predicate) {
    const matches = [];
    for (const contract of this) {
      if (predicate(contract)) matches.push(contract);
    }
    return new ContractCollection(matches);
  }

  paginate(page, pageSize) {
    if (!Number.isInteger(page) || page < 1) {
      throw new RangeError("A página deve ser um inteiro positivo.");
    }
    if (!Number.isInteger(pageSize) || pageSize < 1) {
      throw new RangeError("O tamanho da página deve ser um inteiro positivo.");
    }

    const contracts = collections.get(this);
    const totalPages = Math.ceil(contracts.length / pageSize);
    const start = (page - 1) * pageSize;

    return Object.freeze({
      items: Object.freeze(contracts.slice(start, start + pageSize)),
      page,
      pageSize,
      totalItems: contracts.length,
      totalPages,
    });
  }

  toArray() {
    return [...collections.get(this)];
  }
}
