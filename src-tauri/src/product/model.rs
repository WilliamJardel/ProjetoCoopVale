use rusqlite::{types::Type, Error, Result, Row};
use serde::{de::Error as DeserializeError, Deserialize, Deserializer, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ProductCategory {
    #[serde(rename = "graos_cereais")]
    GrainsAndCereals,
    #[serde(rename = "hortifruti")]
    Horticulture,
    #[serde(rename = "raizes_tuberculos")]
    RootsAndTubers,
    #[serde(rename = "laticinios")]
    Dairy,
    #[serde(rename = "granja_ovos")]
    PoultryAndEggs,
    #[serde(rename = "polpas_derivados")]
    PulpAndDerivatives,
    #[serde(rename = "temperos_ervas")]
    HerbsAndSpices,
    #[serde(rename = "outros")]
    Other,
}

impl ProductCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::GrainsAndCereals => "graos_cereais",
            Self::Horticulture => "hortifruti",
            Self::RootsAndTubers => "raizes_tuberculos",
            Self::Dairy => "laticinios",
            Self::PoultryAndEggs => "granja_ovos",
            Self::PulpAndDerivatives => "polpas_derivados",
            Self::HerbsAndSpices => "temperos_ervas",
            Self::Other => "outros",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::GrainsAndCereals => "Grãos e Cereais",
            Self::Horticulture => "Hortifrúti",
            Self::RootsAndTubers => "Raízes e Tubérculos",
            Self::Dairy => "Laticínios",
            Self::PoultryAndEggs => "Granja e Ovos",
            Self::PulpAndDerivatives => "Polpas e Derivados",
            Self::HerbsAndSpices => "Temperos e Ervas",
            Self::Other => "Outros",
        }
    }
}

impl FromStr for ProductCategory {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match normalize_legacy_value(value).as_str() {
            "arroz" | "feijao" | "milho" | "graos" | "grao" | "cereais" | "graos e cereais"
            | "graos_cereais" => Ok(Self::GrainsAndCereals),
            "hortifruti" | "hortifrutis" | "fruta" | "frutas" | "verdura" | "verduras"
            | "legume" | "legumes" | "legumes e verduras" => Ok(Self::Horticulture),
            "mandioca"
            | "macaxeira"
            | "batata doce"
            | "inhame"
            | "raizes"
            | "tuberculos"
            | "raizes e tuberculos"
            | "raizes_tuberculos" => Ok(Self::RootsAndTubers),
            "leite" | "queijo" | "manteiga" | "laticinios" | "laticinios e derivados" => {
                Ok(Self::Dairy)
            }
            "ave" | "aves" | "ovo" | "ovos" | "ovos caipiras" | "granja" | "granja e ovos"
            | "granja_ovos" => Ok(Self::PoultryAndEggs),
            "polpas" | "derivados" | "polpas e derivados" | "polpas_derivados" | "mel"
            | "rapadura" | "farinha" => Ok(Self::PulpAndDerivatives),
            "cheiro-verde" | "cheiro verde" | "coentro" | "pimenta" | "temperos" | "ervas"
            | "temperos e ervas" | "temperos_ervas" => Ok(Self::HerbsAndSpices),
            "outro" | "outros" | "alimento" | "alimentos" => Ok(Self::Other),
            _ => Err(format!("Categoria de produto inválida: {value}")),
        }
    }
}

impl<'de> Deserialize<'de> for ProductCategory {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ProductUnit {
    #[serde(rename = "kg")]
    Kilogram,
    #[serde(rename = "g")]
    Gram,
    #[serde(rename = "l")]
    Liter,
    #[serde(rename = "ml")]
    Milliliter,
    #[serde(rename = "un")]
    Unit,
    #[serde(rename = "dz")]
    Dozen,
    #[serde(rename = "cx")]
    Box,
    #[serde(rename = "sc")]
    Bag,
    #[serde(rename = "mc")]
    Bunch,
    #[serde(rename = "bdj")]
    Tray,
}

impl ProductUnit {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kilogram => "kg",
            Self::Gram => "g",
            Self::Liter => "l",
            Self::Milliliter => "ml",
            Self::Unit => "un",
            Self::Dozen => "dz",
            Self::Box => "cx",
            Self::Bag => "sc",
            Self::Bunch => "mc",
            Self::Tray => "bdj",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Kilogram => "Quilograma (kg)",
            Self::Gram => "Grama (g)",
            Self::Liter => "Litro (L)",
            Self::Milliliter => "Mililitro (mL)",
            Self::Unit => "Unidade (un)",
            Self::Dozen => "Dúzia (dz)",
            Self::Box => "Caixa (cx)",
            Self::Bag => "Saca (sc)",
            Self::Bunch => "Maço (mç)",
            Self::Tray => "Bandeja (bdj)",
        }
    }

    pub fn sigla(self) -> &'static str {
        match self {
            Self::Kilogram => "kg",
            Self::Gram => "g",
            Self::Liter => "L",
            Self::Milliliter => "mL",
            Self::Unit => "un",
            Self::Dozen => "dz",
            Self::Box => "cx",
            Self::Bag => "sc",
            Self::Bunch => "mç",
            Self::Tray => "bdj",
        }
    }
}

