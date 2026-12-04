export const PRODUCT_CATEGORIES = [
  { value: "graos_cereais", label: "Grãos e Cereais" },
  { value: "hortifruti", label: "Hortifrúti" },
  { value: "raizes_tuberculos", label: "Raízes e Tubérculos" },
  { value: "laticinios", label: "Laticínios" },
  { value: "granja_ovos", label: "Granja e Ovos" },
  { value: "polpas_derivados", label: "Polpas e Derivados" },
  { value: "temperos_ervas", label: "Temperos e Ervas" },
  { value: "outros", label: "Outros" },
];

export const PRODUCT_UNITS = [
  { value: "kg", label: "Quilograma (kg)", symbol: "kg" },
  { value: "g", label: "Grama (g)", symbol: "g" },
  { value: "l", label: "Litro (L)", symbol: "L" },
  { value: "ml", label: "Mililitro (mL)", symbol: "mL" },
  { value: "un", label: "Unidade (un)", symbol: "un" },
  { value: "dz", label: "Dúzia (dz)", symbol: "dz" },
  { value: "cx", label: "Caixa (cx)", symbol: "cx" },
  { value: "sc", label: "Saca (sc)", symbol: "sc" },
  { value: "mc", label: "Maço (mç)", symbol: "mç" },
  { value: "bdj", label: "Bandeja (bdj)", symbol: "bdj" },
];

const categoryLabels = new Map(
  PRODUCT_CATEGORIES.map(({ value, label }) => [value, label]),
);
const unitSymbols = new Map(
  PRODUCT_UNITS.map(({ value, symbol }) => [value, symbol]),
);

export const productCategoryLabel = (category) =>
  categoryLabels.get(category) ?? category ?? "";

export const productUnitSymbol = (unit) =>
  unitSymbols.get(unit) ?? unit ?? "";
