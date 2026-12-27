//! Prepares HTML for in-place navigation: a CSP nonce for full pages, only `<main>` for Datastar.
use crate::utils::token;
use axum::{
    body::{to_bytes, Body},
    extract::Request,
    http::{header, HeaderValue},
    middleware::Next,
    response::{IntoResponse, Response},
};

/// Nonce of this page's inline scripts, read by the security headers layer.
#[derive(Clone)]
pub struct Nonce(pub String);

const LIMIT: usize = 2 * 1024 * 1024;

pub async fn pages(req: Request, next: Next) -> Response {
    let partial = req.headers().contains_key("datastar-request");
    let path = page_path(req.uri().path(), req.uri().query());
    let res = next.run(req).await;
    let is_html = res
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("text/html"));
    if !is_html {
        return res;
    }
    let (mut parts, body) = res.into_parts();
    let Ok(bytes) = to_bytes(body, LIMIT).await else {
        return axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let mut html = String::from_utf8_lossy(&bytes).into_owned();
    parts.headers.remove(header::CONTENT_LENGTH);
    if partial && parts.status.is_success() {
        if let Some(main) = main_only(&html, &path) {
            html = main;
            parts.headers.insert("datastar-mode", HeaderValue::from_static("replace"));
        }
    } else {
        let nonce = token::random();
        html = html.replacen(
            "<html lang=\"en\"",
            &format!("<html lang=\"en\" data-nonce=\"{nonce}\""),
            1,
        );
        parts.extensions.insert(Nonce(nonce));
    }
    Response::from_parts(parts, Body::from(html))
}

/// Path and query for the address bar, without the parameter Datastar adds.
fn page_path(path: &str, query: Option<&str>) -> String {
    let kept: Vec<&str> = query
        .unwrap_or_default()
        .split('&')
        .filter(|p| !p.is_empty() && !p.starts_with("datastar="))
        .collect();
    if kept.is_empty() {
        path.to_string()
    } else {
        format!("{path}?{}", kept.join("&"))
    }
}

/// The `<main>` element, told its title and address.
fn main_only(html: &str, path: &str) -> Option<String> {
    const OPEN: &str = "<main id=\"main\"";
    let start = html.find(OPEN)?;
    let end = html.rfind("</main>")? + "</main>".len();
    let title = html.split_once("<title>")?.1.split_once("</title>")?.0;
    let attr = |v: &str| v.replace('"', "&quot;").replace('<', "&lt;");
    Some(format!(
        "{OPEN} data-title=\"{}\" data-path=\"{}\"{}",
        attr(title.trim()),
        attr(&path.replace('&', "&amp;")),
        html.get(start + OPEN.len()..end)?
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_main_with_title_and_address() {
        let html = "<title>Games · X</title><nav></nav><main id=\"main\" class=\"page\"><p>hi</p></main><div></div>";
        let path = page_path("/games/sixfold", Some("difficulty=1&datastar=%7B%7D"));
        assert_eq!(
            main_only(html, &path).unwrap(),
            "<main id=\"main\" data-title=\"Games · X\" data-path=\"/games/sixfold?difficulty=1\" class=\"page\"><p>hi</p></main>"
        );
        assert_eq!(page_path("/games", Some("datastar=%7B%7D")), "/games");
    }
}
