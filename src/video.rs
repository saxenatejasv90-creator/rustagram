use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use std::path::{Component, PathBuf};
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};

use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// Serve local MP4/WebM/MOV files from `/static/videos/*` with HTTP Byte Range support (RFC 9110)
/// so video scrubbing/seeking works reliably on mobile and desktop browsers.
pub async fn serve_video(
    State(state): State<AppState>,
    Path(rel_path): Path<String>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let clean = sanitize_relative_path(&rel_path)?;
    let full_path = state.static_dir.join("videos").join(clean);

    let metadata = tokio::fs::metadata(&full_path)
        .await
        .map_err(|_| AppError::NotFound("Video not found.".into()))?;
    if !metadata.is_file() {
        return Err(AppError::NotFound("Video not found.".into()));
    }

    let file_size = metadata.len();
    let content_type = mime_guess::from_path(&full_path)
        .first_or_octet_stream()
        .essence_str()
        .to_string();

    if let Some(range_header) = headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        if let Some((start, end)) = parse_single_range(range_header, file_size) {
            let chunk_len = end - start + 1;
            let mut file = File::open(&full_path).await?;
            file.seek(SeekFrom::Start(start)).await?;
            let mut buffer = Vec::with_capacity(chunk_len.min(1024 * 1024) as usize);
            file.take(chunk_len).read_to_end(&mut buffer).await?;

            return Ok((
                StatusCode::PARTIAL_CONTENT,
                [
                    (header::CONTENT_TYPE, content_type),
                    (header::ACCEPT_RANGES, "bytes".to_string()),
                    (
                        header::CONTENT_RANGE,
                        format!("bytes {start}-{end}/{file_size}"),
                    ),
                    (header::CONTENT_LENGTH, buffer.len().to_string()),
                    (header::CACHE_CONTROL, "public, max-age=3600".to_string()),
                ],
                Body::from(buffer),
            )
                .into_response());
        } else {
            return Ok((
                StatusCode::RANGE_NOT_SATISFIABLE,
                [(header::CONTENT_RANGE, format!("bytes */{file_size}"))],
                Body::empty(),
            )
                .into_response());
        }
    }

    let bytes = tokio::fs::read(&full_path).await?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (header::ACCEPT_RANGES, "bytes".to_string()),
            (header::CONTENT_LENGTH, file_size.to_string()),
            (header::CACHE_CONTROL, "public, max-age=3600".to_string()),
        ],
        Body::from(bytes),
    )
        .into_response())
}

fn sanitize_relative_path(raw: &str) -> AppResult<PathBuf> {
    let mut out = PathBuf::new();
    for component in std::path::Path::new(raw).components() {
        match component {
            Component::Normal(seg) => out.push(seg),
            _ => return Err(AppError::BadRequest("Invalid video path.".into())),
        }
    }
    if out.as_os_str().is_empty() {
        return Err(AppError::BadRequest("Invalid video path.".into()));
    }
    Ok(out)
}

pub fn parse_single_range(header_val: &str, file_size: u64) -> Option<(u64, u64)> {
    if file_size == 0 {
        return None;
    }
    let spec = header_val.strip_prefix("bytes=")?;
    if spec.contains(',') {
        return None;
    }
    let (start_str, end_str) = spec.split_once('-')?;
    if start_str.is_empty() {
        let suffix: u64 = end_str.trim().parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = file_size.saturating_sub(suffix);
        return Some((start, file_size - 1));
    }
    let start: u64 = start_str.trim().parse().ok()?;
    if start >= file_size {
        return None;
    }
    let end = if end_str.trim().is_empty() {
        file_size - 1
    } else {
        let parsed: u64 = end_str.trim().parse().ok()?;
        parsed.min(file_size - 1)
    };
    if end < start {
        return None;
    }
    Some((start, end))
}

#[cfg(test)]
mod tests {
    use super::parse_single_range;

    #[test]
    fn parses_standard_ranges() {
        assert_eq!(parse_single_range("bytes=0-99", 500), Some((0, 99)));
        assert_eq!(parse_single_range("bytes=100-", 500), Some((100, 499)));
        assert_eq!(parse_single_range("bytes=-50", 500), Some((450, 499)));
        assert_eq!(parse_single_range("bytes=0-9999", 500), Some((0, 499)));
        assert_eq!(parse_single_range("bytes=600-700", 500), None);
        assert_eq!(parse_single_range("bytes=200-100", 500), None);
    }
}
