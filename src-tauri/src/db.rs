use crate::application::ports::ConnectionFactory;
use crate::product::model::{ProductCategory, ProductUnit};
use chrono::Utc;
use rusqlite::{ffi, Connection, Error, Result};

mod compiled_admin {
    include!(concat!(env!("OUT_DIR"), "/compiled_admin.rs"));
}

pub fn connect() -> Result<Connection> {
    let conn = Connection::open("coopvale.db")?;
    init(&conn)?;
    seed_compiled_admin(&conn)?;
    Ok(conn)
}

pub struct SqliteConnectionAdapter;

impl ConnectionFactory for SqliteConnectionAdapter {
    fn open(&self) -> Result<Connection> {
        connect()
    }
}

fn seed_compiled_admin(conn: &Connection) -> Result<()> {
    let Some((email, password_hash)) = compiled_admin::INITIAL_ADMIN else {
        return Ok(());
    };

    seed_user_with_hash(conn, email, password_hash)
}

fn seed_user_with_hash(conn: &Connection, email: &str, password_hash: &str) -> Result<()> {
    if crate::user::repository::find_by_email(conn, email)?.is_none() {
        let user = crate::user::model::User {
            id: None,
            name: "Administrador".to_string(),
            email: email.to_string(),
            password: password_hash.to_string(),
            created_at: Some(Utc::now().to_rfc3339()),
        };
        crate::user::repository::insert(conn, &user)?;
    }

    Ok(())
}

pub fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    create_tables(conn)
}

