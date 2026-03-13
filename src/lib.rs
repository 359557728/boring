use serde::{Deserialize, Serialize};
use worker::kv::KvError;
use worker::*;

const KV_BINDING: &str = "EMAR_BORING";
const API_KEY: &str = "dp_zombie_task";

#[derive(Debug, Deserialize, Serialize)]
pub struct GenericResponse {
    pub code: i32,
    pub message: Option<String>,
    pub data: Option<serde_json::Value>,
}

#[derive(Debug)]
pub enum Error {
    Worker(worker::Error),
    Reqwest(reqwest::Error),
    Kv(String),
    KvError(KvError),
}

impl From<worker::Error> for Error {
    fn from(e: worker::Error) -> Self {
        Error::Worker(e)
    }
}

impl From<KvError> for Error {
    fn from(e: KvError) -> Self {
        Error::KvError(e)
    }
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        Error::Reqwest(e)
    }
}

impl From<Error> for worker::Error {
    fn from(e: Error) -> Self {
        let message = match e {
            Error::Worker(we) => format!("Worker error: {}", we),
            Error::Reqwest(re) => format!("Request error: {}", re),
            Error::Kv(ke) => format!("KV error: {}", ke),
            Error::KvError(kve) => format!("KV error: {}", kve),
        };
        worker::Error::from(message)
    }
}

#[event(fetch)]
pub async fn main(req: Request, env: Env, _ctx: worker::Context) -> Result<Response> {
    let r = Router::new();
    r.get_async("/zombie/task", |_, ctx| async {
        match zombie_task(ctx).await {
            Ok(response) => Ok(response),
            Err(e) => Err(e.into()),
        }
    })
    .run(req, env)
    .await
}

pub async fn zombie_task(ctx: RouteContext<()>) -> std::result::Result<Response, Error> {
    let kv = ctx.kv(KV_BINDING)?;
    let api = kv
        .get(API_KEY)
        .text()
        .await?
        .ok_or_else(|| Error::Kv(format!("KV key '{}' not found", API_KEY)))?;

    let rt = emar_get_api(&api).await?;
    Response::from_json(&rt).map_err(Error::from)
}

async fn emar_get_api(api: &str) -> std::result::Result<GenericResponse, Error> {
    let res = reqwest::get(api).await?;
    if res.status() == reqwest::StatusCode::OK {
        let rt = res.json::<GenericResponse>().await?;
        Ok(rt)
    } else {
        Ok(GenericResponse {
            code: -1,
            message: Some(String::from("接口暂不可用")),
            data: None,
        })
    }
}
