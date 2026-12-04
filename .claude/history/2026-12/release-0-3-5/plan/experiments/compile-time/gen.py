import os,sys
out=sys.argv[1]; WS=sys.argv[2]
N=10  # resources x 5 routes = 50
def crate(name, autodoc, api):
    d=os.path.join(out,name); os.makedirs(d+"/src",exist_ok=True)
    deps='axum = "0.8"\ntokio = { version = "1", features = ["rt-multi-thread", "macros", "net"] }\nserde = { version = "1", features = ["derive"] }\n'
    if autodoc:
        deps+='schemars = "1"\naxum-autodoc = { path = "%s/axum-autodoc" }\n'%WS
    open(d+"/Cargo.toml","w").write('[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2024"\n\n[workspace]\n\n[dependencies]\n%s'%(name,deps))
    L=[]
    L.append("use axum::{Json, extract::{Path, Query}, http::StatusCode, response::{IntoResponse, Response}};")
    L.append("use serde::{Deserialize, Serialize};")
    if autodoc:
        L.append("use axum_autodoc::{ApiRouter, DocError};"); 
        if api: L.append("use axum_autodoc::api;")
        L.append("use schemars::JsonSchema;")
        der="Serialize, Deserialize, JsonSchema"
    else:
        der="Serialize, Deserialize"
    for i in range(N):
        L.append(f"""
#[derive({der})]
pub struct Item{i} {{ pub id: u64, pub name: String, pub tags: Vec<String>, pub score: Option<f64>, pub active: bool }}
#[derive({der})]
pub struct NewItem{i} {{ pub name: String, pub tags: Vec<String>, pub score: Option<f64> }}
#[derive({der})]
pub struct Page{i} {{ pub page: Option<u32>, pub per_page: Option<u32>, pub q: Option<String> }}
{"#[derive(DocError)]" if autodoc else ""}
pub enum Err{i} {{
    {"/// not found" if autodoc else ""}
    {"#[doc_error(status = 404)]" if autodoc else ""}
    NotFound,
    {"/// conflict" if autodoc else ""}
    {"#[doc_error(status = 409)]" if autodoc else ""}
    Conflict,
}}
impl IntoResponse for Err{i} {{
    fn into_response(self) -> Response {{
        match self {{ Self::NotFound => StatusCode::NOT_FOUND.into_response(), Self::Conflict => StatusCode::CONFLICT.into_response() }}
    }}
}}""")
        def a(s):
            return s if api else ""
        L.append(f"""
/// List items {i}
///
/// Returns a page of items.
{a(f'#[api(tag = "items{i}")]')}
pub async fn list{i}(Query(p): Query<Page{i}>) -> Json<Vec<Item{i}>> {{
    Json(vec![Item{i} {{ id: u64::from(p.page.unwrap_or(0)), name: p.q.unwrap_or_default(), tags: vec![], score: None, active: true }}])
}}
/// Get item {i}
{a(f'#[api(tag = "items{i}", response(404, "No such item"))]')}
pub async fn get{i}(Path(id): Path<u64>) -> Result<Json<Item{i}>, Err{i}> {{
    if id == 0 {{ return Err(Err{i}::NotFound); }}
    Ok(Json(Item{i} {{ id, name: "x".into(), tags: vec![], score: Some(1.0), active: true }}))
}}
/// Create item {i}
{a(f'#[api(tag = "items{i}", operation_id = "create{i}")]')}
pub async fn create{i}(Json(b): Json<NewItem{i}>) -> Result<(StatusCode, Json<Item{i}>), Err{i}> {{
    if b.name.is_empty() {{ return Err(Err{i}::Conflict); }}
    Ok((StatusCode::CREATED, Json(Item{i} {{ id: 1, name: b.name, tags: b.tags, score: b.score, active: true }})))
}}
/// Update item {i}
{a(f'#[api(tag = "items{i}", deprecated)]')}
pub async fn update{i}(Path(id): Path<u64>, Json(b): Json<NewItem{i}>) -> Result<Json<Item{i}>, Err{i}> {{
    Ok(Json(Item{i} {{ id, name: b.name, tags: b.tags, score: b.score, active: false }}))
}}
/// Delete item {i}
{a(f'#[api(tag = "items{i}")]')}
pub async fn delete{i}(Path(id): Path<u64>) -> StatusCode {{
    if id == 0 {{ StatusCode::NOT_FOUND }} else {{ StatusCode::NO_CONTENT }}
}}""")
    if autodoc:
        r="    let app = ApiRouter::new()\n"
    else:
        r="    let app = axum::Router::new()\n"
    for i in range(N):
        if autodoc:
            r+=f'        .get("/items{i}", list{i}).post("/items{i}", create{i})\n        .get("/items{i}/{{id}}", get{i}).put("/items{i}/{{id}}", update{i}).delete("/items{i}/{{id}}", delete{i})\n'
        else:
            r+=f'        .route("/items{i}", axum::routing::get(list{i}).post(create{i}))\n        .route("/items{i}/{{id}}", axum::routing::get(get{i}).put(update{i}).delete(delete{i}))\n'
    r+= "        .finish(());\n" if autodoc else "        ;\n"
    L.append(f"""
#[tokio::main]
async fn main() {{
{r}    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}}""")
    open(d+"/src/main.rs","w").write("\n".join(L)+"\n")
crate("plain",False,False)
crate("autodoc",True,True)
crate("autodoc_noapi",True,False)
