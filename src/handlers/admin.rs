use std::{collections::HashMap, sync::Arc};

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{Html, IntoResponse},
};

use super::{json, ApiResp, Ctx, Result};
use crate::models::{AdminHeadword, AdminTranslationRow, Stats};

#[derive(serde::Serialize)]
pub struct ConfigResp {
    pub languages: HashMap<String, LangResp>,
    pub dicts: Vec<[String; 2]>,
    pub version: String,
}

#[derive(serde::Serialize)]
pub struct LangResp {
    pub id: String,
    pub name: String,
    pub types: std::collections::HashMap<String, String>,
}

/// Get database stats.
pub async fn get_stats(State(ctx): State<Arc<Ctx>>) -> Result<ApiResp<Stats>> {
    let stats = ctx.mgr.get_stats().await?;
    Ok(json(stats))
}

#[derive(serde::Deserialize, Default)]
pub struct HeadsQuery {
    /// Language id (e.g. `german`); omit or empty for all headwords.
    #[serde(default)]
    pub lang: String,
}

/// List dictionary headwords for the admin dashboard.
pub async fn list_headwords(
    State(ctx): State<Arc<Ctx>>,
    Query(q): Query<HeadsQuery>,
) -> Result<ApiResp<Vec<AdminHeadword>>> {
    let rows = ctx.mgr.list_admin_headwords(&q.lang).await?;
    Ok(json(rows))
}

#[derive(serde::Deserialize, Default)]
pub struct TranslationsQuery {
    /// Filter by head (source) language id; empty = all.
    #[serde(default)]
    pub head_lang: String,
    /// Filter by definition (target) language id; empty = all.
    #[serde(default)]
    pub def_lang: String,
}

/// Headwords with linked translation rows for admin word list.
pub async fn list_with_translations(
    State(ctx): State<Arc<Ctx>>,
    Query(q): Query<TranslationsQuery>,
) -> Result<ApiResp<Vec<AdminTranslationRow>>> {
    let rows = ctx
        .mgr
        .list_admin_with_translations(&q.head_lang, &q.def_lang)
        .await?;
    Ok(json(rows))
}

/// Get public config.
pub async fn get_config(State(ctx): State<Arc<Ctx>>) -> Result<ApiResp<ConfigResp>> {
    let out = ConfigResp {
        languages: ctx
            .langs
            .iter()
            .map(|(id, l)| {
                (
                    id.clone(),
                    LangResp {
                        id: id.clone(),
                        name: l.name.clone(),
                        types: l.types.clone(),
                    },
                )
            })
            .collect(),
        dicts: ctx
            .dicts
            .iter()
            .map(|(from, to)| [from.id.clone(), to.id.clone()])
            .collect(),
        version: ctx.version.clone(),
    };

    Ok(json(out))
}

/// Admin index.
pub async fn render_index_page(State(ctx): State<Arc<Ctx>>) -> impl IntoResponse {
    render_admin(&ctx, "admin/index.html", "")
}

/// Admin search page.
pub async fn render_search_page(State(ctx): State<Arc<Ctx>>) -> impl IntoResponse {
    render_admin(&ctx, "admin/search.html", "Хайлт")
}

/// Admin pending page.
pub async fn render_pending_page(State(ctx): State<Arc<Ctx>>) -> impl IntoResponse {
    render_admin(&ctx, "admin/pending.html", "Хүлээгдэж буй")
}

/// Admin list: all entries with translations.
pub async fn render_wordlist_page(State(ctx): State<Arc<Ctx>>) -> impl IntoResponse {
    render_admin(&ctx, "admin/wordlist.html", "Орчуулгын жагсаалт")
}

/// Render admin page with Tera (using embedded admin templates).
fn render_admin(
    context: &Ctx,
    template: &str,
    title: &str,
) -> std::result::Result<Html<String>, impl IntoResponse> {
    let mut ctx = tera::Context::new();
    ctx.insert("title", title);
    ctx.insert("asset_ver", &context.asset_ver);
    ctx.insert("consts", &context.consts);

    context
        .admin_tpl
        .render(template, &ctx)
        .map(Html)
        .map_err(|e| {
            log::error!("template error: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("template error: {}", e),
            )
        })
}