fn create_tables(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS user (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            name        TEXT NOT NULL,
            email       TEXT NOT NULL UNIQUE,
            password    TEXT NOT NULL,
            created_at  TEXT
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS instituicao (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            nome        TEXT NOT NULL,
            cnpj        TEXT NOT NULL UNIQUE,
            tipo        TEXT NOT NULL,
            telefone    TEXT,
            endereco    TEXT
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS contrato (
            id                    INTEGER PRIMARY KEY AUTOINCREMENT,
            instituicao_id        INTEGER NOT NULL
                                  REFERENCES instituicao(id) ON DELETE RESTRICT,
            valor_total_centavos  INTEGER NOT NULL CHECK (valor_total_centavos > 0),
            data_inicio           TEXT NOT NULL,
            data_termino          TEXT NOT NULL,
            status                TEXT NOT NULL DEFAULT 'EmAndamento'
                                  CHECK (status IN ('EmAndamento', 'QuaseFinalizando', 'Concluido')),
            CHECK (data_termino > data_inicio)
        )",
        [],
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS produto (
            id                           INTEGER PRIMARY KEY AUTOINCREMENT,
            nome                         TEXT NOT NULL,
            unidade_de_medida            TEXT NOT NULL,
            categoria                    TEXT NOT NULL,
            preco_de_referencia_centavos INTEGER NOT NULL CHECK (preco_de_referencia_centavos > 0),
            status                       TEXT NOT NULL DEFAULT 'Ativo'
                                        CHECK (status IN ('Ativo', 'Desativado'))
        )",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_contrato_instituicao ON contrato(instituicao_id)",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_contrato_status_termino ON contrato(status, data_termino)",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_produto_status ON produto(status)",
        [],
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS item_contrato (
            id                         INTEGER PRIMARY KEY AUTOINCREMENT,
            contrato_id                INTEGER NOT NULL
                                       REFERENCES contrato(id) ON DELETE RESTRICT,
            produto_id                 INTEGER NOT NULL
                                       REFERENCES produto(id) ON DELETE RESTRICT,
            quantidade                 INTEGER NOT NULL CHECK (quantidade > 0),
            quantidade_entregue        INTEGER NOT NULL DEFAULT 0
                                       CHECK (quantidade_entregue >= 0 AND quantidade_entregue <= quantidade),
            preco_unitario_centavos    INTEGER NOT NULL CHECK (preco_unitario_centavos > 0)
        )",
        [],
    )?;
    let has_contract_id = {
        let mut stmt = conn.prepare("PRAGMA table_info(item_contrato)")?;
        let columns = stmt.query_map([], |row| row.get::<_, String>(1))?;
        columns
            .collect::<Result<Vec<_>>>()?
            .iter()
            .any(|column| column == "contrato_id")
    };
    if !has_contract_id {
        conn.execute(
            "ALTER TABLE item_contrato ADD COLUMN contrato_id INTEGER REFERENCES contrato(id) ON DELETE RESTRICT",
            [],
        )?;
    }
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_item_contrato_produto ON item_contrato(produto_id)",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_item_por_contrato ON item_contrato(contrato_id)",
        [],
    )?;
    conn.execute_batch(
        "CREATE TRIGGER IF NOT EXISTS prevent_product_deactivation_with_active_contract
         BEFORE UPDATE OF status ON produto
         FOR EACH ROW
         WHEN OLD.status = 'Ativo'
          AND NEW.status = 'Desativado'
          AND EXISTS (
              SELECT 1
                FROM item_contrato ic
                JOIN contrato c ON c.id = ic.contrato_id
               WHERE ic.produto_id = OLD.id
                 AND c.status != 'Concluido'
          )
         BEGIN
             SELECT RAISE(ABORT, 'Produto associado a contrato ativo');
         END;",
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS entrega (
            id                     INTEGER PRIMARY KEY AUTOINCREMENT,
            item_contrato_id       INTEGER NOT NULL
                                   REFERENCES item_contrato(id) ON DELETE RESTRICT,
            quantidade_solicitada INTEGER NOT NULL CHECK (quantidade_solicitada > 0),
            quantidade_entregue   INTEGER NOT NULL
                                   CHECK (quantidade_entregue > 0 AND quantidade_entregue <= quantidade_solicitada),
            data_entrega           TEXT NOT NULL,
            observacao             TEXT NOT NULL DEFAULT '',
            status                 TEXT NOT NULL DEFAULT 'Entregue'
                                   CHECK (status IN ('Pendente', 'Entregue'))
        )",
        [],
    )?;
    let has_delivery_status = {
        let mut stmt = conn.prepare("PRAGMA table_info(entrega)")?;
        let columns = stmt.query_map([], |row| row.get::<_, String>(1))?;
        columns
            .collect::<Result<Vec<_>>>()?
            .iter()
            .any(|column| column == "status")
    };
    if !has_delivery_status {
        conn.execute(
            "ALTER TABLE entrega ADD COLUMN status TEXT NOT NULL DEFAULT 'Entregue'
             CHECK (status IN ('Pendente', 'Entregue'))",
            [],
        )?;
    }

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_entrega_por_item ON entrega(item_contrato_id)",
        [],
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS delivery_proof (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            delivery_id INTEGER NOT NULL
                        REFERENCES entrega(id) ON DELETE CASCADE,
            file_name   TEXT NOT NULL CHECK (length(trim(file_name)) > 0),
            mime_type   TEXT,
            content     BLOB NOT NULL CHECK (length(content) > 0),
            created_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_delivery_proof_delivery ON delivery_proof(delivery_id)",
        [],
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS pagamento (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            contrato_id     INTEGER NOT NULL
                            REFERENCES contrato(id) ON DELETE RESTRICT,
            valor_centavos  INTEGER NOT NULL CHECK (valor_centavos > 0),
            data_pagamento  TEXT NOT NULL,
            observacao      TEXT NOT NULL DEFAULT ''
        )",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_pagamento_por_contrato ON pagamento(contrato_id)",
        [],
    )?;
    migrate_product_catalog(conn)?;
    migrate_invoice_columns(conn)
}

fn migrate_product_catalog(conn: &Connection) -> Result<()> {
    if !column_exists(conn, "produto", "unidade_de_medida")?
        || !column_exists(conn, "produto", "categoria")?
    {
        return Ok(());
    }

    conn.execute(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY
        )",
        [],
    )?;
    let already_migrated: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 1)",
        [],
        |row| row.get(0),
    )?;
    if already_migrated {
        return Ok(());
    }

    let products = {
        let mut statement =
            conn.prepare("SELECT id, unidade_de_medida, categoria FROM produto ORDER BY id")?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i32>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        rows.collect::<Result<Vec<_>>>()?
    };

    let mut update =
        conn.prepare("UPDATE produto SET unidade_de_medida = ?1, categoria = ?2 WHERE id = ?3")?;
    for (id, unit, category) in products {
        let normalized_unit = unit
            .parse::<ProductUnit>()
            .map(ProductUnit::as_str)
            .unwrap_or(unit.as_str());
        let normalized_category = category
            .parse::<ProductCategory>()
            .map(ProductCategory::as_str)
            .unwrap_or(category.as_str());
        if normalized_unit != unit || normalized_category != category {
            update.execute(rusqlite::params![normalized_unit, normalized_category, id])?;
        }
    }

    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (version) VALUES (1)",
        [],
    )?;
    Ok(())
}

