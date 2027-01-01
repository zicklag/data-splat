use toasty::Db;
use tower_sessions::{
    session::{Id, Record},
    session_store,
};

#[derive(Debug, Clone)]
pub struct TowerSessionsStore {
    pub db: Db,
}

#[derive(toasty::Model)]
pub struct SessionRow {
    #[key]
    id: String,
    data: String,
}
impl SessionRow {
    fn create_from_record(
        record: &Record,
    ) -> session_store::Result<<SessionRow as toasty::schema::Model>::Create> {
        Ok(toasty::create!(SessionRow {
            id: record.id.to_string(),
            data: serde_json::to_string(record)
                .map_err(|e| session_store::Error::Encode(e.to_string()))?
        }))
    }
    fn from_record(record: &Record) -> session_store::Result<SessionRow> {
        Ok(SessionRow {
            id: record.id.to_string(),
            data: serde_json::to_string(record)
                .map_err(|e| session_store::Error::Encode(e.to_string()))?,
        })
    }
}
impl TryFrom<SessionRow> for Record {
    type Error = anyhow::Error;
    fn try_from(value: SessionRow) -> anyhow::Result<Record> {
        Ok(serde_json::from_str(&value.data)?)
    }
}

#[async_trait::async_trait]
impl tower_sessions::SessionStore for TowerSessionsStore {
    async fn create(&self, record: &mut Record) -> session_store::Result<()> {
        let mut db = self.db.clone();
        SessionRow::create_from_record(record)?
            .exec(&mut db)
            .await
            .map_err(|e| session_store::Error::Backend(e.to_string()))?;
        Ok(())
    }

    async fn save(&self, record: &Record) -> session_store::Result<()> {
        let mut db = self.db.clone();
        SessionRow::from_record(record)?
            .update()
            .exec(&mut db)
            .await
            .map_err(|e| session_store::Error::Backend(e.to_string()))?;
        Ok(())
    }

    async fn load(&self, session_id: &Id) -> session_store::Result<Option<Record>> {
        let mut db = self.db.clone();
        let Some(row) = SessionRow::get_by_id(&mut db, session_id.to_string())
            .await
            .ok()
        else {
            return Ok(None);
        };
        let record =
            Record::try_from(row).map_err(|e| session_store::Error::Decode(e.to_string()))?;

        Ok(Some(record))
    }

    async fn delete(&self, session_id: &Id) -> session_store::Result<()> {
        let mut db = self.db.clone();
        let Some(row) = SessionRow::get_by_id(&mut db, session_id.to_string())
            .await
            .ok()
        else {
            return Ok(());
        };

        row.delete()
            .exec(&mut db)
            .await
            .map_err(|e| session_store::Error::Backend(e.to_string()))?;

        Ok(())
    }
}
