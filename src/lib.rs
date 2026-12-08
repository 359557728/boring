use serde::{Deserialize, Serialize};
use worker::d1::D1Type;
use worker::*;

#[derive(Deserialize)]
struct CostRequest {
    date: String,
    cost: i64,
}

#[derive(Serialize)]
struct CostResponse {
    code: i32,
}

fn json(code: i32) -> Result<Response> {
    Response::from_json(&CostResponse { code }).map_err(|e| Error::from(e.to_string()))
}

#[event(fetch)]
pub async fn main(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let env_clone = env.clone();
    Router::new()
        .post_async("/cost", move |mut req, _ctx| {
            let env = env_clone.clone();
            async move {
                let body: CostRequest = match req.json().await {
                    Ok(b) => b,
                    Err(_) => return json(-1),
                };
                let db = match env.d1("GDT_COST_DB") {
                    Ok(d) => d,
                    Err(_) => return json(-1),
                };
                let stmt = match db
                    .prepare("INSERT OR REPLACE INTO gdt_cost (date, cost) VALUES (?1, ?2)")
                    .bind_refs([
                        &D1Type::Text(&body.date),
                        &D1Type::Integer(body.cost as i32),
                    ]) {
                    Ok(s) => s,
                    Err(_) => return json(-1),
                };
                json(if stmt.run().await.is_ok() { 0 } else { -1 })
            }
        })
        .run(req, env)
        .await
}