pub fn is_unique_violation(e: &Error) -> bool {
    matches!(e, Error::SqliteFailure(err, _) if err.extended_code == ffi::SQLITE_CONSTRAINT_UNIQUE)
}

pub fn error_message(e: Error) -> String {
    if let Error::SqliteFailure(err, _) = &e {
        match err.extended_code {
            ffi::SQLITE_CONSTRAINT_UNIQUE => {
                return "Já existe um registro com esses dados".to_string()
            }
            ffi::SQLITE_CONSTRAINT_FOREIGNKEY => {
                return "Operação não permitida: existem registros vinculados".to_string()
            }
            ffi::SQLITE_CONSTRAINT_CHECK => {
                return "Os dados informados violam uma regra de integridade".to_string()
            }
            _ => {}
        }
    }
    e.to_string()
}

fn column_exists(conn: &Connection, table: &str, column: &str) -> Result<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let columns = stmt.query_map([], |row| row.get::<_, String>(1))?;
    Ok(columns
        .collect::<Result<Vec<_>>>()?
        .iter()
        .any(|c| c == column))
}

fn migrate_invoice_columns(conn: &Connection) -> Result<()> {
    let columns = [
        ("numero_nota_fiscal", "TEXT"),
        (
            "valor_nota_fiscal_centavos",
            "INTEGER CHECK (valor_nota_fiscal_centavos IS NULL OR valor_nota_fiscal_centavos > 0)",
        ),
        ("data_emissao_nf", "TEXT"),
        (
            "status_conferencia",
            "TEXT NOT NULL DEFAULT 'Pendente' \
             CHECK (status_conferencia IN ('Pendente', 'Conferida', 'Divergente'))",
        ),
    ];
    for (name, definition) in columns {
        if !column_exists(conn, "pagamento", name)? {
            conn.execute(
                &format!("ALTER TABLE pagamento ADD COLUMN {name} {definition}"),
                [],
            )?;
        }
    }
    conn.execute(
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_pagamento_numero_nf
             ON pagamento(numero_nota_fiscal COLLATE NOCASE)
          WHERE numero_nota_fiscal IS NOT NULL",
        [],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_existing_contract_items_without_losing_rows() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE produto (id INTEGER PRIMARY KEY, status TEXT NOT NULL);
             INSERT INTO produto (id, status) VALUES (1, 'Ativo');
             CREATE TABLE item_contrato (
                 id INTEGER PRIMARY KEY,
                 produto_id INTEGER NOT NULL REFERENCES produto(id),
                 quantidade INTEGER NOT NULL,
                 quantidade_entregue INTEGER NOT NULL,
                 preco_unitario_centavos INTEGER NOT NULL
             );
             INSERT INTO item_contrato VALUES (1, 1, 10, 2, 500);",
        )
        .unwrap();

        init(&conn).unwrap();

        let migrated_item: (i32, Option<i32>) = conn
            .query_row(
                "SELECT id, contrato_id FROM item_contrato WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(migrated_item, (1, None));
    }

    #[test]
<<<<<<< HEAD
    fn adds_delivery_status_to_existing_deliveries() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE entrega (
                 id INTEGER PRIMARY KEY,
                 item_contrato_id INTEGER NOT NULL,
                 quantidade_solicitada INTEGER NOT NULL,
                 quantidade_entregue INTEGER NOT NULL,
                 data_entrega TEXT NOT NULL,
                 observacao TEXT NOT NULL DEFAULT ''
             );
             INSERT INTO entrega VALUES (1, 1, 2, 2, '2026-03-10', '');",
=======
    fn normalizes_legacy_product_values_without_losing_catalog_rows() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE produto (
                 id INTEGER PRIMARY KEY,
                 nome TEXT NOT NULL,
                 unidade_de_medida TEXT NOT NULL,
                 categoria TEXT NOT NULL,
                 preco_de_referencia_centavos INTEGER NOT NULL,
                 status TEXT NOT NULL
             );
             INSERT INTO produto VALUES
                 (1, 'Feijão', 'KG', 'graos', 100, 'Ativo'),
                 (2, 'Leite', 'L', 'Laticínios', 200, 'Ativo'),
                 (3, 'Ovos', 'dúzia', 'Granja', 300, 'Ativo'),
                 (4, 'Tomate', 'kg', 'Hortifruti', 400, 'Ativo'),
                 (5, 'Alimento', 'kg', 'alimento', 500, 'Ativo'),
                 (6, 'Produto legado', 'saco grande', 'agricultura familiar', 600, 'Ativo');",
>>>>>>> 01b34a9 (refactor(application): add ports, event publisher, state and sqlite adapter)
        )
        .unwrap();

        init(&conn).unwrap();
