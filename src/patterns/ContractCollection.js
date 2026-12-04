export class ContractIterator {
  constructor(contracts) {
    this.contracts = contracts;
    this.index = 0;
  }

  next() {
    if (this.index >= this.contracts.length) {
      return { value: undefined, done: true };
    }

    return { value: this.contracts[this.index++], done: false };
  }

  [Symbol.iterator]() {
    return this;
  }
}

export class ContractCollection {
  constructor(contracts = []) {
    if (!Array.isArray(contracts)) {
      throw new TypeError("A coleção de contratos precisa ser uma lista.");
    }
    this.contracts = [...contracts];
  }

  get length() {
    return this.contracts.length;
  }

  [Symbol.iterator]() {
    return new ContractIterator(this.contracts);
  }

  filter(predicate) {
    const filtered = [];
    for (const contract of this) {
      if (predicate(contract)) filtered.push(contract);
    }
    return new ContractCollection(filtered);
  }

  map(callback) {
    const mapped = [];
    let index = 0;
    for (const contract of this) {
      mapped.push(callback(contract, index++));
    }
    return mapped;
  }
}
