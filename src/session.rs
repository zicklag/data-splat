use kameo::{Actor, actor::ActorRef};
use toasty::Db;

pub mod oauth;

use crate::cli::ARGS;

static SCHEMA_VERSION: u64 = 2;

pub struct SessionManager {
    db: Db,
    oauth_client: oauth::DatasplatOAuthClient,
}

impl Actor for SessionManager {
    type Args = ();
    type Error = anyhow::Error;

    async fn on_start(_args: (), _actor_ref: ActorRef<Self>) -> Result<Self, Self::Error> {
        let db = open_database().await?;
        let oauth_client = oauth::oauth_client(db.clone());
        Ok(Self { db, oauth_client })
    }
}

#[derive(Debug, toasty::Model)]
struct SchemaVersion {
    #[key]
    id: u64,
    version: u64,
}

/// Open a connection to the session manager's database.
async fn open_database() -> anyhow::Result<Db> {
    let url = &format!(
        "turso://{}/sessions.db",
        ARGS.data_dir.to_str().expect("Error: non-UTF8 path")
    );
    // Connect to the database
    let mut db = toasty::Db::builder()
        .models(toasty::models!(SchemaVersion, oauth::SessionRow))
        .connect(url)
        .await?;

    // Make sure the database schema is setup.
    //
    // For now we don't mind losing existing user sessions if the schema
    // changes to avoid migrations for now.
    match SchemaVersion::get_by_id(&mut db, 0).await {
        // If the schema loads and it matches the current schema, do nothing.
        Ok(schema) if schema.version == SCHEMA_VERSION => (),
        // If there is any schema discrepancy, reset the DB and initialize the schema.
        _ => {
            db.reset_db().await?;
            // Workaround bug with reset_db() where we have to re-open the connection
            // to after resetting it.
            db = toasty::Db::builder()
                .models(toasty::models!(SchemaVersion, oauth::SessionRow))
                .connect(url)
                .await?;
            db.push_schema().await?;
            toasty::create!(SchemaVersion {
                id: 0,
                version: SCHEMA_VERSION
            })
            .exec(&mut db)
            .await?;
        }
    }

    Ok(db)
}