<<<<<<< HEAD

        let status: String = conn
            .query_row("SELECT status FROM entrega WHERE id = 1", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(status, "Entregue");
=======
        migrate_product_catalog(&conn).unwrap();

        let normalized: Vec<(i32, String, String)> = {
            let mut statement = conn
                .prepare("SELECT id, unidade_de_medida, categoria FROM produto ORDER BY id")
                .unwrap();
            statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                .unwrap()
                .collect::<Result<_>>()
                .unwrap()
        };
        assert_eq!(
            normalized,
            vec![
                (1, "kg".into(), "graos_cereais".into()),
                (2, "l".into(), "laticinios".into()),
                (3, "dz".into(), "granja_ovos".into()),
                (4, "kg".into(), "hortifruti".into()),
                (5, "kg".into(), "outros".into()),
                (6, "saco grande".into(), "agricultura familiar".into()),
            ]
        );

        let legacy_product = crate::product::repository::find_by_id(&conn, 6)
            .unwrap()
            .unwrap();
        assert_eq!(legacy_product.category, ProductCategory::Other);
        assert_eq!(legacy_product.measurement_unit, ProductUnit::Unit);

        crate::product::service::update(
            &conn,
            legacy_product.id,
            crate::product::model::ProductData {
                name: legacy_product.name,
                measurement_unit: legacy_product.measurement_unit,
                category: legacy_product.category,
                reference_price_cents: legacy_product.reference_price_cents,
            },
        )
        .unwrap();
        let edited = crate::product::repository::find_by_id(&conn, 6)
            .unwrap()
            .unwrap();
        assert_eq!(edited.category, ProductCategory::Other);
        assert_eq!(edited.measurement_unit, ProductUnit::Unit);

        init(&conn).unwrap();
        assert_eq!(
            crate::product::repository::find_all(&conn).unwrap().len(),
            6
        );
>>>>>>> 01b34a9 (refactor(application): add ports, event publisher, state and sqlite adapter)
    }

    #[test]
    fn seeds_initial_user_once_without_overwriting_existing_credentials() {
        let conn = Connection::open_in_memory().unwrap();
        init(&conn).unwrap();

        let password_hash = bcrypt::hash("senha-segura", bcrypt::DEFAULT_COST).unwrap();
        seed_user_with_hash(&conn, "admin@coopvale.com", &password_hash).unwrap();
        seed_user_with_hash(&conn, "admin@coopvale.com", "hash diferente").unwrap();

        assert!(
            crate::user::service::authenticate(&conn, "admin@coopvale.com", "senha-segura")
                .unwrap()
                .is_some()
        );
        assert!(
            crate::user::service::authenticate(&conn, "admin@coopvale.com", "outra-senha")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn migrates_existing_payments_to_pending_invoice_status() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE pagamento (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 contrato_id INTEGER NOT NULL,
                 valor_centavos INTEGER NOT NULL,
                 data_pagamento TEXT NOT NULL,
                 observacao TEXT NOT NULL DEFAULT ''
             );
             INSERT INTO pagamento (contrato_id, valor_centavos, data_pagamento)
             VALUES (1, 5000, '2026-03-10');",
        )
        .unwrap();

        migrate_invoice_columns(&conn).unwrap();
        migrate_invoice_columns(&conn).unwrap();

        let row: (String, Option<String>) = conn
            .query_row(
                "SELECT status_conferencia, numero_nota_fiscal FROM pagamento WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(row, ("Pendente".to_string(), None));
    }

    #[test]
    fn seeds_compiled_admin_when_build_credentials_are_configured() {
        let Some((email, password_hash)) = compiled_admin::INITIAL_ADMIN else {
            return;
        };
        let conn = Connection::open_in_memory().unwrap();
        init(&conn).unwrap();

        seed_compiled_admin(&conn).unwrap();
        let user = crate::user::repository::find_by_email(&conn, email)
            .unwrap()
            .unwrap();
        let password = std::env::var("COOPVALE_ADMIN_PASSWORD").unwrap();

        assert_eq!(user.password, password_hash);
        assert!(user.verify_password(&password));
    }
}
