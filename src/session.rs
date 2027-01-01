use axum::Extension;
use toasty::Db;
use tower::layer::util::Stack;
use tower_sessions::SessionManagerLayer;

use crate::{cli::ARGS, session::tower_sessions_store::TowerSessionsStore};

pub mod oauth;
pub mod tower_sessions_store;

mod app_session;
pub use app_session::AppSession;

#[derive(Clone)]
pub struct SessionManager {
    db: toasty::Db,
    oauth_client: oauth::DatasplatOAuthClient,
}

impl SessionManager {
    /// Create the session manager middleware
    pub async fn load()
    -> anyhow::Result<Stack<Extension<SessionManager>, SessionManagerLayer<TowerSessionsStore>>>
    {
        let db = open_database().await?;
        let oauth_client = oauth::oauth_client(db.clone())?;

        Ok(Stack::new(
            Extension(SessionManager {
                db: db.clone(),
                oauth_client,
            }),
            tower_sessions::SessionManagerLayer::new(TowerSessionsStore { db }),
        ))
    }
}

/// Open a connection to the session manager's database.
async fn open_database() -> anyhow::Result<Db> {
    let url = &format!(
        "turso://{}/sessions.db",
        ARGS.data_dir.to_str().expect("Error: non-UTF8 path")
    );
    // Connect to the database
    let mut db = toasty::Db::builder()
        .models(toasty::models!(
            SchemaVersion,
            oauth::OauthSessionRow,
            tower_sessions_store::SessionRow
        ))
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
                .models(toasty::models!(
                    SchemaVersion,
                    oauth::OauthSessionRow,
                    tower_sessions_store::SessionRow
                ))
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

static SCHEMA_VERSION: u64 = 1;

#[derive(Debug, toasty::Model)]
struct SchemaVersion {
    #[key]
    id: u64,
    version: u64,
}