impl FromStr for ProductUnit {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match normalize_legacy_value(value).as_str() {
            "kg" | "quilo" | "quilograma" | "quilogramas" => Ok(Self::Kilogram),
            "g" | "grama" | "gramas" => Ok(Self::Gram),
            "l" | "litro" | "litros" => Ok(Self::Liter),
            "ml" | "mililitro" | "mililitros" => Ok(Self::Milliliter),
            "un" | "unidade" | "unidades" => Ok(Self::Unit),
            "dz" | "duzia" | "duzias" | "duzia (dz)" => Ok(Self::Dozen),
            "cx" | "caixa" | "caixas" => Ok(Self::Box),
            "sc" | "saca" | "sacas" => Ok(Self::Bag),
            "mc" | "maco" | "macos" => Ok(Self::Bunch),
            "bdj" | "bandeja" | "bandejas" => Ok(Self::Tray),
            _ => Err(format!("Unidade de medida inválida: {value}")),
        }
    }
}

impl<'de> Deserialize<'de> for ProductUnit {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

fn normalize_legacy_value(value: &str) -> String {
    value
        .trim()
        .to_lowercase()
        .chars()
        .map(|character| match character {
            'á' | 'à' | 'ã' | 'â' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

fn category_from_database(value: &str) -> ProductCategory {
    value.parse().unwrap_or_else(|error| {
        eprintln!("Categoria legada desconhecida {value:?}: {error}; exibida como Outros");
        ProductCategory::Other
    })
}

fn unit_from_database(value: &str) -> ProductUnit {
    value.parse().unwrap_or_else(|error| {
        eprintln!("Unidade legada desconhecida {value:?}: {error}; exibida como Unidade (un)");
        ProductUnit::Unit
    })
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ativo,
    Desativado,
}

impl Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Ativo => "Ativo",
            Status::Desativado => "Desativado",
        }
    }
}

impl FromStr for Status {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "Ativo" => Ok(Status::Ativo),
            "Desativado" => Ok(Status::Desativado),
            _ => Err(format!("Status de produto inválido: {}", s)),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProductData {
    pub name: String,
    pub measurement_unit: ProductUnit,
    pub category: ProductCategory,
    pub reference_price_cents: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub measurement_unit: ProductUnit,
    pub category: ProductCategory,
    pub reference_price_cents: i64,
    pub status: Status,
}

impl Product {
    pub const COLUMNS: &'static str =
        "id, nome, unidade_de_medida, categoria, preco_de_referencia_centavos, status";

    pub fn from_row(row: &Row) -> Result<Self> {
        let status_str: String = row.get(5)?;
        let status = status_str
            .parse::<Status>()
            .map_err(|e| Error::FromSqlConversionFailure(5, Type::Text, e.into()))?;
        let measurement_unit = row.get::<_, String>(2)?;
        let category = row.get::<_, String>(3)?;

        Ok(Product {
            id: row.get(0)?,
            name: row.get(1)?,
            measurement_unit: unit_from_database(&measurement_unit),
            category: category_from_database(&category),
            reference_price_cents: row.get(4)?,
            status,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_parsing_normalizes_legacy_values_and_labels() {
        assert_eq!("graos".parse(), Ok(ProductCategory::GrainsAndCereals));
        assert_eq!("Laticínios".parse(), Ok(ProductCategory::Dairy));
        assert_eq!("Granja".parse(), Ok(ProductCategory::PoultryAndEggs));
        assert_eq!("Hortifruti".parse(), Ok(ProductCategory::Horticulture));
        assert_eq!("alimento".parse(), Ok(ProductCategory::Other));
        assert_eq!(ProductCategory::Dairy.as_str(), "laticinios");
        assert_eq!(ProductCategory::Dairy.label(), "Laticínios");
        assert!("categoria desconhecida".parse::<ProductCategory>().is_err());
    }

    #[test]
    fn unit_parsing_normalizes_legacy_values_and_exposes_labels_and_symbols() {
        assert_eq!("KG".parse(), Ok(ProductUnit::Kilogram));
        assert_eq!("L".parse(), Ok(ProductUnit::Liter));
        assert_eq!("dúzia".parse(), Ok(ProductUnit::Dozen));
        assert_eq!(ProductUnit::Milliliter.as_str(), "ml");
        assert_eq!(ProductUnit::Milliliter.label(), "Mililitro (mL)");
        assert_eq!(ProductUnit::Milliliter.sigla(), "mL");
        assert!("medida desconhecida".parse::<ProductUnit>().is_err());
    }

    #[test]
    fn serde_accepts_legacy_aliases_but_rejects_unknown_values() {
        assert_eq!(
            serde_json::to_string(&ProductCategory::Dairy).unwrap(),
            "\"laticinios\""
        );
        assert_eq!(serde_json::to_string(&ProductUnit::Liter).unwrap(), "\"l\"");
        assert_eq!(
            serde_json::from_str::<ProductCategory>("\"Laticínios\"").unwrap(),
            ProductCategory::Dairy
        );
        assert_eq!(
            serde_json::from_str::<ProductUnit>("\"dúzia\"").unwrap(),
            ProductUnit::Dozen
        );
        assert!(serde_json::from_str::<ProductUnit>("\"tonelada\"").is_err());
    }
}
