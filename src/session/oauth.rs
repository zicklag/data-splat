use std::{error::Error, sync::Arc};

use atrium_api::{
    types::string::Did,
    xrpc::{
        HttpClient,
        http::{Request, Response},
    },
};
use atrium_common::store::Store;
use atrium_identity::{
    did::{CommonDidResolver, CommonDidResolverConfig, DEFAULT_PLC_DIRECTORY_URL},
    handle::{AtprotoHandleResolver, AtprotoHandleResolverConfig, DnsTxtResolver},
};
use atrium_oauth::{
    AtprotoLocalhostClientMetadata, KnownScope, OAuthClient, OAuthClientConfig,
    OAuthResolverConfig, Scope,
    store::{
        session::{Session as OAuthSession, SessionStore},
        state::MemoryStateStore,
    },
};
use hickory_resolver::{TokioResolver, proto::rr::RData};
use toasty::Db;

use crate::cli::ARGS;
#[derive(Clone)]
pub struct DbSessionStore {
    db: Db,
}

#[derive(Debug, toasty::Model)]
pub struct OauthSessionRow {
    #[key]
    did: String,

    #[column(type = text)]
    session: toasty::Json<atrium_oauth::store::session::Session>,
}

impl Store<Did, OAuthSession> for DbSessionStore {
    type Error = toasty::Error;

    async fn get(&self, key: &Did) -> Result<Option<OAuthSession>, Self::Error> {
        let mut db = self.db.clone();
        let row = OauthSessionRow::filter_by_did(key.as_str())
            .first()
            .exec(&mut db)
            .await?;
        Ok(row.map(|row| row.session.0))
    }

    async fn set(&self, key: Did, value: OAuthSession) -> Result<(), Self::Error> {
        let mut db = self.db.clone();
        OauthSessionRow::upsert_by_did(key.as_str())
            .session(value)
            .exec(&mut db)
            .await?;
        Ok(())
    }

    async fn del(&self, key: &Did) -> Result<(), Self::Error> {
        let mut db = self.db.clone();
        OauthSessionRow::delete_by_did(&mut db, key.as_str()).await?;
        Ok(())
    }

    async fn clear(&self) -> Result<(), Self::Error> {
        let mut db = self.db.clone();
        OauthSessionRow::all().delete().exec(&mut db).await?;
        Ok(())
    }
}

impl SessionStore for DbSessionStore {}

/// HTTP client adapter that lets atrium OAuth use `reqwest`.
#[derive(Clone, Default)]
pub struct ReqwestHttpClient {
    client: Arc<reqwest::Client>,
}

impl HttpClient for ReqwestHttpClient {
    async fn send_http(
        &self,
        request: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>, Box<dyn Error + Send + Sync + 'static>> {
        let response = self.client.execute(request.try_into()?).await?;
        let status = response.status();
        let headers = response.headers().clone();
        let body = response.bytes().await?.to_vec();

        let mut builder = Response::builder().status(status);
        for (name, value) in headers.iter() {
            builder = builder.header(name, value);
        }
        Ok(builder.body(body)?)
    }
}

/// Resolves DNS TXT records for `_atproto.<handle>` lookups using the system
/// resolver configuration via hickory.
#[derive(Clone)]
pub struct HickoryDnsTxtResolver {
    resolver: TokioResolver,
}

impl HickoryDnsTxtResolver {
    pub fn new() -> anyhow::Result<Self> {
        let resolver = TokioResolver::builder_tokio()?.build()?;
        Ok(Self { resolver })
    }
}

impl DnsTxtResolver for HickoryDnsTxtResolver {
    async fn resolve(
        &self,
        query: &str,
    ) -> Result<Vec<String>, Box<dyn Error + Send + Sync + 'static>> {
        // Make sure the query is fully qualified so that search domains from
        // the system configuration are not appended to the handle domain.
        let query = if query.ends_with('.') {
            query.to_string()
        } else {
            format!("{query}.")
        };
        let lookup = self.resolver.txt_lookup(query).await?;
        Ok(lookup
            .answers()
            .iter()
            .filter_map(|record| match &record.data {
                RData::TXT(txt) => Some(txt.to_string()),
                _ => None,
            })
            .collect())
    }
}

pub type DatasplatOAuthClient = Arc<
    OAuthClient<
        MemoryStateStore,
        DbSessionStore,
        CommonDidResolver<ReqwestHttpClient>,
        AtprotoHandleResolver<HickoryDnsTxtResolver, ReqwestHttpClient>,
        ReqwestHttpClient,
    >,
>;

pub fn oauth_client(db: Db) -> anyhow::Result<DatasplatOAuthClient> {
    let http_client = ReqwestHttpClient::default();
    let shared_http_client = Arc::new(http_client.clone());

    let config = OAuthClientConfig {
        client_metadata: AtprotoLocalhostClientMetadata {
            redirect_uris: Some(vec![format!(
                "http://127.0.0.1:{}/oauth/callback",
                ARGS.port
            )]),
            scopes: Some(vec![
                Scope::Known(KnownScope::Atproto),
                Scope::Known(KnownScope::TransitionGeneric),
            ]),
        },
        keys: None,
        resolver: OAuthResolverConfig {
            did_resolver: CommonDidResolver::new(CommonDidResolverConfig {
                plc_directory_url: DEFAULT_PLC_DIRECTORY_URL.to_string(),
                http_client: Arc::clone(&shared_http_client),
            }),
            handle_resolver: AtprotoHandleResolver::new(AtprotoHandleResolverConfig {
                dns_txt_resolver: HickoryDnsTxtResolver::new()
                    .expect("failed to initialize DNS TXT resolver"),
                http_client: Arc::clone(&shared_http_client),
            }),
            authorization_server_metadata: Default::default(),
            protected_resource_metadata: Default::default(),
        },
        state_store: MemoryStateStore::default(),
        session_store: DbSessionStore { db },
        http_client,
    };

    Ok(Arc::new(OAuthClient::new(config)?))
}
