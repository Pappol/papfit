use axum::{
    http::{Method, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;

/// The built web app. Release builds embed it; debug builds read it from disk.
#[derive(RustEmbed)]
#[folder = "web/build"]
#[allow_missing = true]
struct Assets;

const PAGE: &str = "index.html";

pub async fn serve(method: Method, uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path == "api" || path.starts_with("api/") {
        return StatusCode::NOT_FOUND.into_response();
    }
    if method != Method::GET && method != Method::HEAD {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }
    if !path.is_empty()
        && let Some(response) = asset(path)
    {
        return response;
    }
    // The web app does its own routing, so any other page address gets the same page. A missing
    // file, such as a script from an older version, must stay a 404.
    if path
        .rsplit('/')
        .next()
        .is_some_and(|name| name.contains('.'))
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    asset(PAGE).unwrap_or_else(|| {
        let message = "The web app is not built. Run `npm run build` in web/.";
        (StatusCode::SERVICE_UNAVAILABLE, message).into_response()
    })
}

fn asset(path: &str) -> Option<Response> {
    let file = Assets::get(path)?;
    // SvelteKit puts a hash in the names of the files in this folder, so they never change.
    let cache = if path.starts_with("_app/immutable/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let headers = [
        (header::CONTENT_TYPE, mime.as_ref()),
        (header::CACHE_CONTROL, cache),
    ];
    Some((headers, file.data).into_response())
}
