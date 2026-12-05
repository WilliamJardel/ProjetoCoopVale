use rusqlite::{Connection, Result};

pub trait ConnectionFactory: Send + Sync {
    fn open(&self) -> Result<Connection>;
}

pub trait Repository<Entity, Id>: Send + Sync {
    fn find_by_id(&self, connection: &Connection, id: Id) -> Result<Option<Entity>>;
}

pub trait UseCase<Request, Response>: Send + Sync {
    type Error;

    fn execute(&self, request: Request) -> Result<Response, Self::Error>;
}
