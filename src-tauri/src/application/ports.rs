use rusqlite::{Connection, Result as SqlResult};

pub trait ConnectionFactory: Send + Sync {
    fn open(&self) -> SqlResult<Connection>;
}

pub trait Repository<Entity, Id> {
    fn find_by_id(&self, connection: &Connection, id: Id) -> SqlResult<Option<Entity>>;
}

pub trait UseCase<Request, Response> {
    type Error;

    fn execute(&self, request: Request) -> Result<Response, Self::Error>;
}
