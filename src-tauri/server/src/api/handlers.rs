use crate::config::Config;
use crate::error::{AppError, Result};
use crate::models::*;
use crate::services::AppService;
use axum::{
    Json,
    body::Bytes,
    extract::{Multipart, Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use uuid::Uuid;

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
}
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use tokio::fs;
use tokio::io::AsyncWriteExt;

fn media_subdir_for_ext(ext: &str) -> Option<&'static str> {
    match ext {
        "jpg" | "jpeg" | "png" | "webp" => Some("images"),
        "mp4" | "webm" | "mov" => Some("videos"),
        "mp3" | "wav" | "ogg" | "m4a" => Some("audio"),
        _ => None,
    }
}

fn public_static_url(path: &str) -> String {
    format!("/static/{}", path)
}

fn clean_static_path(path: &str, public_url: &str) -> String {
    path.strip_prefix(public_url.trim_end_matches('/'))
        .unwrap_or(path)
        .trim_start_matches("/static/")
        .trim_start_matches('/')
        .replace('\\', "/")
}

fn replacement_subdir_for_target(path: &str) -> Option<&'static str> {
    if path.starts_with("images/") {
        Some("images")
    } else if path.starts_with("videos/") {
        Some("videos")
    } else if path.starts_with("audio/") {
        Some("audio")
    } else if path.starts_with("backgrounds/") {
        Some("backgrounds")
    } else {
        None
    }
}

/// Max accepted raw upload size for an image before decoding (guards memory).
const MAX_IMAGE_BYTES: usize = 40 * 1024 * 1024; // 40 MB
/// Max decoded pixel count (guards against decompression bombs).
const MAX_IMAGE_PIXELS: u64 = 50_000_000; // 50 MP

/// Widths of the three served variants. `MEDIUM` is the one that makes phones cheap:
/// with only 420 and 1800 to choose from, a phone at DPR 2–3 needs ~500–1200 physical
/// pixels, so `srcset` correctly rejected the 420 thumb as too small and pulled the
/// full 1800 preview — a ~390 KB download to paint a 390 px-wide screen. 900 lands in
/// the gap, and the browser picks it.
const PREVIEW_PX: u32 = 1800;
const MEDIUM_PX: u32 = 900;
const THUMB_PX: u32 = 420;

/// Lossy WebP quality. WebP is only worth serving if it is *smaller* than the JPEG
/// beside it (see encode_webp_bytes).
const WEBP_QUALITY: f32 = 80.0;

/// All encoded representations of one uploaded image.
struct EncodedImageVariants {
    original_jpeg: Vec<u8>,
    preview_jpeg: Vec<u8>,
    medium_jpeg: Vec<u8>,
    thumb_jpeg: Vec<u8>,
    preview_webp: Vec<u8>,
    medium_webp: Vec<u8>,
    thumb_webp: Vec<u8>,
}

fn encode_jpeg_bytes(image: &image::RgbImage, quality: u8) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut bytes, quality);
    encoder
        .encode_image(image)
        .map_err(|e| AppError::Internal(format!("Failed to encode image: {}", e)))?;
    Ok(bytes)
}

/// LOSSY WebP, via libwebp.
///
/// This used to be `image`'s `WebPEncoder::new_lossless`, which is the only mode that
/// crate can encode — and lossless WebP of a photograph is not a saving, it is a
/// disaster. Measured on this server's own uploads before the change:
///
/// ```text
/// preview (1800px)   JPEG  392 KB   WebP  2480 KB    6.3x LARGER
/// thumb   (420px)    JPEG   31 KB   WebP   230 KB    7.2x LARGER
/// ```
///
/// Anything that offered those files to a browser was handing mobile visitors megabytes
/// per photograph. Lossy q80 is what WebP is actually for: it comes out roughly 25-30%
/// *below* the equivalent JPEG, which is the whole reason to encode it at all.
fn encode_webp_bytes(image: &image::RgbImage) -> Result<Vec<u8>> {
    let encoder = webp::Encoder::from_rgb(image.as_raw(), image.width(), image.height());
    Ok(encoder.encode(WEBP_QUALITY).to_vec())
}

/// LOSSY WebP that KEEPS ITS ALPHA, via libwebp.
///
/// The ordinary media pipeline flattens everything to JPEG, which is right for
/// a photograph of a work and fatal for a card frame: those are cut-outs whose
/// middle is a hole, and a JPEG would arrive with the hole filled in white.
///
/// libwebp compresses the alpha plane losslessly even in lossy mode, so the
/// cut edge stays crisp while the carving itself compresses like a photograph —
/// roughly 100 KB against the 2 MB the same frame weighs as a PNG.
fn encode_webp_rgba(image: &image::RgbaImage) -> Vec<u8> {
    webp::Encoder::from_rgba(image.as_raw(), image.width(), image.height())
        .encode(WEBP_QUALITY)
        .to_vec()
}

/// The longest side a card frame is kept at. A frame is chrome, not an exhibit:
/// it is never rendered wider than a card, and 1600 covers a full-bleed card on
/// a retina screen with room to spare.
const FRAME_MAX_PX: u32 = 1600;

struct EncodedFrame {
    webp: Vec<u8>,
    width: u32,
    height: u32,
    /// Whether the picture actually has anything transparent in it. A frame
    /// without a hole can only be worn behind the card, and the keeper is told
    /// so rather than left wondering where their card went.
    has_alpha: bool,
}

/// CPU-bound: decode + resize + encode. Runs inside spawn_blocking.
fn build_frame_asset(data: &[u8]) -> Result<EncodedFrame> {
    let decoded = image::load_from_memory(data)
        .map_err(|e| AppError::BadRequest(format!("Invalid image file: {}", e)))?;
    if (decoded.width() as u64) * (decoded.height() as u64) > MAX_IMAGE_PIXELS {
        return Err(AppError::BadRequest(
            "Image dimensions are too large".into(),
        ));
    }
    let sized = if decoded.width() > FRAME_MAX_PX || decoded.height() > FRAME_MAX_PX {
        decoded.resize(FRAME_MAX_PX, FRAME_MAX_PX, FilterType::Lanczos3)
    } else {
        decoded
    };
    let rgba = sized.to_rgba8();
    // Sampled rather than exhaustive: a 1600x1600 frame is 2.5M pixels and the
    // answer is the same after a few thousand of them. Every 37th pixel is a
    // stride that cannot fall into step with a row width.
    let has_alpha = rgba.pixels().step_by(37).any(|p| p.0[3] < 250);
    Ok(EncodedFrame {
        width: rgba.width(),
        height: rgba.height(),
        webp: encode_webp_rgba(&rgba),
        has_alpha,
    })
}

/// CPU-bound: decode + resize + encode. Runs inside spawn_blocking so it never
/// blocks an async runtime worker.
fn build_image_variants(data: &[u8]) -> Result<EncodedImageVariants> {
    let image = image::load_from_memory(data)
        .map_err(|e| AppError::BadRequest(format!("Invalid image file: {}", e)))?;

    if (image.width() as u64) * (image.height() as u64) > MAX_IMAGE_PIXELS {
        return Err(AppError::BadRequest(
            "Image dimensions are too large".into(),
        ));
    }

    let original = image.to_rgb8();
    let preview = image
        .resize(PREVIEW_PX, PREVIEW_PX, FilterType::Lanczos3)
        .to_rgb8();
    let medium = image
        .resize(MEDIUM_PX, MEDIUM_PX, FilterType::Lanczos3)
        .to_rgb8();
    let thumb = image
        .resize(THUMB_PX, THUMB_PX, FilterType::Lanczos3)
        .to_rgb8();

    Ok(EncodedImageVariants {
        original_jpeg: encode_jpeg_bytes(&original, 95)?,
        preview_jpeg: encode_jpeg_bytes(&preview, 86)?,
        medium_jpeg: encode_jpeg_bytes(&medium, 82)?,
        thumb_jpeg: encode_jpeg_bytes(&thumb, 78)?,
        preview_webp: encode_webp_bytes(&preview)?,
        medium_webp: encode_webp_bytes(&medium)?,
        thumb_webp: encode_webp_bytes(&thumb)?,
    })
}

/// One image, re-encoded into another common format at full resolution — no
/// resizing, unlike `build_image_variants`: a converter that quietly shrinks
/// the keeper's file has converted it into something else. CPU-bound: runs
/// inside spawn_blocking.
fn convert_image(
    data: &[u8],
    format: &str,
    max_dimension: Option<u32>,
) -> Result<(&'static str, &'static str, Vec<u8>)> {
    let decoded = image::load_from_memory(data)
        .map_err(|e| AppError::BadRequest(format!("Invalid image file: {}", e)))?;
    if (decoded.width() as u64) * (decoded.height() as u64) > MAX_IMAGE_PIXELS {
        return Err(AppError::BadRequest(
            "Image dimensions are too large".into(),
        ));
    }
    // Fit-within-box, never upscale — the same shape as every other resize in
    // this file (FRAME_MAX_PX, PREVIEW_PX/MEDIUM_PX/THUMB_PX). A converter that
    // enlarges a file the keeper never asked to enlarge would be inventing
    // detail that isn't there.
    let decoded = match max_dimension {
        Some(max) if max > 0 && (decoded.width() > max || decoded.height() > max) => {
            decoded.resize(max, max, FilterType::Lanczos3)
        }
        _ => decoded,
    };
    match format {
        // Alpha is simply dropped, the same simplification `build_image_variants`
        // already makes for every JPEG rendition — a faithful re-encode, not a
        // background compositor.
        "jpeg" => Ok((
            "image/jpeg",
            "jpg",
            encode_jpeg_bytes(&decoded.to_rgb8(), 95)?,
        )),
        "png" => {
            let mut bytes = Vec::new();
            decoded
                .write_to(
                    &mut std::io::Cursor::new(&mut bytes),
                    image::ImageFormat::Png,
                )
                .map_err(|e| AppError::Internal(format!("Failed to encode image: {}", e)))?;
            Ok(("image/png", "png", bytes))
        }
        "webp" => Ok(("image/webp", "webp", encode_webp_rgba(&decoded.to_rgba8()))),
        other => Err(AppError::BadRequest(format!(
            "Unsupported target format: {other}"
        ))),
    }
}

/// Strip whatever would break a `Content-Disposition` header or smuggle a
/// second parameter into it — a quote ends the filename early, and control
/// characters are simply not legal there. What survives keeps the keeper's
/// own name legible in their downloads folder.
fn sanitize_download_basename(name: &str) -> String {
    let base = std::path::Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let cleaned: String = base
        .chars()
        .filter(|c| !c.is_control() && *c != '"' && *c != '\\')
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "image".to_string()
    } else {
        trimmed.to_string()
    }
}

async fn write_bytes(upload_dir: &str, relative_path: &str, bytes: &[u8]) -> Result<()> {
    let path = std::path::Path::new(upload_dir).join(relative_path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).await.map_err(AppError::Io)?;
    }
    let mut file = fs::File::create(&path).await.map_err(AppError::Io)?;
    file.write_all(bytes).await.map_err(AppError::Io)?;
    Ok(())
}

/// Longest slug prefix kept in an image filename. `slugify` is otherwise unbounded, and
/// figurine titles on this site run long and poetic — without a cap, a title alone can
/// push the filename past a filesystem's ~255-byte component limit and turn an upload
/// that always used to succeed into an ENAMETOOLONG failure. 60 bytes is generous for a
/// filename prefix (every char here is pure ASCII, since `slugify` never emits anything
/// else) while leaving headroom for the trailing `-{uuid}.jpg`.
const MAX_SLUG_LEN: usize = 60;

/// Cut `slug` to at most `max_len` bytes without splitting a word: back up to the last
/// `-` inside the budget. Safe to byte-slice directly — `slugify`'s output is ASCII only.
fn truncate_slug(slug: &str, max_len: usize) -> &str {
    if slug.len() <= max_len {
        return slug;
    }
    let cut = &slug[..max_len];
    match cut.rfind('-') {
        Some(i) if i > 0 => &slug[..i],
        _ => cut,
    }
}

/// Build the id segment of an uploaded image's on-disk filename.
///
/// Plain `Uuid::new_v4()` gives Google Images nothing to read (`3261c26a-…jpg`) — the
/// "descriptive file names" signal in Google's image SEO guidance wants the file's own
/// path to say what it depicts. When the caller supplies a name (the figurine's title,
/// at upload time), prefix the uuid with its transliterated, length-capped slug — same
/// `slugify` the figurine's own URL uses, so `"Хранительница порога"` yields
/// `hranitelnica-poroga-3261c26a-….jpg` instead of a bare id. The full uuid is kept
/// (not truncated) so collision-resistance is unchanged from before this existed; only
/// the slug prefix is capped (see MAX_SLUG_LEN). No name → identical to the old
/// bare-uuid behaviour, which is what every upload that isn't a figurine photo (avatars,
/// backgrounds, admin media library drops with no figurine context) still gets.
fn image_id_with_hint(name_hint: Option<&str>) -> String {
    let uuid = Uuid::new_v4().to_string();
    match name_hint
        .map(crate::slug::slugify)
        .filter(|s| !s.is_empty())
    {
        Some(slug) => format!("{}-{}", truncate_slug(&slug, MAX_SLUG_LEN), uuid),
        None => uuid,
    }
}

async fn save_image_variants(
    upload_dir: &str,
    data: &[u8],
    name_hint: Option<&str>,
) -> Result<serde_json::Value> {
    if data.len() > MAX_IMAGE_BYTES {
        return Err(AppError::BadRequest("Image file is too large".into()));
    }

    let id = image_id_with_hint(name_hint);
    let original_relative = format!("images/original/{}.jpg", id);
    let preview_relative = format!("images/preview/{}.jpg", id);
    let medium_relative = format!("images/medium/{}.jpg", id);
    let thumb_relative = format!("images/thumb/{}.jpg", id);
    let preview_webp = format!("images/preview/{}.webp", id);
    let medium_webp = format!("images/medium/{}.webp", id);
    let thumb_webp = format!("images/thumb/{}.webp", id);

    let data_owned = data.to_vec();
    let variants = tokio::task::spawn_blocking(move || build_image_variants(&data_owned))
        .await
        .map_err(|e| AppError::Internal(format!("Image processing task failed: {}", e)))??;

    write_bytes(upload_dir, &original_relative, &variants.original_jpeg).await?;
    write_bytes(upload_dir, &preview_relative, &variants.preview_jpeg).await?;
    write_bytes(upload_dir, &medium_relative, &variants.medium_jpeg).await?;
    write_bytes(upload_dir, &thumb_relative, &variants.thumb_jpeg).await?;
    write_bytes(upload_dir, &preview_webp, &variants.preview_webp).await?;
    write_bytes(upload_dir, &medium_webp, &variants.medium_webp).await?;
    write_bytes(upload_dir, &thumb_webp, &variants.thumb_webp).await?;

    // NB: only `relativePath` (the preview) and `thumbRelativePath` are persisted on the
    // image record. The medium and WebP siblings are deliberately NOT new DB columns —
    // they live at the same id under a different directory/extension, so the client
    // derives their URLs by rewriting the path (resolveMediumUrl / resolveWebpUrl in
    // api.ts). That keeps a new rendition from costing a migration every time.
    Ok(serde_json::json!({
        "url":                  public_static_url(&preview_relative),
        "relativePath":         preview_relative,
        "webpUrl":              public_static_url(&preview_webp),
        "mediumUrl":            public_static_url(&medium_relative),
        "mediumWebpUrl":        public_static_url(&medium_webp),
        "originalUrl":          public_static_url(&original_relative),
        "originalRelativePath": original_relative,
        "thumbUrl":             public_static_url(&thumb_relative),
        "thumbRelativePath":    thumb_relative,
        "thumbWebpUrl":         public_static_url(&thumb_webp)
    }))
}

/// Regenerate every derived rendition for images that predate the current pipeline.
///
/// Two things need backfilling on an existing install:
///   • the `medium` (900px) variant, which simply did not exist before;
///   • every `.webp`, which was written LOSSLESS and is therefore 6-7x larger than the
///     JPEG it was supposed to undercut.
///
/// Both are recoverable because `images/original/{id}.jpg` is kept for every upload, so
/// the renditions are rebuilt from the original rather than from an already-compressed
/// copy. An image is considered done when its medium JPEG exists, which makes this
/// idempotent and cheap to re-run on every boot.
///
/// Runs detached in a background task: it is pure CPU on spawn_blocking, must never hold
/// up the listener, and a failure here degrades quality, not correctness (the client
/// falls back to the preview when a medium is missing).
pub async fn backfill_image_variants(upload_dir: String) {
    let original_dir = std::path::Path::new(&upload_dir).join("images/original");
    let mut entries = match fs::read_dir(&original_dir).await {
        Ok(e) => e,
        Err(_) => return, // no uploads yet — nothing to do
    };

    let (mut done, mut failed) = (0u32, 0u32);
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("jpg") {
            continue;
        }
        let Some(id) = path.file_stem().and_then(|s| s.to_str()).map(String::from) else {
            continue;
        };

        let medium_relative = format!("images/medium/{}.jpg", id);
        if std::path::Path::new(&upload_dir)
            .join(&medium_relative)
            .exists()
        {
            continue; // already migrated
        }

        let Ok(data) = fs::read(&path).await else {
            failed += 1;
            continue;
        };
        let variants = match tokio::task::spawn_blocking(move || build_image_variants(&data)).await
        {
            Ok(Ok(v)) => v,
            _ => {
                failed += 1;
                continue;
            }
        };

        // The original is left exactly as it is — it is the source of truth and
        // re-encoding it would only degrade it.
        let writes = [
            (format!("images/preview/{}.jpg", id), &variants.preview_jpeg),
            (medium_relative.clone(), &variants.medium_jpeg),
            (format!("images/thumb/{}.jpg", id), &variants.thumb_jpeg),
            (
                format!("images/preview/{}.webp", id),
                &variants.preview_webp,
            ),
            (format!("images/medium/{}.webp", id), &variants.medium_webp),
            (format!("images/thumb/{}.webp", id), &variants.thumb_webp),
        ];
        let mut ok = true;
        for (rel, bytes) in writes {
            if write_bytes(&upload_dir, &rel, bytes).await.is_err() {
                ok = false;
                break;
            }
        }
        if ok {
            done += 1;
        } else {
            failed += 1;
        }
    }

    if done > 0 || failed > 0 {
        tracing::info!(
            "image variant backfill: {} rebuilt, {} failed (medium 900px + lossy WebP)",
            done,
            failed
        );
    }
}

async fn save_regular_media_file(
    upload_dir: &str,
    subdir: &str,
    ext: &str,
    data: &[u8],
) -> Result<String> {
    let media_dir = format!("{}/{}", upload_dir, subdir);
    fs::create_dir_all(&media_dir).await.map_err(AppError::Io)?;

    let file_id = Uuid::new_v4();
    let file_name = format!("{}.{}", file_id, ext);
    let full_path = format!("{}/{}", media_dir, file_name);
    let mut file = fs::File::create(&full_path).await.map_err(AppError::Io)?;
    file.write_all(data).await.map_err(AppError::Io)?;
    Ok(format!("{}/{}", subdir, file_name))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Рамка с вырезанным окном: после уменьшения окно остаётся прозрачным, а
    /// кромка непрозрачной, и ширина равна `FRAME_SMALL_PX`.
    #[test]
    fn small_frame_keeps_the_window_open() {
        let mut img = image::RgbaImage::from_pixel(1000, 1500, image::Rgba([200, 160, 90, 255]));
        for y in 300..1200 {
            for x in 200..800 {
                // Цвет невидимых пикселей чёрный: именно он красил бы кромку.
                img.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
            }
        }
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let small = build_small_frame(&png).unwrap();
        let out = image::load_from_memory(&small).unwrap().to_rgba8();
        assert_eq!(out.width(), FRAME_SMALL_PX);
        assert_eq!(out.height(), 720);
        assert!(out.get_pixel(240, 360).0[3] < 20, "the window must stay transparent");
        assert!(out.get_pixel(10, 10).0[3] > 235, "the rim must stay opaque");
        // Кромка у самого окна: цвет не темнеет от чёрных невидимых пикселей.
        let rim = out.get_pixel(95, 360).0;
        assert!(rim[3] > 200 && rim[0] > 150, "rim colour darkened: {rim:?}");
    }

    #[test]
    fn small_frame_leaves_a_narrow_picture_alone() {
        let img = image::RgbaImage::from_pixel(300, 400, image::Rgba([10, 20, 30, 255]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        assert_eq!(build_small_frame(&png).unwrap(), png);
    }

    #[test]
    fn maps_supported_extensions_to_media_subdirs() {
        assert_eq!(media_subdir_for_ext("jpg"), Some("images"));
        assert_eq!(media_subdir_for_ext("webp"), Some("images"));
        assert_eq!(media_subdir_for_ext("mp4"), Some("videos"));
        assert_eq!(media_subdir_for_ext("mp3"), Some("audio"));
        assert_eq!(media_subdir_for_ext("exe"), None);
    }

    #[test]
    fn builds_public_static_urls() {
        assert_eq!(
            public_static_url("images/preview/abc.jpg"),
            "/static/images/preview/abc.jpg"
        );
    }

    #[test]
    fn image_id_with_hint_caps_a_long_slug_at_a_word_boundary() {
        let long_name = "The Guardian of the Threshold Who Watches Over the Forgotten Gate at the Edge of Dreaming";
        let id = image_id_with_hint(Some(long_name));
        // A uuid is always exactly 36 chars; the slug prefix is everything before the
        // trailing "-<uuid>".
        let uuid_len = 36;
        assert!(id.len() > uuid_len);
        let slug_part = &id[..id.len() - uuid_len - 1];
        assert!(
            slug_part.len() <= MAX_SLUG_LEN,
            "slug prefix {} bytes exceeds cap",
            slug_part.len()
        );
        assert!(
            !slug_part.ends_with('-'),
            "truncation must not leave a trailing hyphen"
        );
        assert!(
            Uuid::parse_str(&id[id.len() - uuid_len..]).is_ok(),
            "trailing segment must still be a full, untruncated uuid"
        );
    }

    #[test]
    fn image_id_with_hint_leaves_a_short_slug_untouched() {
        let id = image_id_with_hint(Some("Raven"));
        assert!(id.starts_with("raven-"));
    }

    #[test]
    fn image_id_with_hint_falls_back_to_a_bare_uuid_without_a_hint() {
        let id = image_id_with_hint(None);
        assert!(Uuid::parse_str(&id).is_ok());
    }

    #[test]
    fn downsizes_and_recompresses_oversized_background() {
        // A synthetic 3000x2000 image, well above BACKGROUND_MAX_PX, encoded at
        // quality 100 — stands in for an unedited camera JPEG an admin might upload.
        let big = image::RgbImage::from_fn(3000, 2000, |x, y| {
            image::Rgb([(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8])
        });
        let raw = encode_jpeg_bytes(&big, 100).expect("encode source fixture");

        let variant = process_background_image(&raw).expect("process background");
        let decoded_jpeg =
            image::load_from_memory(&variant.jpeg).expect("decode processed jpeg background");
        let decoded_webp =
            image::load_from_memory(&variant.webp).expect("decode processed webp background");

        assert!(decoded_jpeg.width() <= BACKGROUND_MAX_PX);
        assert!(decoded_jpeg.height() <= BACKGROUND_MAX_PX);
        assert_eq!(decoded_webp.width(), decoded_jpeg.width());
        assert_eq!(decoded_webp.height(), decoded_jpeg.height());
        let decoded_medium =
            image::load_from_memory(&variant.medium_webp).expect("decode medium webp");
        assert!(decoded_medium.width() <= BACKGROUND_MEDIUM_PX);
        assert!(decoded_medium.height() <= BACKGROUND_MEDIUM_PX);
        assert!(
            variant.jpeg.len() < raw.len(),
            "expected recompression to shrink the file: {} -> {}",
            raw.len(),
            variant.jpeg.len()
        );
    }

    #[tokio::test]
    async fn backfills_webp_sibling_for_a_pre_pipeline_background_and_then_stops() {
        let dir = std::env::temp_dir().join(format!("gotiga-bg-backfill-test-{}", Uuid::new_v4()));
        let bg_dir = dir.join("backgrounds");
        fs::create_dir_all(&bg_dir).await.unwrap();

        // Stands in for a background written by the *old* handler, which preserved
        // the uploaded file's original extension — hence .jpeg here, not .jpg, and
        // deliberately the extension the live site's current background actually has.
        // Raw bytes, no WebP sibling, not yet capped to BACKGROUND_MAX_PX.
        let big = image::RgbImage::from_fn(3000, 2000, |x, y| {
            image::Rgb([(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8])
        });
        let raw = encode_jpeg_bytes(&big, 100).unwrap();
        fs::write(bg_dir.join("cabinet-bg.jpeg"), &raw)
            .await
            .unwrap();

        backfill_background_image(dir.to_string_lossy().to_string()).await;

        // The .jpeg path must be left as-is (no rename to .jpg) since renaming would
        // orphan the URL already stored in settings.
        let webp_path = bg_dir.join("cabinet-bg.webp");
        let webp_bytes = fs::read(&webp_path)
            .await
            .expect("backfill should have written a webp sibling next to the .jpeg");
        let jpeg_bytes = fs::read(bg_dir.join("cabinet-bg.jpeg")).await.unwrap();
        assert!(jpeg_bytes.len() < raw.len());

        let decoded = image::load_from_memory(&webp_bytes).expect("decode backfilled webp");
        assert!(decoded.width() <= BACKGROUND_MAX_PX);

        let medium_webp = fs::read(bg_dir.join(BACKGROUND_MEDIUM_WEBP))
            .await
            .expect("backfill should have written the 900px webp sibling");
        let medium = image::load_from_memory(&medium_webp).expect("decode medium webp");
        assert!(medium.width() <= BACKGROUND_MEDIUM_PX);

        // Second run must be a no-op: touch cabinet-bg.jpeg with obviously-wrong bytes
        // and confirm backfill leaves it alone because the webp sibling AND the 900px
        // pair already exist.
        fs::write(bg_dir.join("cabinet-bg.jpeg"), b"not a real image")
            .await
            .unwrap();
        backfill_background_image(dir.to_string_lossy().to_string()).await;
        let untouched = fs::read(bg_dir.join("cabinet-bg.jpeg")).await.unwrap();
        assert_eq!(untouched, b"not a real image");

        fs::remove_dir_all(&dir).await.ok();
    }

    #[tokio::test]
    async fn backfill_writes_900px_pair_without_touching_an_existing_webp() {
        // The live site already has cabinet-bg.webp (old backfill returned early).
        // Restart after this change must add the mobile pair and leave the stored
        // JPEG — the URL in settings — alone.
        let dir = std::env::temp_dir().join(format!("gotiga-bg-900-backfill-{}", Uuid::new_v4()));
        let bg_dir = dir.join("backgrounds");
        fs::create_dir_all(&bg_dir).await.unwrap();

        let src = image::RgbImage::from_fn(1400, 840, |x, y| {
            image::Rgb([(x % 256) as u8, (y % 256) as u8, 80])
        });
        let jpeg = encode_jpeg_bytes(&src, 90).unwrap();
        fs::write(bg_dir.join("cabinet-bg.jpeg"), &jpeg)
            .await
            .unwrap();
        fs::write(bg_dir.join("cabinet-bg.webp"), b"existing-webp-bytes")
            .await
            .unwrap();

        backfill_background_image(dir.to_string_lossy().to_string()).await;

        let jpeg_after = fs::read(bg_dir.join("cabinet-bg.jpeg")).await.unwrap();
        assert_eq!(jpeg_after, jpeg);
        let webp_after = fs::read(bg_dir.join("cabinet-bg.webp")).await.unwrap();
        assert_eq!(webp_after, b"existing-webp-bytes");

        let medium = fs::read(bg_dir.join(BACKGROUND_MEDIUM_WEBP))
            .await
            .expect("900px webp");
        let decoded = image::load_from_memory(&medium).expect("decode 900 webp");
        assert!(decoded.width() <= BACKGROUND_MEDIUM_PX);

        fs::remove_dir_all(&dir).await.ok();
    }

    fn png_of(img: &image::RgbaImage) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    /// Картинка печати: длинная сторона крупной копии 192, малой 96, пропорции
    /// сохраняются, прозрачность остаётся.
    #[test]
    fn seal_images_are_scaled_to_two_sizes() {
        let mut img = image::RgbaImage::from_pixel(1000, 800, image::Rgba([180, 120, 60, 255]));
        for x in 0..200 {
            for y in 0..800 {
                img.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
            }
        }
        let seal = build_seal_images(&png_of(&img)).unwrap();
        assert_eq!((seal.width, seal.height), (192, 154));
        assert_eq!(seal.width_small, 96);
        let large = image::load_from_memory(&seal.large).unwrap().to_rgba8();
        let small = image::load_from_memory(&seal.small).unwrap().to_rgba8();
        assert_eq!((large.width(), large.height()), (192, 154));
        assert_eq!((small.width(), small.height()), (96, 77));
        assert_eq!(large.get_pixel(5, 70).0[3], 0, "the transparent edge stays transparent");
        assert_eq!(large.get_pixel(150, 70).0[3], 255);
        assert!(seal.large.len() < 20_000, "{} bytes", seal.large.len());
    }

    /// Картинка меньше нужного размера не растягивается.
    #[test]
    fn seal_images_are_never_enlarged() {
        let img = image::RgbaImage::from_pixel(80, 60, image::Rgba([10, 20, 30, 255]));
        let seal = build_seal_images(&png_of(&img)).unwrap();
        assert_eq!((seal.width, seal.height, seal.width_small), (80, 60, 80));
    }
}

// === PUBLIC READ-ONLY HANDLERS ===

pub async fn health_check() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(serde_json::json!({ "status": "ok", "version": "1.0.0" })),
    )
}

pub async fn readiness_check(State(service): State<AppService>) -> Result<impl IntoResponse> {
    service.health_check().await?;
    Ok((
        StatusCode::OK,
        Json(serde_json::json!({
            "status": "ready",
            "checks": {
                "postgres": "ok"
            }
        })),
    ))
}

pub async fn record_analytics_event(
    State(service): State<AppService>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<impl IntoResponse> {
    const MAX_ANALYTICS_BODY: usize = 4096;
    // Замер принимает всех без входа, а значит и наплыв выдуманных событий,
    // которые портят цифры хозяину. 600 в минуту с адреса — десятки читателей за
    // одним выходом в сеть; поток в сотни раз гуще им не бывает.
    service
        .check_hot_limit("analytics", &extract_ip(&headers), 600, 60)
        .await?;
    if body.len() > MAX_ANALYTICS_BODY {
        return Err(AppError::BadRequest(
            "Analytics payload is too large".into(),
        ));
    }

    let content_type = headers
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let req: AnalyticsEventRequest = if content_type.starts_with("text/plain")
        || content_type.starts_with("application/json")
        || content_type.is_empty()
    {
        serde_json::from_slice(&body)
            .map_err(|_| AppError::BadRequest("Invalid analytics payload".into()))?
    } else {
        return Err(AppError::BadRequest(
            "Unsupported analytics content type".into(),
        ));
    };

    service.enqueue_analytics_event(req, &headers).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_get_analytics_overview(
    State(service): State<AppService>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<AdminAnalyticsOverview>> {
    service.refresh_analytics_hot_window_if_due().await?;
    Ok(Json(service.admin_get_analytics_overview(query).await?))
}

pub async fn admin_get_commission_funnel(
    State(service): State<AppService>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<CommissionFunnel>> {
    service.refresh_analytics_hot_window_if_due().await?;
    Ok(Json(service.admin_get_commission_funnel(query).await?))
}

pub async fn admin_get_behaviour(
    State(service): State<AppService>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<crate::services::BehaviourReport>> {
    service.refresh_analytics_hot_window_if_due().await?;
    Ok(Json(service.admin_behaviour(query).await?))
}

pub async fn admin_get_jobs(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::services::JobStatus>>> {
    Ok(Json(service.admin_jobs().await?))
}

pub async fn admin_get_digests(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::db::DigestRow>>> {
    Ok(Json(service.admin_digests().await?))
}

pub async fn admin_rebuild_digest(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::db::DigestRow>>> {
    Ok(Json(service.admin_rebuild_digest().await?))
}

pub async fn admin_get_health(
    State(service): State<AppService>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<crate::services::HealthReport>> {
    service.refresh_analytics_hot_window_if_due().await?;
    Ok(Json(service.admin_health(query).await?))
}

pub async fn admin_get_battle_report(
    State(service): State<AppService>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<crate::services::BattleReport>> {
    Ok(Json(service.admin_battle_report(query).await?))
}

pub async fn admin_get_site_page_engagement(
    State(service): State<AppService>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<SitePageEngagementResponse>> {
    Ok(Json(service.admin_get_site_page_engagement(query).await?))
}

pub async fn admin_get_scene_experiment(
    State(service): State<AppService>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<SceneExperimentResponse>> {
    Ok(Json(service.admin_get_scene_experiment(query).await?))
}

pub async fn admin_get_visitor_sessions(
    State(service): State<AppService>,
    Query(query): Query<AdminVisitorsQuery>,
) -> Result<Json<AdminVisitorSessionsPage>> {
    Ok(Json(service.admin_get_visitor_sessions(query).await?))
}

pub async fn admin_get_visitor_timeline(
    State(service): State<AppService>,
    Path(visitor_hash): Path<String>,
    Query(query): Query<AdminVisitorsQuery>,
) -> Result<Json<Vec<AdminVisitorEvent>>> {
    Ok(Json(
        service
            .admin_get_visitor_timeline(visitor_hash, query)
            .await?,
    ))
}

pub async fn admin_list_figurine_analytics(
    State(service): State<AppService>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<AdminFigurineAnalyticsListPage>> {
    service.refresh_analytics_hot_window_if_due().await?;
    Ok(Json(service.admin_list_figurine_analytics(query).await?))
}

pub async fn admin_get_figurine_analytics(
    State(service): State<AppService>,
    Path(id): Path<String>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<AdminFigurineAnalyticsDetail>> {
    service.refresh_analytics_hot_window_if_due().await?;
    Ok(Json(service.admin_get_figurine_analytics(id, query).await?))
}

/// Lightweight sibling of `admin_get_figurine_analytics`: just the permanent
/// per-day-per-country rollup for the geography map's "one figurine" mode —
/// the full detail endpoint does a lot of extra work (medians, CTA funnel,
/// browsers…) that a map-only view doesn't need.
pub async fn admin_get_figurine_geo_daily(
    State(service): State<AppService>,
    Path(id): Path<String>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<Vec<FigurineGeoDailyPoint>>> {
    service.refresh_analytics_hot_window_if_due().await?;
    Ok(Json(service.admin_get_figurine_geo_daily(id, query).await?))
}

pub async fn admin_backfill_analytics(
    State(service): State<AppService>,
    body: Bytes,
) -> Result<Json<BackfillAnalyticsResponse>> {
    let req: BackfillAnalyticsRequest = if body.is_empty() {
        BackfillAnalyticsRequest::default()
    } else {
        serde_json::from_slice(&body)
            .map_err(|_| AppError::BadRequest("Invalid backfill payload".into()))?
    };
    Ok(Json(service.admin_backfill_analytics(req).await?))
}

pub async fn admin_get_life_of_house_trend(
    State(service): State<AppService>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<LifeOfHouseTrend>> {
    Ok(Json(service.admin_get_life_of_house_trend(query).await?))
}

pub async fn admin_list_analytics_annotations(
    State(service): State<AppService>,
    Query(query): Query<AdminAnalyticsQuery>,
) -> Result<Json<Vec<AnalyticsAnnotation>>> {
    Ok(Json(service.admin_list_analytics_annotations(query).await?))
}

pub async fn admin_create_analytics_annotation(
    State(service): State<AppService>,
    Json(req): Json<CreateAnnotationRequest>,
) -> Result<Json<AnalyticsAnnotation>> {
    Ok(Json(service.admin_create_analytics_annotation(req).await?))
}

pub async fn admin_delete_analytics_annotation(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<StatusCode> {
    let id = uuid::Uuid::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid annotation id".into()))?;
    service.admin_delete_analytics_annotation(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/*pub async fn get_sync_manifest(
    State(service): State<AppService>
) -> Result<Json<Manifest>> {
    //let manifest = service.generate_manifest().await?;
    Ok(Json(manifest))
}*/

#[derive(serde::Deserialize)]
pub struct ListParams {
    visible: Option<bool>,
    status: Option<String>,
    search: Option<String>,
    sort: Option<String>,
    page: Option<i64>,
    #[serde(rename = "perPage")]
    per_page: Option<i64>,
    /// Accepted as an alias for `perPage`. The web client asked for `?limit=N` for a
    /// long time; serde dropped the unknown key without a word, `per_page` stayed None,
    /// and the service's `unwrap_or(i64::MAX)` then served the whole catalogue to a
    /// caller that had explicitly asked for thirty rows. The client now sends `perPage`,
    /// but a page cap silently meaning "no cap" is the kind of trap that should not be
    /// left armed for the next caller — or for a stale bundle still in someone's cache.
    limit: Option<i64>,
}

pub async fn list_figurines(
    State(service): State<AppService>,
    State(config): State<Config>,
    headers: HeaderMap,
    Query(params): Query<ListParams>,
) -> Result<Json<crate::models::FigurinesPage>> {
    let visible_only = params.visible.unwrap_or(true);

    // `visible=false` does not mean "show me the hidden ones" to the repository — it means
    // "drop the visibility filter ENTIRELY", and with it the first-look gate that holds a
    // work out of the public archive until its hour (see get_all_figurines). This route
    // carries no auth layer, so until now `GET /figurines?visible=false` handed any
    // anonymous caller the unpublished work and the not-yet-released work, and the client
    // was the only thing pretending otherwise (getAllFigurinesAdmin attaches a token). The
    // admin already sends that token; require it.
    if !visible_only {
        let authorized = bearer_token(&headers).is_some_and(|t| t == config.admin_api_key);
        if !authorized {
            tracing::warn!(
                target: "gotiga_server::auth",
                event = "list_figurines_unfiltered",
                outcome = "rejected",
                "anonymous request for the unfiltered figurine list"
            );
            return Err(AppError::Unauthorized);
        }
    }

    let query = crate::models::FigurineQuery {
        status: params.status,
        search: params.search,
        sort: params.sort,
        page: params.page,
        per_page: params.per_page.or(params.limit).map(|n| n.clamp(1, 200)),
    };
    let page = service.list_figurines(visible_only, query).await?;
    Ok(Json(page))
}

pub async fn get_figurine(
    State(service): State<AppService>,
    State(config): State<Config>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<FigurineDto>> {
    // Скрытая работа читается только хранителем: витрина её прячет, но прямой
    // адрес (uuid или слаг) отдавал её целиком любому.
    let is_admin = bearer_token(&headers).is_some_and(|t| t == config.admin_api_key);
    let dto = service.get_figurine_details(id, is_admin).await?;
    Ok(Json(dto))
}

pub async fn list_in_progress_figurines(
    State(service): State<AppService>,
) -> Result<Json<Vec<FigurineListItemDto>>> {
    let list = service.list_in_progress_figurines().await?;
    Ok(Json(list))
}

pub async fn list_first_look_figurines(
    State(service): State<AppService>,
) -> Result<Json<Vec<FigurineListItemDto>>> {
    let list = service.list_first_look_figurines().await?;
    Ok(Json(list))
}

// Combined GET dispatcher: /content/texts/:param (author | workshop)
pub async fn get_texts_by_param(
    State(service): State<AppService>,
    Path(param): Path<String>,
) -> Result<axum::response::Response> {
    match param.as_str() {
        "author" => {
            let texts = service.get_author_texts().await?;
            Ok(Json(texts).into_response())
        }
        "workshop" => {
            let items = service.get_workshop_items().await?;
            Ok(Json(items).into_response())
        }
        _ => Err(AppError::NotFound(format!(
            "Unknown text category: {}",
            param
        ))),
    }
}

// === ADMIN AUTH ===

/// Сравнение без раннего выхода: время не зависит от того, где первое отличие.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let mut diff = a.len() ^ b.len();
    for i in 0..a.len().max(b.len()) {
        diff |= (a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0)) as usize;
    }
    diff == 0
}

pub async fn admin_login(
    State(config): State<Config>,
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(creds): Json<LoginRequest>,
) -> Result<Json<serde_json::Value>> {
    if config.dev_open_admin {
        tracing::warn!(
            target: "gotiga_server::auth",
            event = "admin_login",
            outcome = "ok_dev_open",
            "admin login without credentials (DEV_ADMIN_NO_LOGIN, local only)"
        );
        return Ok(Json(serde_json::json!({ "token": config.admin_api_key })));
    }
    // Десять попыток за четверть часа с адреса: перебор пароля иначе ничем не
    // ограничен, а в ответ на удачную попытку уходит бессрочный ключ.
    service
        .check_rate_limit("admin_login", &extract_ip(&headers), 10, 900)
        .await?;
    // Обе половины сравниваются всегда, без раннего выхода по первому несовпадению.
    let login_ok = constant_time_eq(creds.login.as_bytes(), config.admin_login.as_bytes());
    let password_ok = constant_time_eq(creds.password.as_bytes(), config.admin_password.as_bytes());
    if login_ok & password_ok {
        tracing::info!(
            target: "gotiga_server::auth",
            event = "admin_login",
            outcome = "ok",
            "admin login accepted"
        );
        Ok(Json(serde_json::json!({ "token": config.admin_api_key })))
    } else {
        tracing::warn!(
            target: "gotiga_server::auth",
            event = "admin_login",
            outcome = "rejected",
            "admin login rejected"
        );
        Err(AppError::Unauthorized)
    }
}

// === ADMIN FIGURINE CRUD ===

pub async fn save_figurine(
    State(service): State<AppService>,
    Json(req): Json<SaveFigurineRequest>,
) -> Result<StatusCode> {
    let fig_id = req.id.clone();
    service.save_figurine(req).await?;
    // Best-effort: refresh this work's search embedding in the background so the
    // "Хранитель" stays current without blocking the save. No-op when embedding
    // weights aren't bundled, and its content-hash skips unchanged text.
    if let Ok(uuid) = Uuid::parse_str(fig_id.trim()) {
        let svc = service.clone();
        tokio::spawn(async move {
            if let Err(e) = svc.reindex_figurine_embedding(uuid).await {
                tracing::warn!(target: "gotiga_server::embed", error = %e, "background reindex failed");
            }
        });
    }
    Ok(StatusCode::OK)
}

pub async fn delete_figurine(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<StatusCode> {
    service.delete_figurine(id).await?;
    Ok(StatusCode::OK)
}

/// Admin: generate depth maps for a figurine's images on demand (the per-card
/// button). Runs Depth-Anything in-process (candle, CPU).
pub async fn admin_generate_figurine_depth(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse> {
    let summary = service.generate_figurine_depth(id).await?;
    Ok(Json(summary))
}

// === SEMANTIC SEARCH ("Хранитель") ===

#[derive(serde::Deserialize)]
pub struct SearchParams {
    pub q: Option<String>,
    pub limit: Option<i64>,
}

/// Public: rank the archive for a natural-language query (hybrid: e5 vector +
/// fuzzy + lexical, fused with RRF). Empty when the query is blank. Degrades to
/// fuzzy+lexical when embedding weights are not bundled.
pub async fn semantic_search(
    State(service): State<AppService>,
    headers: HeaderMap,
    Query(params): Query<SearchParams>,
) -> Result<Json<Vec<SemanticHit>>> {
    // Каждый поиск гоняет кодировщик (процессор, один на всех под замком) и
    // читает все векторы из базы. Без предела сотня запросов в секунду клала
    // бы весь сайт, а не только поиск. 30 в минуту с адреса — с запасом на
    // живой набор текста; повторный вопрос отвечается из кэша.
    service
        .check_hot_limit("search", &extract_ip(&headers), 30, 60)
        .await?;
    // Bound the query length before it reaches the (CPU-bound, mutex-serialised)
    // encoder. The tokenizer also truncates to MAX_TOKENS, but capping characters
    // first keeps a hostile 100 KB "query" from doing pointless tokeniser work on
    // a small public box. 400 chars is far beyond any real search phrase.
    let q: String = params.q.unwrap_or_default().chars().take(400).collect();
    let limit = params.limit.unwrap_or(60).clamp(1, 200) as usize;
    let hits = service.semantic_search(&q, limit).await?;
    Ok(Json(hits))
}

/// Публичный: поиск по всему сайту — работы, небылицы, листы вестника и карты —
/// одним списком по убыванию оценки. Пусто, если запрос пуст или не про сайт.
/// Предел тот же, что у `/search`: кодировщик один на всех.
pub async fn site_search(
    State(service): State<AppService>,
    headers: HeaderMap,
    Query(params): Query<SearchParams>,
) -> Result<Json<Vec<SiteHit>>> {
    service
        .check_hot_limit("search", &extract_ip(&headers), 30, 60)
        .await?;
    let q: String = params.q.unwrap_or_default().chars().take(300).collect();
    let limit = params.limit.unwrap_or(30).clamp(1, 100) as usize;
    Ok(Json(service.site_search(&q, limit).await?))
}

/// Admin: (re)build the search embeddings for every visible work. Cheap after the
/// first run — unchanged works are skipped via a content hash.
pub async fn admin_reindex_embeddings(
    State(service): State<AppService>,
) -> Result<Json<EmbedIndexSummary>> {
    let summary = service.reindex_all_embeddings().await?;
    Ok(Json(summary))
}

/// Admin: что у работ и байек не доделано (помощник админки).
pub async fn admin_readiness(
    State(service): State<AppService>,
) -> Result<Json<ReadinessReport>> {
    Ok(Json(service.admin_readiness().await?))
}

#[derive(serde::Deserialize)]
pub struct MissingTranslationsQuery {
    /// Языки через запятую: `es,de,it`.
    pub langs: String,
    pub limit: Option<usize>,
    pub skip: Option<usize>,
}

/// Admin: работы, у которых на выбранных языках не хватает текстов или подписей фото.
pub async fn admin_missing_translations(
    State(service): State<AppService>,
    Query(q): Query<MissingTranslationsQuery>,
) -> Result<Json<crate::services::MissingTranslations>> {
    let langs: Vec<String> = q.langs.split(',').map(str::to_string).collect();
    Ok(Json(service.missing_translations(&langs, q.limit, q.skip).await?))
}

#[derive(serde::Deserialize)]
pub struct TranslationSectionsQuery {
    pub langs: String,
}

/// Admin: сколько записей каждого раздела вкладки «Переводы» без перевода.
pub async fn admin_translation_sections(
    State(service): State<AppService>,
    Query(q): Query<TranslationSectionsQuery>,
) -> Result<Json<Vec<crate::services::TranslationSectionCount>>> {
    let langs: Vec<String> = q.langs.split(',').map(str::to_string).collect();
    Ok(Json(service.translation_section_counts(&langs).await?))
}

#[derive(serde::Deserialize)]
pub struct SectionMissingQuery {
    pub langs: String,
    pub limit: Option<usize>,
    pub skip: Option<usize>,
}

/// Admin: записи раздела, которым не хватает текстов на выбранных языках.
pub async fn admin_missing_section(
    State(service): State<AppService>,
    Path(section): Path<String>,
    Query(q): Query<SectionMissingQuery>,
) -> Result<Json<crate::services::SectionMissing>> {
    let langs: Vec<String> = q.langs.split(',').map(str::to_string).collect();
    Ok(Json(service.missing_section(&section, &langs, q.limit, q.skip).await?))
}

/// Admin: сохранить переводы записей раздела разом.
pub async fn admin_import_section(
    State(service): State<AppService>,
    Json(body): Json<crate::services::SectionImport>,
) -> Result<Json<crate::services::TranslationImportReport>> {
    Ok(Json(service.import_section(body).await?))
}

/// Admin: сохранить переводы многих работ разом.
pub async fn admin_import_translations(
    State(service): State<AppService>,
    Json(body): Json<crate::services::TranslationImport>,
) -> Result<Json<crate::services::TranslationImportReport>> {
    Ok(Json(service.import_translations(body).await?))
}

/// Admin: read a work's backstage visual caption (search-only; never public).
pub async fn admin_get_figurine_caption(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let caption = service.get_figurine_caption(id).await?;
    Ok(Json(serde_json::json!({ "caption": caption })))
}

#[derive(serde::Deserialize)]
pub struct CaptionBody {
    pub caption: Option<String>,
}

/// Admin: set (blank clears) a work's backstage visual caption. Written by the
/// offline captioner (deploy/caption_figurines.py) and by any review UI; triggers
/// a re-embed so the caption is searchable immediately.
pub async fn admin_set_figurine_caption(
    State(service): State<AppService>,
    Path(id): Path<String>,
    Json(body): Json<CaptionBody>,
) -> Result<StatusCode> {
    service.set_figurine_caption(id, body.caption).await?;
    Ok(StatusCode::OK)
}

/// Admin: read a work's Pinterest SEO description (feed.xml only; never public).
pub async fn admin_get_figurine_pinterest_description(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let description = service.get_figurine_pinterest_description(id).await?;
    Ok(Json(serde_json::json!({ "description": description })))
}

#[derive(serde::Deserialize)]
pub struct PinterestDescriptionBody {
    pub description: Option<String>,
}

/// Admin: set (blank clears) a work's Pinterest SEO description.
pub async fn admin_set_figurine_pinterest_description(
    State(service): State<AppService>,
    Path(id): Path<String>,
    Json(body): Json<PinterestDescriptionBody>,
) -> Result<StatusCode> {
    service
        .set_figurine_pinterest_description(id, body.description)
        .await?;
    Ok(StatusCode::OK)
}

// === ADMIN MEDIA UPLOAD ===

pub async fn upload_file(
    State(_service): State<AppService>,
    State(config): State<Config>,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>> {
    // Buffered first, acted on after the loop — same order-independent shape as
    // replace_media_everywhere below. An earlier version acted on `file` the moment it
    // saw it, which meant the optional `nameHint` field (the figurine's title, for
    // image_id_with_hint) was silently dropped with no error if a client happened to
    // send `file` first; buffering removes that footgun entirely rather than just
    // documenting it.
    let mut name_hint: Option<String> = None;
    let mut file_name: Option<String> = None;
    let mut file_data: Option<Bytes> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "nameHint" {
            name_hint = field.text().await.ok().filter(|s| !s.trim().is_empty());
        } else if name == "file" {
            file_name = Some(field.file_name().unwrap_or("file").to_string());
            file_data = Some(
                field
                    .bytes()
                    .await
                    .map_err(|e| AppError::Io(std::io::Error::other(e)))?,
            );
        }
    }

    let filename =
        file_name.ok_or_else(|| AppError::BadRequest("No file field found".to_string()))?;
    let data = file_data.ok_or_else(|| AppError::BadRequest("No file field found".to_string()))?;
    let ext = std::path::Path::new(&filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("bin")
        .to_lowercase();

    let subdir = media_subdir_for_ext(ext.as_str())
        .ok_or_else(|| AppError::BadRequest(format!("Unsupported media extension: {}", ext)))?;
    if subdir == "images" {
        let payload = save_image_variants(&config.upload_dir, &data, name_hint.as_deref()).await?;
        tracing::info!(
            target: "gotiga_server::media",
            event = "media_uploaded",
            media_type = "images",
            bytes = data.len(),
            outcome = "ok",
            "media uploaded"
        );
        return Ok(Json(payload));
    }

    let media_dir = format!("{}/{}", config.upload_dir, subdir);
    fs::create_dir_all(&media_dir).await.map_err(AppError::Io)?;

    let file_id = Uuid::new_v4();
    let file_name = format!("{}.{}", file_id, ext);
    let full_path = format!("{}/{}", media_dir, file_name);
    let mut file = fs::File::create(&full_path).await.map_err(AppError::Io)?;
    file.write_all(&data).await.map_err(AppError::Io)?;

    let relative_path = format!("{}/{}", subdir, file_name);
    let url = public_static_url(&relative_path);
    tracing::info!(
        target: "gotiga_server::media",
        event = "media_uploaded",
        media_type = subdir,
        path = %relative_path,
        bytes = data.len(),
        outcome = "ok",
        "media uploaded"
    );
    Ok(Json(serde_json::json!({
        "url": url,
        "relativePath": relative_path
    })))
}

pub async fn get_media_inventory(
    State(service): State<AppService>,
) -> Result<Json<MediaInventoryDto>> {
    Ok(Json(service.media_inventory().await?))
}

pub async fn get_unused_media_report(
    State(service): State<AppService>,
) -> Result<Json<MediaCleanupReportDto>> {
    Ok(Json(service.unused_media_report().await?))
}

pub async fn cleanup_unused_media(
    State(service): State<AppService>,
) -> Result<Json<serde_json::Value>> {
    let removed = service.cleanup_unused_media().await?;
    Ok(Json(serde_json::json!({ "removed": removed })))
}

pub async fn replace_media_everywhere(
    State(service): State<AppService>,
    State(config): State<Config>,
    mut multipart: Multipart,
) -> Result<Json<MediaReplaceResultDto>> {
    let mut target_path: Option<String> = None;
    let mut file_name: Option<String> = None;
    let mut file_data: Option<Bytes> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "targetPath" {
            let value = field
                .text()
                .await
                .map_err(|e| AppError::BadRequest(e.to_string()))?;
            target_path = Some(clean_static_path(&value, &config.public_url));
        } else if name == "file" {
            file_name = Some(field.file_name().unwrap_or("file").to_string());
            file_data = Some(
                field
                    .bytes()
                    .await
                    .map_err(|e| AppError::Io(std::io::Error::other(e)))?,
            );
        }
    }

    let target_path =
        target_path.ok_or_else(|| AppError::BadRequest("Missing targetPath".to_string()))?;
    let file_name = file_name.ok_or_else(|| AppError::BadRequest("Missing file".to_string()))?;
    let data = file_data.ok_or_else(|| AppError::BadRequest("Missing file data".to_string()))?;
    let target_subdir = replacement_subdir_for_target(&target_path).ok_or_else(|| {
        AppError::BadRequest(format!("Unsupported managed media path: {}", target_path))
    })?;
    let ext = std::path::Path::new(&file_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("bin")
        .to_lowercase();

    let result = if target_subdir == "images" {
        if media_subdir_for_ext(ext.as_str()) != Some("images") {
            return Err(AppError::BadRequest(format!(
                "Replacement must be an image, got {}",
                ext
            )));
        }
        let payload = save_image_variants(&config.upload_dir, &data, None).await?;
        let new_path = payload
            .get("relativePath")
            .and_then(|v| v.as_str())
            .ok_or_else(|| AppError::Internal("Missing replacement relativePath".to_string()))?;
        let original_path = payload.get("originalRelativePath").and_then(|v| v.as_str());
        let thumb_path = payload.get("thumbRelativePath").and_then(|v| v.as_str());
        service
            .replace_media_everywhere(&target_path, new_path, original_path, thumb_path)
            .await?
    } else {
        let expected_subdir = media_subdir_for_ext(ext.as_str()).ok_or_else(|| {
            AppError::BadRequest(format!("Unsupported replacement extension: {}", ext))
        })?;
        if target_subdir != "backgrounds" && target_subdir != expected_subdir {
            return Err(AppError::BadRequest(format!(
                "Replacement type does not match target {}",
                target_path
            )));
        }
        let new_path =
            save_regular_media_file(&config.upload_dir, target_subdir, &ext, &data).await?;
        service
            .replace_media_everywhere(&target_path, &new_path, None, None)
            .await?
    };

    tracing::info!(
        target: "gotiga_server::media",
        event = "media_replace_uploaded",
        target_path = %target_path,
        updated_references = result.updated_references,
        bytes = data.len(),
        outcome = "ok",
        "media replacement uploaded"
    );
    Ok(Json(result))
}

// === SHOWING ROOMS (the house wakes) ===

pub async fn get_showing_rooms(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::ShowingRoomDto>>> {
    let rooms = service.get_showing_rooms().await?;
    Ok(Json(rooms))
}

pub async fn save_showing_room(
    State(service): State<AppService>,
    Json(req): Json<crate::models::SaveShowingRoomRequest>,
) -> Result<StatusCode> {
    service.save_showing_room(req).await?;
    Ok(StatusCode::OK)
}

pub async fn delete_showing_room(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<StatusCode> {
    service.delete_showing_room(id).await?;
    Ok(StatusCode::OK)
}

// === ADMIN TEXT CRUD ===

pub async fn save_text(
    State(service): State<AppService>,
    Path(param): Path<String>,
    Json(req): Json<SaveTextRequest>,
) -> Result<StatusCode> {
    let cat = match param.as_str() {
        "author" => TextCategory::Author,
        "workshop" => TextCategory::Workshop,
        _ => return Err(AppError::BadRequest(format!("Unknown category: {}", param))),
    };
    service.save_text(cat, req).await?;
    Ok(StatusCode::OK)
}

pub async fn delete_text(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<StatusCode> {
    service.delete_text_item(id).await?;
    Ok(StatusCode::OK)
}

// === ADMIN BACKGROUND ===

pub async fn get_main_background(
    State(service): State<AppService>,
) -> Result<Json<serde_json::Value>> {
    let url = service.get_background().await?;
    Ok(Json(serde_json::json!({ "url": url })))
}

/// Cap + recompress an admin-uploaded main background so an unedited camera
/// JPEG or a lossless PNG export never ships to every visitor at whatever
/// size/quality it happened to be uploaded at — this was previously written
/// to disk byte-for-byte, which is exactly how a 275 KB background ended up
/// as the page's LCP element.
///
/// Two widths, same idea as figurine photos: the full file is capped at
/// BACKGROUND_MAX_PX for a wide desktop hero (`50vw` × DPR 2), and a 900px
/// sibling is what a phone actually paints (~422 CSS px × 1.75). Without the
/// 900, srcset had nothing to pick but the full file — ~104 KB of 1359×822
/// for a 422×230 frame. Names are stable (`cabinet-bg-900.{jpg,webp}`) so
/// the client can derive them from the stored URL; see resolveBackgroundSrcset.
const BACKGROUND_MAX_PX: u32 = 1800;
const BACKGROUND_MEDIUM_PX: u32 = 900;
const BACKGROUND_JPEG_QUALITY: u8 = 86;
const BACKGROUND_MEDIUM_JPEG: &str = "cabinet-bg-900.jpg";
const BACKGROUND_MEDIUM_WEBP: &str = "cabinet-bg-900.webp";

struct BackgroundVariant {
    jpeg: Vec<u8>,
    webp: Vec<u8>,
    medium_jpeg: Vec<u8>,
    medium_webp: Vec<u8>,
}

fn fit_within(image: &image::DynamicImage, max_px: u32) -> image::RgbImage {
    // Never upscale: this same function reprocesses an already-capped background on
    // every server boot (see backfill_background_image below), and `resize` scales
    // *to fit* the box, which would blow up a smaller image back up to it.
    if image.width() <= max_px && image.height() <= max_px {
        image.to_rgb8()
    } else {
        image.resize(max_px, max_px, FilterType::Lanczos3).to_rgb8()
    }
}

fn process_background_image(data: &[u8]) -> Result<BackgroundVariant> {
    if data.len() > MAX_IMAGE_BYTES {
        return Err(AppError::BadRequest("Image file is too large".into()));
    }
    let image = image::load_from_memory(data)
        .map_err(|e| AppError::BadRequest(format!("Invalid image file: {}", e)))?;
    if (image.width() as u64) * (image.height() as u64) > MAX_IMAGE_PIXELS {
        return Err(AppError::BadRequest(
            "Image dimensions are too large".into(),
        ));
    }
    let full = fit_within(&image, BACKGROUND_MAX_PX);
    let medium = fit_within(&image, BACKGROUND_MEDIUM_PX);
    Ok(BackgroundVariant {
        jpeg: encode_jpeg_bytes(&full, BACKGROUND_JPEG_QUALITY)?,
        webp: encode_webp_bytes(&full)?,
        medium_jpeg: encode_jpeg_bytes(&medium, BACKGROUND_JPEG_QUALITY)?,
        medium_webp: encode_webp_bytes(&medium)?,
    })
}

/// Startup fixup for a main background that predates this pipeline: missing
/// WebP sibling, and/or missing 900px mobile sibling. Idempotent: presence of
/// both cabinet-bg.webp AND cabinet-bg-900.webp means it's done. The 900px
/// file is the one that matters for a live site that already has WebP — that
/// used to return early and never write the mobile rendition. Detached and
/// silent on failure — a missing sibling degrades savings, not correctness,
/// and must never hold up the listener.
pub async fn backfill_background_image(upload_dir: String) {
    let bg_dir = std::path::Path::new(&upload_dir).join("backgrounds");

    // Find whatever cabinet-bg.* is already on disk. The *old* upload handler kept
    // the uploaded file's original extension (so this may be .jpeg, not .jpg — a
    // fresh upload today always writes .jpg, but this backfill is precisely for
    // whatever predates that). The path is left as-is rather than renamed to .jpg:
    // renaming would require updating the URL stored in settings too, and there is
    // no reason to touch that when recompressing in place works just as well.
    let mut entries = match fs::read_dir(&bg_dir).await {
        Ok(e) => e,
        Err(_) => return, // no backgrounds dir — nothing has ever been uploaded
    };
    let mut jpg_path = None;
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        let is_cabinet_bg = path.file_stem().and_then(|s| s.to_str()) == Some("cabinet-bg");
        let is_jpeg = matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("jpg") | Some("jpeg")
        );
        if is_cabinet_bg && is_jpeg {
            jpg_path = Some(path);
            break;
        }
    }
    let Some(jpg_path) = jpg_path else {
        return; // no background uploaded yet (or it's some other format — leave it)
    };

    let webp_path = jpg_path.with_extension("webp");
    let medium_jpg_path = bg_dir.join(BACKGROUND_MEDIUM_JPEG);
    let medium_webp_path = bg_dir.join(BACKGROUND_MEDIUM_WEBP);
    let webp_ok = fs::metadata(&webp_path).await.is_ok();
    let medium_ok = fs::metadata(&medium_jpg_path).await.is_ok()
        && fs::metadata(&medium_webp_path).await.is_ok();
    if webp_ok && medium_ok {
        return;
    }

    let Ok(data) = fs::read(&jpg_path).await else {
        return;
    };

    let variant = match tokio::task::spawn_blocking(move || process_background_image(&data)).await {
        Ok(Ok(v)) => v,
        _ => {
            tracing::warn!(
                "background backfill: failed to process {}",
                jpg_path.display()
            );
            return;
        }
    };

    // Full JPEG is only rewritten when the WebP sibling is also missing — that's
    // the pre-pipeline case. If WebP already exists, the stored URL's bytes stay
    // put (a later run must not clobber them while adding the 900px pair).
    if !webp_ok {
        if let Err(e) = fs::write(&jpg_path, &variant.jpeg).await {
            tracing::warn!(
                "background backfill: failed to write {}: {}",
                jpg_path.display(),
                e
            );
            return;
        }
        if let Err(e) = fs::write(&webp_path, &variant.webp).await {
            tracing::warn!(
                "background backfill: failed to write {}: {}",
                webp_path.display(),
                e
            );
        }
    }
    if !medium_ok {
        if let Err(e) = fs::write(&medium_jpg_path, &variant.medium_jpeg).await {
            tracing::warn!(
                "background backfill: failed to write {}: {}",
                medium_jpg_path.display(),
                e
            );
        }
        if let Err(e) = fs::write(&medium_webp_path, &variant.medium_webp).await {
            tracing::warn!(
                "background backfill: failed to write {}: {}",
                medium_webp_path.display(),
                e
            );
        }
    }
}

pub async fn upload_main_background(
    State(service): State<AppService>,
    State(config): State<Config>,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            let filename = field.file_name().unwrap_or("bg.jpg").to_string();
            let ext = std::path::Path::new(&filename)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("jpg")
                .to_lowercase();
            if media_subdir_for_ext(ext.as_str()) != Some("images") {
                return Err(AppError::BadRequest(format!(
                    "Unsupported background extension: {}",
                    ext
                )));
            }
            let data = field
                .bytes()
                .await
                .map_err(|e| AppError::Io(std::io::Error::other(e)))?;

            // Always re-encoded to JPEG+WebP below, so the files on disk are always
            // cabinet-bg.jpg/.webp plus the 900px pair, regardless of what format was
            // uploaded — this also stops old uploads in a different format piling up
            // as orphaned files. The WebP sibling is found by the client via
            // resolveWebpUrl's .jpg→.webp rewrite; the 900px pair via
            // resolveBackgroundSrcset.
            let data_owned = data.to_vec();
            let variant =
                tokio::task::spawn_blocking(move || process_background_image(&data_owned))
                    .await
                    .map_err(|e| {
                        AppError::Internal(format!("Image processing task failed: {}", e))
                    })??;

            let bg_dir = format!("{}/backgrounds", config.upload_dir);
            fs::create_dir_all(&bg_dir).await.map_err(AppError::Io)?;

            let file_name = "cabinet-bg.jpg".to_string();
            let full_path = format!("{}/{}", bg_dir, file_name);
            let mut file = fs::File::create(&full_path).await.map_err(AppError::Io)?;
            file.write_all(&variant.jpeg).await.map_err(AppError::Io)?;

            let webp_path = format!("{}/cabinet-bg.webp", bg_dir);
            let mut webp_file = fs::File::create(&webp_path).await.map_err(AppError::Io)?;
            webp_file
                .write_all(&variant.webp)
                .await
                .map_err(AppError::Io)?;

            let medium_jpg_path = format!("{}/{}", bg_dir, BACKGROUND_MEDIUM_JPEG);
            let mut medium_jpg = fs::File::create(&medium_jpg_path)
                .await
                .map_err(AppError::Io)?;
            medium_jpg
                .write_all(&variant.medium_jpeg)
                .await
                .map_err(AppError::Io)?;
            let medium_webp_path = format!("{}/{}", bg_dir, BACKGROUND_MEDIUM_WEBP);
            let mut medium_webp = fs::File::create(&medium_webp_path)
                .await
                .map_err(AppError::Io)?;
            medium_webp
                .write_all(&variant.medium_webp)
                .await
                .map_err(AppError::Io)?;

            // Sweep any cabinet-bg.* left by an older upload — the handler used to keep
            // the uploaded file's own extension, so a .jpeg (or .png) from before this
            // pipeline would otherwise sit here forever, unreferenced by settings yet
            // still served: the prerendered pages built while it was current still carry
            // its URL in their og:image, so leaving it behind means the site keeps
            // advertising last month's background to every link preview.
            if let Ok(mut entries) = fs::read_dir(&bg_dir).await {
                while let Ok(Some(entry)) = entries.next_entry().await {
                    let path = entry.path();
                    let is_cabinet_bg =
                        path.file_stem().and_then(|s| s.to_str()) == Some("cabinet-bg");
                    let is_current = matches!(
                        path.extension().and_then(|e| e.to_str()),
                        Some("jpg") | Some("webp")
                    );
                    if is_cabinet_bg && !is_current {
                        let _ = fs::remove_file(&path).await;
                    }
                }
            }

            let relative = format!("/static/backgrounds/{}", file_name);
            service.set_background(relative.clone()).await?;
            let public_url = service.get_background().await?.unwrap_or(relative);
            return Ok(Json(serde_json::json!({ "url": public_url })));
        }
    }
    Err(AppError::BadRequest("No file field found".to_string()))
}

pub async fn get_home_content(State(service): State<AppService>) -> Result<Json<HomeContent>> {
    let content = service.get_home_content().await?;
    Ok(Json(content))
}

pub async fn save_home_content(
    State(service): State<AppService>,
    Json(content): Json<HomeContent>,
) -> Result<StatusCode> {
    service.save_home_content(content).await?;
    Ok(StatusCode::OK)
}

// === AUTHOR PROFILE ===

pub async fn get_author_profile(
    State(service): State<AppService>,
) -> Result<Json<crate::models::AuthorProfile>> {
    let profile = service.get_author_profile().await?;
    Ok(Json(profile))
}

pub async fn save_author_profile(
    State(service): State<AppService>,
    Json(profile): Json<crate::models::AuthorProfile>,
) -> Result<StatusCode> {
    service.save_author_profile(profile).await?;
    Ok(StatusCode::OK)
}

// === ORDERS ===

pub async fn create_order(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(order): Json<crate::models::OrderRequest>,
) -> Result<Json<crate::models::OrderCreatedResponse>> {
    service
        .check_rate_limit("order", &extract_ip(&headers), 15, 3600)
        .await?;
    // Tie the order to the account when the request carries a valid session, so it
    // shows up in the sender's profile — not only in the admin panel.
    let user_id = if let Some(token) = bearer_token(&headers) {
        service
            .get_user_from_session(token)
            .await
            .ok()
            .map(|u| u.id)
    } else {
        None
    };
    let saved = service.create_order(&order, user_id).await?;
    Ok(Json(crate::models::OrderCreatedResponse {
        cancel_token: saved.cancel_token,
    }))
}

pub async fn get_notify_by_token(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<Json<crate::models::NotifyInfo>> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    service
        .get_notify_by_token(&token)
        .await?
        .map(Json)
        .ok_or_else(|| crate::error::AppError::NotFound("Subscription not found".to_string()))
}

pub async fn cancel_notify_by_token(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<StatusCode> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    service.cancel_notify_by_token(&token).await?;
    Ok(StatusCode::OK)
}

pub async fn list_orders(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<crate::models::OrdersPage>> {
    let status = params.get("status").map(|s| s.as_str());
    let mode = params
        .get("mode")
        .map(|s| s.as_str())
        .filter(|s| !s.is_empty());
    if let Some(mode) = mode
        && !matches!(mode, "request" | "question" | "notify" | "reserve")
    {
        return Err(AppError::BadRequest(
            "Invalid order mode filter".to_string(),
        ));
    }
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = params
        .get("perPage")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    let page_data = service.list_orders(status, mode, page, per_page).await?;
    Ok(Json(page_data))
}

pub async fn update_order_status(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::UpdateOrderStatusRequest>,
) -> Result<StatusCode> {
    service.update_order_status(id, &body).await?;
    Ok(StatusCode::OK)
}

// === COMMISSIONS ===

pub async fn create_commission(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(req): Json<crate::models::CommissionRequest>,
) -> Result<Json<crate::models::CommissionCreatedResponse>> {
    // Honeypot: real users never fill `website`. Pretend success, save nothing.
    if req
        .website
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
    {
        return Ok(Json(crate::models::CommissionCreatedResponse {
            id: Uuid::new_v4().to_string(),
            claim_token: Uuid::new_v4().to_string().replace('-', ""),
        }));
    }

    let ip = extract_ip(&headers);
    service.check_commission_rate_limit(&ip).await?;

    // Способы связи, описание и выбранные признаки проверяет служба
    // (`create_commission`): те же проверки нужны и тестам, и любой другой двери.
    if req.description.chars().count() > 5000 {
        return Err(AppError::BadRequest("Description is too long.".into()));
    }
    if req.attachment_urls.len() > 5 {
        return Err(AppError::BadRequest("Too many attachments.".into()));
    }
    if req
        .source_figurine_id
        .as_deref()
        .map(|s| s.trim().chars().count() > 80)
        .unwrap_or(false)
    {
        return Err(AppError::BadRequest(
            "Source figurine id is too long.".into(),
        ));
    }
    if req
        .similar_keep_note
        .as_deref()
        .map(|s| s.chars().count() > 1000)
        .unwrap_or(false)
        || req
            .similar_change_note
            .as_deref()
            .map(|s| s.chars().count() > 1000)
            .unwrap_or(false)
    {
        return Err(AppError::BadRequest("Similar notes are too long.".into()));
    }
    if req.similar_tags.len() > 12 {
        return Err(AppError::BadRequest("Too many similar tags.".into()));
    }

    // If the requester is logged in, attach their account immediately.
    let user = if let Some(token) = bearer_token(&headers) {
        service.get_user_from_session(token).await.ok()
    } else {
        None
    };

    // Гость прикладывает только фото, загруженные через `/commissions/uploads`.
    let created = service.create_commission(&req, user.is_some()).await?;
    if let Some(u) = user {
        let _ = service.claim_commission(&created.claim_token, u.id).await;
    }
    Ok(Json(created))
}

pub async fn get_commission_by_token(
    State(service): State<AppService>,
    Path(token): Path<String>,
) -> Result<Json<crate::models::CommissionDto>> {
    service
        .get_commission_by_token(&token)
        .await?
        .map(Json)
        .ok_or_else(|| AppError::NotFound("Commission not found".to_string()))
}

pub async fn user_claim_commission(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::ClaimCommissionRequest>,
) -> Result<Json<crate::models::CommissionDto>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    Ok(Json(
        service.claim_commission(&body.claim_token, user.id).await?,
    ))
}

pub async fn user_list_commissions(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    // Adopt orphan petitions sent from this account's email (guest petitions, or
    // ones whose claim token was lost when localStorage was cleared) before listing.
    // Только подтверждённая почта: названный адрес — ещё не дверь (§ 16.3), иначе
    // чужие прошения забирал бы любой, кто вписал в профиль почту жертвы.
    if user.email_confirmed()
        && let Some(email) = user.email.as_deref()
    {
        let _ = service.adopt_commissions_by_email(user.id, email).await;
    }
    let commissions = service.get_user_commissions(user.id).await?;
    Ok(Json(serde_json::json!({ "commissions": commissions })))
}

pub async fn user_edit_commission(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::EditCommissionRequest>,
) -> Result<Json<crate::models::CommissionDto>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    Ok(Json(
        service.edit_commission(id, Some(user.id), &body).await?,
    ))
}

pub async fn user_delete_commission(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    service.delete_commission(id, Some(user.id)).await?;
    Ok(StatusCode::OK)
}

/// Authenticated media upload for ordinary users (commission references, chat
/// attachments). Mirrors the admin /upload but gated on a user session and
/// restricted to images.
pub async fn user_upload_file(
    State(service): State<AppService>,
    State(config): State<Config>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    // Загрузка пишет на диск и нигде не учитывается, поэтому счёт идёт по имени:
    // за час и за сутки. Живому человеку к прошению нужны единицы картинок.
    service
        .check_rate_limit("user_upload_hour", &user.id.to_string(), 20, 3600)
        .await?;
    service
        .check_rate_limit("user_upload_day", &user.id.to_string(), 60, 86_400)
        .await?;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        if field.name().unwrap_or("") == "file" {
            let filename = field.file_name().unwrap_or("file").to_string();
            let ext = std::path::Path::new(&filename)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            let data = field
                .bytes()
                .await
                .map_err(|e| AppError::Io(std::io::Error::other(e)))?;

            if data.len() > 8 * 1024 * 1024 {
                return Err(AppError::BadRequest("Image is too large (max 8MB).".into()));
            }
            if media_subdir_for_ext(&ext) != Some("images") {
                return Err(AppError::BadRequest(
                    "Only image uploads are allowed.".into(),
                ));
            }
            let payload = save_image_variants(&config.upload_dir, &data, None).await?;
            return Ok(Json(payload));
        }
    }
    Err(AppError::BadRequest("No file field found".to_string()))
}

/// Longest side of a photo a guest attaches to a request.
const COMMISSION_PHOTO_PX: u32 = 2000;

/// Guest photo for a request: no sign-in, one file per call, decoded and
/// re-encoded to WebP under `commission/`. The row in `commission_uploads` is
/// what lets a submission claim it (and lets the daily sweep remove it when
/// nobody does).
pub async fn commission_upload(
    State(service): State<AppService>,
    State(config): State<Config>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>> {
    let ip = extract_ip(&headers);
    service
        .check_rate_limit("commission_upload_hour", &ip, 10, 3600)
        .await?;
    service
        .check_rate_limit("commission_upload_day", &ip, 30, 86_400)
        .await?;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        if field.name().unwrap_or("") != "file" {
            continue;
        }
        let data = field
            .bytes()
            .await
            .map_err(|e| AppError::BadRequest(e.to_string()))?;
        if data.len() > 8 * 1024 * 1024 {
            return Err(AppError::BadRequest("Image is too large (max 8MB).".into()));
        }
        let data = data.to_vec();
        let bytes = tokio::task::spawn_blocking(move || -> Result<Vec<u8>> {
            let image = image::load_from_memory(&data).map_err(|_| {
                AppError::BadRequest("Only JPEG, PNG or WebP images are allowed.".into())
            })?;
            if (image.width() as u64) * (image.height() as u64) > MAX_IMAGE_PIXELS {
                return Err(AppError::BadRequest("Image dimensions are too large".into()));
            }
            let image = if image.width().max(image.height()) > COMMISSION_PHOTO_PX {
                image.resize(
                    COMMISSION_PHOTO_PX,
                    COMMISSION_PHOTO_PX,
                    FilterType::Lanczos3,
                )
            } else {
                image
            };
            encode_webp_bytes(&image.to_rgb8())
        })
        .await
        .map_err(|e| AppError::Internal(format!("Image processing task failed: {}", e)))??;

        let relative = format!("commission/{}.webp", Uuid::new_v4());
        write_bytes(&config.upload_dir, &relative, &bytes).await?;
        let url = public_static_url(&relative);
        if let Err(e) = service.record_commission_upload(&url).await {
            let _ = fs::remove_file(std::path::Path::new(&config.upload_dir).join(&relative)).await;
            return Err(e);
        }
        return Ok(Json(serde_json::json!({
            "url": url,
            "thumbUrl": url,
            "webpUrl": url,
        })));
    }
    Err(AppError::BadRequest("No file field found".to_string()))
}

pub async fn admin_list_commissions(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<crate::models::CommissionsPage>> {
    let status = params.get("status").map(|s| s.as_str());
    let similar = params
        .get("similar")
        .is_some_and(|s| matches!(s.as_str(), "true" | "1"));
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = params
        .get("perPage")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    Ok(Json(
        service
            .list_commissions(status, similar, page, per_page)
            .await?,
    ))
}

pub async fn admin_update_commission(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::UpdateCommissionStatusRequest>,
) -> Result<Json<crate::models::CommissionDto>> {
    service
        .update_commission(
            id,
            &body.status,
            body.admin_notes.as_deref(),
            body.figurine_id.as_deref(),
        )
        .await?
        .map(Json)
        .ok_or_else(|| AppError::NotFound("Commission not found".to_string()))
}

pub async fn admin_delete_commission(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.delete_commission(id, None).await?;
    Ok(StatusCode::OK)
}

// === SCHEDULE & BOOKINGS (PUBLIC) ===

pub async fn get_figurine_schedule(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<Json<crate::models::FigurineScheduleDto>> {
    let schedule = service.get_figurine_schedule(id).await?;
    Ok(Json(schedule))
}

pub async fn create_booking(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(_id): Path<String>,
    Json(req): Json<crate::models::CreateBookingRequest>,
) -> Result<Json<crate::models::BookingCreatedResponse>> {
    service
        .check_rate_limit("booking", &extract_ip(&headers), 15, 3600)
        .await?;
    // Tie the booking to the account when the request carries a valid session, so it
    // lands in the sender's profile without relying on a separate client-side link.
    let user_id = if let Some(token) = bearer_token(&headers) {
        service
            .get_user_from_session(token)
            .await
            .ok()
            .map(|u| u.id)
    } else {
        None
    };
    let booking = service.create_booking(req, user_id).await?;
    Ok(Json(crate::models::BookingCreatedResponse {
        cancel_token: booking.cancel_token,
    }))
}

/// Set or clear the visitor's wax-seal mark on a figurine. Anonymous,
/// idempotent (explicit-set, not a stateful toggle), rate-limited by IP like
/// the other public write endpoints — the response deliberately carries no
/// count, only this visitor's own resulting state.
pub async fn set_figurine_mark(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(handle): Path<String>,
    Json(req): Json<crate::models::MarkToggleRequest>,
) -> Result<Json<crate::models::MarkToggleResponse>> {
    service
        .check_rate_limit("mark", &extract_ip(&headers), 60, 3600)
        .await?;
    let figurine_id = service.resolve_public_figurine_uuid(&handle).await?;
    let tone = service
        .set_figurine_mark(figurine_id, &req.visitor_token, req.tone.as_deref())
        .await?;
    Ok(Json(crate::models::MarkToggleResponse {
        marked: tone.is_some(),
        tone,
    }))
}

/// Set or clear this visitor's heart like. Explicit-set (not a flip) so a
/// doubled request cannot unlike. Count is stored for admin; the public UI
/// does not have to display it.
pub async fn set_figurine_like(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(handle): Path<String>,
    Json(req): Json<crate::models::LikeToggleRequest>,
) -> Result<Json<crate::models::LikeToggleResponse>> {
    service
        .check_rate_limit("like", &extract_ip(&headers), 60, 3600)
        .await?;
    let figurine_id = service.resolve_public_figurine_uuid(&handle).await?;
    let user_id = if let Some(token) = bearer_token(&headers) {
        service
            .get_user_from_session(token)
            .await
            .ok()
            .map(|u| u.id)
    } else {
        None
    };
    let (liked, like_count) = service
        .set_figurine_like(
            figurine_id,
            &req.visitor_token,
            user_id,
            req.liked,
            &service.attention_hashes(&headers),
        )
        .await?;
    Ok(Json(crate::models::LikeToggleResponse {
        liked,
        like_count,
    }))
}

/// Admin-only ranking of every figurine by mark count. Never exposed publicly.
pub async fn admin_get_mark_stats(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::AdminFigurineMarkStat>>> {
    Ok(Json(service.get_admin_mark_stats().await?))
}

/// Public "noticed by guests" shelf — admin pins + auto-ranked fill. Never
/// carries counts/tones, only the resolved figurine list.
pub async fn list_noticed_by_guests(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::FigurineListItemDto>>> {
    Ok(Json(service.list_noticed_by_guests().await?))
}

pub async fn admin_get_noticed_by_guests_settings(
    State(service): State<AppService>,
) -> Result<Json<crate::models::NoticedByGuestsSettings>> {
    Ok(Json(service.get_noticed_by_guests_settings().await?))
}

pub async fn admin_save_noticed_by_guests_settings(
    State(service): State<AppService>,
    Json(settings): Json<crate::models::NoticedByGuestsSettings>,
) -> Result<Json<crate::models::NoticedByGuestsSettings>> {
    service
        .save_noticed_by_guests_settings(settings.clone())
        .await?;
    Ok(Json(settings))
}

pub async fn get_booking_by_token(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<Json<crate::models::BookingCancelInfo>> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    service
        .get_booking_by_token(&token)
        .await?
        .map(Json)
        .ok_or_else(|| crate::error::AppError::NotFound("Booking not found".to_string()))
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        // XML 1.0 forbids most C0 control chars even when numerically escaped (only
        // tab/LF/CR are legal). A single stray one — a form-feed or NUL pasted from
        // Word/PDF into an admin field — would otherwise make the whole document
        // malformed and get the entire feed/sitemap rejected by every parser. Drop them.
        let legal = matches!(c,
            '\u{09}' | '\u{0A}' | '\u{0D}'
            | '\u{20}'..='\u{D7FF}'
            | '\u{E000}'..='\u{FFFD}'
            | '\u{10000}'..='\u{10FFFF}');
        if !legal {
            continue;
        }
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\'' => out.push_str("&apos;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

fn image_sitemap_entry(url: Option<&str>) -> String {
    url.filter(|u| !u.trim().is_empty())
        .map(|u| {
            format!(
                "<image:image><image:loc>{}</image:loc></image:image>",
                xml_escape(u.trim())
            )
        })
        .unwrap_or_default()
}

/// Turn a stored media path (`/static/…`) into an absolute URL on the public origin.
/// Pinterest requires absolute image URLs on the claimed domain; already-absolute URLs
/// pass through untouched. Empty/whitespace → None.
fn absolute_media_url(base: &str, url: Option<&str>) -> Option<String> {
    let u = url.map(str::trim).filter(|u| !u.is_empty())?;
    if u.starts_with("http://") || u.starts_with("https://") {
        Some(u.to_string())
    } else if let Some(rest) = u.strip_prefix('/') {
        Some(format!("{base}/{rest}"))
    } else {
        Some(format!("{base}/{u}"))
    }
}

/// MIME guess for an image URL, for the RSS `<enclosure type="…">`. Defaults to JPEG.
fn rss_image_mime(url: &str) -> &'static str {
    let path = url.split('?').next().unwrap_or(url).to_ascii_lowercase();
    if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".webp") {
        "image/webp"
    } else if path.ends_with(".avif") {
        "image/avif"
    } else if path.ends_with(".gif") {
        "image/gif"
    } else {
        "image/jpeg"
    }
}

/// Public sitemap. Absolute URLs are built from the forwarded Host/proto headers so the
/// same binary works across environments without a hard-coded domain.
pub async fn sitemap_xml(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<impl IntoResponse> {
    let host = headers
        .get("host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost");
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("https");
    let base = format!("{proto}://{host}");

    let figurines = service
        .list_figurines(true, crate::models::FigurineQuery::default())
        .await?
        .items;

    let mut urls = String::new();
    // Keep in sync with SITEMAP_STATIC_ROUTES in src/lib/site.ts. /commission is
    // omitted: it is a JS form keyed off ?source, not a crawlable page.
    for path in [
        "/",
        "/figurines",
        "/gazette",
        "/tales",
        "/workshop",
        "/author",
        "/upcoming",
        "/acquire",
        "/impressions",
        // Студия: галерея и сезон — публичные страницы, ради которых всё и
        // затевалось. Стол, склад и сама студия сюда не идут: за именем.
        "/studio/gallery",
        "/studio/season",
        "/studio/market",
        "/privacy",
        "/rights",
    ] {
        urls.push_str(&format!("  <url><loc>{base}{path}</loc></url>\n"));
    }
    for f in &figurines {
        if f.status == FigurineStatus::InProgress {
            continue;
        }

        // The list item already carries the face image (from to_list_item), so use
        // it directly instead of a per-figurine get_figurine_details fetch — that was
        // an N+1 (one ~7-query detail load per work) for data already in hand. Prefer
        // the 1800px large rendition, same as feed_rss.
        let image_url = f
            .face_image_large_url
            .as_deref()
            .or(f.face_image_url.as_deref());
        let image = image_sitemap_entry(image_url);

        // Prefer the pretty slug — it is the canonical handle the detail pages
        // advertise; the UUID is only the fallback for works not yet re-saved.
        let handle = f.slug.as_deref().unwrap_or(&f.id);
        urls.push_str(&format!(
            "  <url><loc>{base}/figurines/{}</loc><lastmod>{}</lastmod>{image}</url>\n",
            xml_escape(handle),
            f.created_at.format("%Y-%m-%d")
        ));
    }

    if let Ok(gazette) = service.list_gazette_public(1, 200).await {
        for leaf in gazette.items {
            let stamp = leaf.published_at.as_deref().unwrap_or(&leaf.created_at);
            let lastmod: String = stamp.chars().take(10).collect();
            urls.push_str(&format!(
                "  <url><loc>{base}{}</loc><lastmod>{}</lastmod></url>\n",
                xml_escape(&crate::gazette::leaf_path(&leaf.kind, &leaf.slug)),
                xml_escape(&lastmod),
            ));
        }
    }

    if let Ok(room) = service.get_gazette_room(None).await {
        for year in room.years {
            urls.push_str(&format!(
                "  <url><loc>{base}/gazette/{}</loc></url>\n",
                year
            ));
        }
    }

    let body = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:image=\"http://www.google.com/schemas/sitemap-image/1.1\">\n{urls}</urlset>\n"
    );
    Ok((
        [(
            axum::http::header::CONTENT_TYPE,
            "application/xml; charset=utf-8",
        )],
        body,
    ))
}

/// Live RSS 2.0 feed of visible works — the URL connected to Pinterest's "Подключить
/// RSS-канал". Pinterest polls it and auto-publishes one image Pin per new <item>
/// (up to 200/day, within 24h of a change). Unlike the prerendered SvelteKit sibling,
/// this reads the DB on every request, so a work added in the admin appears at once —
/// no redeploy. nginx routes `/feed.xml` here, exactly like `/sitemap.xml`.
///
/// Only what Pinterest can act on is emitted: text from <title>/<description>, the
/// image from <enclosure>/<media:content>, and each <link> on the claimed domain.
pub async fn feed_rss(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<impl IntoResponse> {
    let host = headers
        .get("host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost");
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("https");
    let base = format!("{proto}://{host}");

    let mut figurines = service
        .list_figurines(true, crate::models::FigurineQuery::default())
        .await?
        .items;
    let now = chrono::Utc::now();
    // In-progress pieces have no finished public page; first-look pieces are still
    // held from the public archive — neither should be pinned yet. (Hidden drafts
    // never reach here: list_figurines(true, …) returns only visible works.)
    figurines.retain(|f| {
        f.status != FigurineStatus::InProgress && f.first_look_until.map_or(true, |t| t <= now)
    });
    // Newest first — conventional RSS order.
    figurines.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    // Pinterest caps Pin descriptions around 500 chars; stay under it (char-safe for
    // the Cyrillic copy).
    const MAX_DESCRIPTION: usize = 480;

    // Admin-authored Pinterest SEO copy, where set, wins over the composed
    // fallback below — see `pinterest_description` on the Figurine entity.
    let feed_ids: Vec<Uuid> = figurines
        .iter()
        .filter_map(|f| Uuid::parse_str(&f.id).ok())
        .collect();
    let pin_descriptions = service.get_pinterest_descriptions(&feed_ids).await?;

    let mut items = String::new();
    for f in &figurines {
        // The 1800px "large" list image is high enough quality for Pins and needs no
        // extra per-item detail fetch; fall back to the 420px thumbnail.
        let image = match absolute_media_url(
            &base,
            f.face_image_large_url
                .as_deref()
                .or(f.face_image_url.as_deref()),
        ) {
            Some(img) => img,
            // No image → Pinterest can't build a Pin from the item, so skip it.
            None => continue,
        };

        // Prefer the pretty slug (canonical handle the detail pages advertise). Build
        // the raw URL, then escape the whole thing once at emission — escaping `base`
        // (Host-derived) too, not just the handle.
        let handle = f.slug.as_deref().unwrap_or(&f.id);
        let link = format!("{base}/figurines/{handle}");

        // The admin's own Pinterest SEO copy wins when set (see the "Generate"
        // button in the admin text tab); otherwise fall back to a museum-label
        // composite: the work's one-liner, then its attributes as keyword-rich
        // trailing text. shortText only — never fullDescription (HTML/length) or
        // secretText.
        let mut desc = if let Some(pd) = pin_descriptions.get(&f.id) {
            pd.clone()
        } else {
            let lead = f
                .short_text
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let mut attrs: Vec<String> = Vec::new();
            for a in [f.material.as_deref(), f.technique.as_deref()]
                .into_iter()
                .flatten()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                attrs.push(a.to_string());
            }
            if let Some(y) = f.year {
                attrs.push(y.to_string());
            }
            let attrs = attrs.join(", ");
            match (lead, attrs.is_empty()) {
                (Some(l), false) => format!("{l} — {attrs}"),
                (Some(l), true) => l.to_string(),
                (None, false) => attrs,
                (None, true) => f.name.clone(),
            }
        };
        if desc.chars().count() > MAX_DESCRIPTION {
            desc = desc.chars().take(MAX_DESCRIPTION - 1).collect::<String>();
            desc = desc.trim_end().to_string();
            desc.push('…');
        }

        // Optional <category> from the work's series — a whole self-contained line (with
        // its own indent + newline) so it slots in only when a series is set.
        let category = f
            .series
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("      <category>{}</category>\n", xml_escape(s)))
            .unwrap_or_default();

        items.push_str(&format!(
            "    <item>\n\
             \x20     <title>{title}</title>\n\
             \x20     <link>{link}</link>\n\
             \x20     <guid isPermaLink=\"true\">{link}</guid>\n\
             \x20     <pubDate>{pub_date}</pubDate>\n\
             {category}\
             \x20     <dc:creator>Ritunia</dc:creator>\n\
             \x20     <description>{desc}</description>\n\
             \x20     <enclosure url=\"{img}\" type=\"{mime}\" length=\"0\" />\n\
             \x20     <media:content url=\"{img}\" type=\"{mime}\" medium=\"image\" />\n\
             \x20   </item>\n",
            title = xml_escape(&f.name),
            link = xml_escape(&link),
            pub_date = f.created_at.to_rfc2822(),
            category = category,
            desc = xml_escape(&desc),
            img = xml_escape(&image),
            mime = rss_image_mime(&image),
        ));
    }

    let last_build = figurines
        .first()
        .map(|f| f.created_at.to_rfc2822())
        .unwrap_or_else(|| now.to_rfc2822());

    // Host-derived, so escape before it lands in the channel URLs too.
    let base_esc = xml_escape(&base);
    let year = now.format("%Y");
    let body = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <rss version=\"2.0\" xmlns:media=\"http://search.yahoo.com/mrss/\" xmlns:atom=\"http://www.w3.org/2005/Atom\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n\
         \x20 <channel>\n\
         \x20   <title>Ritunia — new exclusive and one of a kind works</title>\n\
         \x20   <link>{base_esc}/figurines</link>\n\
         \x20   <atom:link href=\"{base_esc}/feed.xml\" rel=\"self\" type=\"application/rss+xml\" />\n\
         \x20   <description>New exclusive, one-of-a-kind miniatures by Ritunia, added as they enter the collection.</description>\n\
         \x20   <language>en</language>\n\
         \x20   <copyright>© {year} Ritunia</copyright>\n\
         \x20   <generator>Ritunia</generator>\n\
         \x20   <ttl>60</ttl>\n\
         \x20   <lastBuildDate>{last_build}</lastBuildDate>\n\
         \x20   <image>\n\
         \x20     <url>{base_esc}/favicon-512x512.png</url>\n\
         \x20     <title>Ritunia — new exclusive and one of a kind works</title>\n\
         \x20     <link>{base_esc}/figurines</link>\n\
         \x20   </image>\n\
         {items}\
         \x20 </channel>\n\
         </rss>\n"
    );

    Ok((
        [(
            axum::http::header::CONTENT_TYPE,
            "application/rss+xml; charset=utf-8",
        )],
        body,
    ))
}

fn gazette_rss_stamp(leaf: &GazetteLeafDto) -> &str {
    leaf.published_at
        .as_deref()
        .unwrap_or(leaf.created_at.as_str())
}

fn gazette_rss_title(leaf: &GazetteLeafDto) -> String {
    let en = leaf.title_en.trim();
    if !en.is_empty() {
        en.to_string()
    } else {
        leaf.title_ru.trim().to_string()
    }
}

fn gazette_rss_dek(leaf: &GazetteLeafDto, title: &str) -> String {
    for raw in [&leaf.dek_en, &leaf.dek_ru] {
        if let Some(s) = raw.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            return s.to_string();
        }
    }
    title.to_string()
}

fn gazette_rss_cover(leaf: &GazetteLeafDto) -> Option<&str> {
    leaf.image_urls
        .iter()
        .map(|s| s.trim())
        .find(|s| !s.is_empty())
        .or_else(|| {
            leaf.image_url
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
        })
}

fn rss_rfc2822(raw: &str) -> Option<String> {
    chrono::DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|d| d.to_rfc2822())
}

/// Live RSS of cabinet gazette leaves. Kept off `/feed.xml` so Pinterest's works
/// channel stays a pin-board of finished pieces. nginx routes `/gazette/feed.xml`
/// here, the same way `/feed.xml` is live.
/// Where a leaf actually answers.
///
/// A tale lives on the shelf and `/gazette/<slug>` only redirects there, so a
/// feed or a sitemap built on the gazette path would hand every reader — and
/// every crawler — a 308. Kept next to the two builders that need it.
pub async fn gazette_feed_rss(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<impl IntoResponse> {
    let host = headers
        .get("host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost");
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("https");
    let base = format!("{proto}://{host}");
    let now = chrono::Utc::now();

    let mut leaves = service.list_gazette_public(1, 200).await?.items;
    leaves.sort_by(|a, b| gazette_rss_stamp(b).cmp(gazette_rss_stamp(a)));

    let mut items = String::new();
    for leaf in &leaves {
        let title = gazette_rss_title(leaf);
        if title.is_empty() {
            continue;
        }
        let link = format!("{base}{}", crate::gazette::leaf_path(&leaf.kind, &leaf.slug));
        let desc = gazette_rss_dek(leaf, &title);
        let pub_date = rss_rfc2822(gazette_rss_stamp(leaf)).unwrap_or_else(|| now.to_rfc2822());
        let enclosure = match absolute_media_url(&base, gazette_rss_cover(leaf)) {
            Some(img) => {
                let mime = rss_image_mime(&img);
                format!(
                    "      <enclosure url=\"{}\" type=\"{mime}\" length=\"0\" />\n",
                    xml_escape(&img)
                )
            }
            None => String::new(),
        };
        let category = if leaf.kind.trim().is_empty() {
            String::new()
        } else {
            format!("      <category>{}</category>\n", xml_escape(&leaf.kind))
        };
        items.push_str(&format!(
            "    <item>\n\
             \x20     <title>{title}</title>\n\
             \x20     <link>{link}</link>\n\
             \x20     <guid isPermaLink=\"true\">{link}</guid>\n\
             \x20     <pubDate>{pub_date}</pubDate>\n\
             {category}\
             \x20     <description>{desc}</description>\n\
             {enclosure}\
             \x20   </item>\n",
            title = xml_escape(&title),
            link = xml_escape(&link),
            pub_date = pub_date,
            category = category,
            desc = xml_escape(&desc),
            enclosure = enclosure,
        ));
    }

    let last_build = leaves
        .first()
        .and_then(|leaf| rss_rfc2822(gazette_rss_stamp(leaf)))
        .unwrap_or_else(|| now.to_rfc2822());

    let base_esc = xml_escape(&base);
    let body = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\">\n\
         \x20 <channel>\n\
         \x20   <title>Ritunia — leaves of the cabinet</title>\n\
         \x20   <link>{base_esc}/gazette</link>\n\
         \x20   <atom:link href=\"{base_esc}/gazette/feed.xml\" rel=\"self\" type=\"application/rss+xml\" />\n\
         \x20   <description>Notes the house has set down: arrivals, tales, openings, and cuttings pinned from farther away.</description>\n\
         \x20   <language>en</language>\n\
         \x20   <lastBuildDate>{last_build}</lastBuildDate>\n\
         {items}\
         \x20 </channel>\n\
         </rss>\n"
    );

    Ok((
        [(
            axum::http::header::CONTENT_TYPE,
            "application/rss+xml; charset=utf-8",
        )],
        body,
    ))
}

/// Живая лента небылиц — для своей доски в Pinterest.
///
/// Отдельно от `/feed.xml` (доска работ) и от `/gazette/feed.xml` (весь
/// вестник): доска небылиц должна быть доской небылиц, а не всего, что дом
/// записал. Устроена как лента работ, которую Pinterest уже читает:
/// `enclosure` и `media:content` с одной и той же картинкой. Картинка —
/// крупнейшая версия фотографии: лист хранит миниатюру, и пин из неё вышел бы
/// мутным. Байку без фотографии Pinterest не приколет, поэтому её здесь нет.
pub async fn tales_feed_rss(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<impl IntoResponse> {
    let host = headers
        .get("host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost");
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("https");
    let base = format!("{proto}://{host}");
    let now = chrono::Utc::now();

    // Полка расставлена руками, а лента читается по времени: новые первыми.
    let mut tales = service.list_tales_public().await?;
    tales.sort_by(|a, b| gazette_rss_stamp(b).cmp(gazette_rss_stamp(a)));

    // Pinterest режет описание пина около пятисот знаков.
    const MAX_DESCRIPTION: usize = 480;

    let mut items = String::new();
    for tale in &tales {
        let title = gazette_rss_title(tale);
        if title.is_empty() {
            continue;
        }
        let Some(image) = absolute_media_url(
            &base,
            gazette_rss_cover(tale)
                .map(crate::tales::largest_rendition)
                .as_deref(),
        ) else {
            continue;
        };
        let link = format!("{base}/tales/{}", tale.slug);
        let pick = |en: &Option<String>, ru: &Option<String>| -> Option<String> {
            [en, ru]
                .into_iter()
                .flatten()
                .map(|s| s.trim())
                .find(|s| !s.is_empty())
                .map(str::to_string)
        };
        let dek = pick(&tale.dek_en, &tale.dek_ru);
        let body = pick(&tale.body_en, &tale.body_ru);
        let mut desc = crate::tales::pin_description(dek.as_deref(), body.as_deref(), MAX_DESCRIPTION);
        if desc.is_empty() {
            desc = title.clone();
        }
        let creator = tale
            .author
            .as_deref()
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .unwrap_or("Ritunia");
        let pub_date = rss_rfc2822(gazette_rss_stamp(tale)).unwrap_or_else(|| now.to_rfc2822());
        items.push_str(&format!(
            "    <item>\n\
             \x20     <title>{title}</title>\n\
             \x20     <link>{link}</link>\n\
             \x20     <guid isPermaLink=\"true\">{link}</guid>\n\
             \x20     <pubDate>{pub_date}</pubDate>\n\
             \x20     <dc:creator>{creator}</dc:creator>\n\
             \x20     <description>{desc}</description>\n\
             \x20     <enclosure url=\"{img}\" type=\"{mime}\" length=\"0\" />\n\
             \x20     <media:content url=\"{img}\" type=\"{mime}\" medium=\"image\" />\n\
             \x20   </item>\n",
            title = xml_escape(&title),
            link = xml_escape(&link),
            pub_date = pub_date,
            creator = xml_escape(creator),
            desc = xml_escape(&desc),
            img = xml_escape(&image),
            mime = rss_image_mime(&image),
        ));
    }

    let last_build = tales
        .first()
        .and_then(|tale| rss_rfc2822(gazette_rss_stamp(tale)))
        .unwrap_or_else(|| now.to_rfc2822());
    let base_esc = xml_escape(&base);
    let body = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <rss version=\"2.0\" xmlns:media=\"http://search.yahoo.com/mrss/\" xmlns:atom=\"http://www.w3.org/2005/Atom\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n\
         \x20 <channel>\n\
         \x20   <title>Ritunia — tall tales</title>\n\
         \x20   <link>{base_esc}/tales</link>\n\
         \x20   <atom:link href=\"{base_esc}/tales/feed.xml\" rel=\"self\" type=\"application/rss+xml\" />\n\
         \x20   <description>Everything in this house remembers something. Here it is written down: short stories about the house's gothic miniatures.</description>\n\
         \x20   <language>en</language>\n\
         \x20   <ttl>60</ttl>\n\
         \x20   <lastBuildDate>{last_build}</lastBuildDate>\n\
         {items}\
         \x20 </channel>\n\
         </rss>\n"
    );

    Ok((
        [(
            axum::http::header::CONTENT_TYPE,
            "application/rss+xml; charset=utf-8",
        )],
        body,
    ))
}

pub async fn get_bookings_by_tokens(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(req): Json<crate::models::BookingsByTokensRequest>,
) -> Result<Json<std::collections::HashMap<String, crate::models::BookingCancelInfo>>> {
    // Cap the batch to bound the query and guard against abuse.
    let tokens: Vec<String> = req.tokens.into_iter().take(100).collect();
    if tokens.is_empty() {
        return Ok(Json(std::collections::HashMap::new()));
    }
    // Одиночная отмена по токену уже ограничена; пакет из ста токенов за запрос
    // без предела был бы обходом того же лимита.
    service
        .check_rate_limit("booking_tokens_lookup", &extract_ip(&headers), 120, 3600)
        .await?;
    Ok(Json(service.get_bookings_by_tokens(&tokens).await?))
}

pub async fn cancel_booking_by_token(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<StatusCode> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    service.cancel_booking_by_token(&token).await?;
    Ok(StatusCode::OK)
}

// === SHOWINGS (ADMIN) ===

pub async fn list_showings(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::ShowingDto>>> {
    Ok(Json(service.list_showings().await?))
}

pub async fn save_showing(
    State(service): State<AppService>,
    Json(req): Json<crate::models::SaveShowingRequest>,
) -> Result<Json<crate::models::ShowingDto>> {
    Ok(Json(service.save_showing(req).await?))
}

pub async fn delete_showing(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<StatusCode> {
    service.delete_showing(id).await?;
    Ok(StatusCode::OK)
}

pub async fn bulk_clear_showings(State(service): State<AppService>) -> Result<impl IntoResponse> {
    Ok(Json(service.bulk_clear_showings().await?))
}

// === BULK FIGURINE OPS (ADMIN) ===

pub async fn bulk_clear_darkness(State(service): State<AppService>) -> Result<impl IntoResponse> {
    Ok(Json(service.bulk_clear_darkness().await?))
}

pub async fn bulk_reset_parallax(State(service): State<AppService>) -> Result<impl IntoResponse> {
    Ok(Json(service.bulk_reset_parallax_intensity().await?))
}

pub async fn bulk_set_parallax(
    State(service): State<AppService>,
    Json(req): Json<crate::models::BulkSetParallaxRequest>,
) -> Result<impl IntoResponse> {
    Ok(Json(
        service.bulk_set_parallax_intensity(req.intensity).await?,
    ))
}

pub async fn bulk_recalculate_parallax(
    State(service): State<AppService>,
) -> Result<impl IntoResponse> {
    Ok(Json(service.bulk_recalculate_parallax().await?))
}

pub async fn bulk_set_second_angle(State(service): State<AppService>) -> Result<impl IntoResponse> {
    Ok(Json(service.bulk_set_second_angle().await?))
}

pub async fn reorder_figurines(
    State(service): State<AppService>,
    Json(req): Json<ReorderFigurinesRequest>,
) -> Result<impl IntoResponse> {
    Ok(Json(service.reorder_figurines(req.ids).await?))
}

// === SLUGS (ADMIN) ===

/// Backfill: generate a transliterated URL slug for every work still missing one.
pub async fn backfill_slugs(State(service): State<AppService>) -> Result<impl IntoResponse> {
    Ok(Json(service.backfill_figurine_slugs().await?))
}

/// Set/regenerate a single work's URL slug. Blank/absent `slug` → regenerate from
/// the work's name. Returns `{ "slug": "<stored>" }`.
pub async fn set_figurine_slug(
    State(service): State<AppService>,
    Path(id): Path<String>,
    Json(req): Json<crate::models::SetSlugRequest>,
) -> Result<impl IntoResponse> {
    let slug = service.set_figurine_slug(id, req.slug).await?;
    Ok(Json(serde_json::json!({ "slug": slug })))
}

// === BOOKINGS (ADMIN) ===

pub async fn list_bookings(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<crate::models::BookingsPage>> {
    let status = params.get("status").map(|s| s.as_str());
    let figurine_id = params
        .get("figurineId")
        .and_then(|s| Uuid::parse_str(s).ok());
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = params
        .get("perPage")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    Ok(Json(
        service
            .list_bookings(status, figurine_id, page, per_page)
            .await?,
    ))
}

pub async fn update_booking_status(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::UpdateBookingStatusRequest>,
) -> Result<StatusCode> {
    service
        .update_booking_status(id, body.status, body.admin_notes, body.curator_conditions)
        .await?;
    Ok(StatusCode::OK)
}

// ============================================================
// USER AUTH HANDLERS
// ============================================================

/// Завести имя. Ответ один и тот же на свободный и на занятый адрес —
/// «письмо ушло», — поэтому по нему нельзя перечислить жильцов дома.
pub async fn user_register(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<RegisterRequest>,
) -> Result<Json<crate::models::RegisterResponse>> {
    let ip = extract_ip(&headers);
    service.check_rate_limit("register", &ip, 5, 3600).await?;
    let response = service
        .register_user(&body, client_ip(&ip), extract_user_agent(&headers))
        .await?;
    Ok(Json(response))
}

/// Перешли по ссылке из письма: адрес подтверждён, человек внутри.
pub async fn user_confirm_email(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::ConfirmEmailRequest>,
) -> Result<Json<LoginVerifyResponse>> {
    let ip = extract_ip(&headers);
    service.check_rate_limit("confirm", &ip, 20, 3600).await?;
    let response = service
        .confirm_email(&body.token, client_ip(&ip), extract_user_agent(&headers))
        .await?;
    Ok(Json(response))
}

/// Выслать приглашение заново — своему же адресу.
pub async fn user_resend_confirm(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<StatusCode> {
    let ip = extract_ip(&headers);
    // Своя корзина, а не общая с переходом по ссылке: у них разные пределы, а
    // одна корзина на двоих означала бы, что меньший из них молча накрывает оба.
    service.check_rate_limit("confirm_resend", &ip, 5, 3600).await?;
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    service.resend_confirm_email(&user).await?;
    Ok(StatusCode::OK)
}

/// Прислать себе ключ к знакам — в любой доказанный канал.
pub async fn user_ask_for_signs(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<StatusCode> {
    let ip = extract_ip(&headers);
    service.check_rate_limit("signs", &ip, 5, 3600).await?;
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    service
        .ask_for_signs(&user, client_ip(&ip), extract_user_agent(&headers))
        .await?;
    Ok(StatusCode::OK)
}

/// Свои открытые двери.
pub async fn user_sessions(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<crate::models::OwnSessionDto>>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    Ok(Json(service.own_sessions(&user, token).await?))
}

/// Закрыть все двери, кроме этой.
pub async fn user_close_other_sessions(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    let closed = service.close_other_sessions(&user, token).await?;
    Ok(Json(serde_json::json!({ "closed": closed })))
}

pub async fn user_login_challenge(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<LoginChallengeRequest>,
) -> Result<Json<LoginChallengeResponse>> {
    let ip = extract_ip(&headers);
    service.check_rate_limit("login", &ip, 20, 3600).await?;
    let response = service
        .login_challenge(&body.email, client_ip(&ip).as_deref())
        .await?;
    Ok(Json(response))
}

pub async fn user_login_verify(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<LoginVerifyRequest>,
) -> Result<Json<LoginVerifyResponse>> {
    let ip = extract_ip(&headers);
    service.check_rate_limit("login", &ip, 30, 3600).await?;
    let response = service
        .login_verify(&body, client_ip(&ip), extract_user_agent(&headers))
        .await?;
    Ok(Json(response))
}

// ── Вход через Telegram ──────────────────────────────────────

pub async fn telegram_login_config(
    State(service): State<AppService>,
) -> Json<crate::models::TelegramLoginConfig> {
    Json(service.telegram_login_config())
}

/// Начать вход. С `Authorization` — это привязка Telegram к уже вошедшему
/// аккаунту: тот же обряд, но в конце не новый человек, а вторая дверь.
/// Недействительный токен молча значит «вход», а не ошибку: страница входа и
/// страница профиля зовут одну ручку.
pub async fn telegram_login_code(
    State(service): State<AppService>,
    headers: HeaderMap,
    body: Option<Json<crate::models::TelegramStartRequest>>,
) -> Result<Json<crate::models::TelegramCodeResponse>> {
    let ip = extract_ip(&headers);
    service.check_rate_limit("telegram", &ip, 20, 3600).await?;
    // Заголовка нет — это вход. Заголовок есть, но не годится — это НЕ вход:
    // так профиль с протухшей сессией нажимал «привязать Telegram» и молча
    // заводил второе имя вместо второй двери у прежнего.
    let bind_user = match bearer_token(&headers) {
        Some(token) => Some(service.get_user_from_session(token).await?.id),
        None => None,
    };
    let res = service
        .telegram_start_login(
            bind_user,
            body.map(|Json(b)| b.age_confirmed).unwrap_or(false),
            client_ip(&ip),
            extract_user_agent(&headers),
        )
        .await?;
    Ok(Json(res))
}

/// Опрос: страница спрашивает раз в пару секунд, пока человек в Telegram.
/// Предел высокий намеренно — одна попытка входа это десятки опросов.
pub async fn telegram_login_status(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(code): Path<String>,
) -> Result<Json<crate::models::TelegramCodeStatus>> {
    let ip = extract_ip(&headers);
    service.check_rate_limit("telegram_poll", &ip, 600, 3600).await?;
    Ok(Json(service.telegram_login_status(&code).await?))
}

/// Назвать почту, когда её спросило дело. Только первая — не замена.
pub async fn user_name_email(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::NameEmailRequest>,
) -> Result<Json<UserDto>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    Ok(Json(service.name_email(&user, &body.email).await?))
}

/// Отвязать Telegram от своего аккаунта.
pub async fn telegram_unlink(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<UserDto>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    Ok(Json(service.telegram_unlink(&user).await?))
}

// ── Вход через Google и Apple ────────────────────────────────

fn oauth_provider(raw: &str) -> Result<crate::oauth::Provider> {
    // Неизвестный провайдер — страница, которой нет: перечислять, какие бывают,
    // незачем.
    crate::oauth::Provider::parse(raw).ok_or_else(|| AppError::NotFound("no such page".into()))
}

/// Какие провайдеры включены на этом сервере.
pub async fn oauth_config(State(service): State<AppService>) -> Json<crate::models::OauthConfig> {
    Json(service.oauth_config())
}

/// Ход первый: ссылка к провайдеру. С `Authorization` это привязка к уже
/// вошедшему имени — ручка одна, потому что обряд один. Заголовка нет — вход;
/// заголовок есть, но не годится — НЕ вход, а `Unauthorized` (иначе профиль с
/// протухшей сессией заводил бы второе имя вместо второй двери у прежнего).
pub async fn oauth_start(
    State(service): State<AppService>,
    Path(provider): Path<String>,
    headers: HeaderMap,
    body: Option<Json<crate::models::OauthStartRequest>>,
) -> Result<Json<crate::models::OauthStartResponse>> {
    let provider = oauth_provider(&provider)?;
    let ip = extract_ip(&headers);
    service.oauth_check_start_limit(&ip).await?;
    let bind_user = match bearer_token(&headers) {
        Some(token) => Some(service.get_user_from_session(token).await?.id),
        None => None,
    };
    let (return_origin, age_confirmed) = match body {
        Some(Json(b)) => (b.return_origin, b.age_confirmed),
        None => (None, false),
    };
    Ok(Json(
        service
            .oauth_start(
                provider,
                bind_user,
                return_origin,
                age_confirmed,
                client_ip(&ip),
                extract_user_agent(&headers),
            )
            .await?,
    ))
}

/// Что провайдер приносит в callback. Google присылает это строкой запроса
/// (`GET`), Apple — телом формы (`POST`, `response_mode=form_post`): поля одни.
#[derive(serde::Deserialize, Default)]
pub struct OauthCallback {
    pub state: Option<String>,
    pub code: Option<String>,
    pub error: Option<String>,
    /// Только у Apple и только при первом согласии: JSON с именем.
    pub user: Option<String>,
}

async fn oauth_callback_inner(service: AppService, provider: &str, cb: OauthCallback) -> axum::response::Response {
    use axum::response::Redirect;
    let Ok(provider) = oauth_provider(provider) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let to = service
        .oauth_callback(
            provider,
            cb.state.as_deref(),
            cb.code.as_deref(),
            cb.error.as_deref(),
            cb.user.as_deref(),
        )
        .await;
    // 303, а не 302/307: после `POST` от Apple браузер обязан открыть страницу
    // сайта методом `GET`, а не повторить `POST` туда.
    let mut res = Redirect::to(&to).into_response();
    // Адрес с одноразовым состоянием не должен утекать в `Referer` и оседать в
    // кэше.
    let h = res.headers_mut();
    h.insert("Cache-Control", "no-store".parse().unwrap());
    h.insert("Referrer-Policy", "no-referrer".parse().unwrap());
    res
}

/// Ход второй для Google: человек вернулся по ссылке.
pub async fn oauth_callback_get(
    State(service): State<AppService>,
    Path(provider): Path<String>,
    Query(cb): Query<OauthCallback>,
) -> axum::response::Response {
    oauth_callback_inner(service, &provider, cb).await
}

/// Ход второй для Apple: провайдер присылает форму.
pub async fn oauth_callback_post(
    State(service): State<AppService>,
    Path(provider): Path<String>,
    axum::Form(cb): axum::Form<OauthCallback>,
) -> axum::response::Response {
    oauth_callback_inner(service, &provider, cb).await
}

/// Ход третий: вкладка забирает результат. Привязка в теле, а не в адресе: ей
/// не место в истории браузера и в журналах прокси.
pub async fn oauth_redeem(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::OauthRedeemRequest>,
) -> Result<Json<crate::models::OauthRedeemResponse>> {
    let ip = extract_ip(&headers);
    service.oauth_check_redeem_limit(&ip).await?;
    Ok(Json(service.oauth_redeem(&body).await?))
}

/// Отвязать Google или Apple от своего аккаунта.
pub async fn oauth_unlink(
    State(service): State<AppService>,
    Path(provider): Path<String>,
    headers: HeaderMap,
) -> Result<Json<UserDto>> {
    let provider = oauth_provider(&provider)?;
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    Ok(Json(service.oauth_unlink(&user, provider).await?))
}

/// Что сыграть за Telegram на своей машине: «это я» по умолчанию, `answer=no`
/// — «не я», `id` — другое число, то есть другой человек.
#[derive(serde::Deserialize)]
pub struct LocalPlay {
    pub answer: Option<String>,
    pub id: Option<i64>,
}

/// Доиграть вход за Telegram — только на своей машине.
///
/// Маршрут существует, лишь когда `PUBLIC_URL` локальный (`api::router`):
/// снаружи его нет вовсе. `GET`, а не `POST`, потому что ссылку на него
/// печатает журнал, и её оттуда нажимают.
pub async fn telegram_play_locally(
    State(service): State<AppService>,
    Path(code): Path<String>,
    Query(q): Query<LocalPlay>,
) -> Result<axum::response::Html<String>> {
    let yes = q.answer.as_deref() != Some("no");
    service
        .telegram_play_locally(&code, yes, q.id.unwrap_or(LOCAL_TELEGRAM_ID))
        .await?;
    let said = if yes {
        "Сыграно: «Это я». Вкладка, которая ждёт это слово, войдёт сама."
    } else {
        "Сыграно: «Не я». Слово погашено."
    };
    Ok(axum::response::Html(format!(
        "<!doctype html><meta charset=utf-8><title>Telegram</title>\
         <body style=\"font:16px/1.5 Georgia,serif;color:#2C1710;background:#FAF6EE;padding:3rem\">{said}"
    )))
}

/// Выдуманный человек в Telegram для местной разработки. Число постоянно,
/// поэтому второй заход приводит в тот же аккаунт: узнают по числу (§ 16.2).
const LOCAL_TELEGRAM_ID: i64 = 900_000_001;

/// Единственное место, где чужой запрос превращается во вход, — поэтому
/// доказательств два: секрет в адресе и секрет в заголовке, который Telegram
/// ставит сам. Не сошлось — 404: страница, которой нет, ничего не сообщает о
/// том, что на ней бывает.
///
/// Ответ всегда 200, даже на непонятное тело: на неуспех Telegram повторяет
/// обновление, а повтор нажатия «это я» не должен заводить вторую сессию.
pub async fn telegram_webhook(
    State(service): State<AppService>,
    Path(secret): Path<String>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> StatusCode {
    let expected = match service.telegram_webhook_secret() {
        Some(s) => s,
        None => return StatusCode::NOT_FOUND,
    };
    let header_secret = headers
        .get("x-telegram-bot-api-secret-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if !same_secret(&secret, &expected) || !same_secret(header_secret, &expected) {
        return StatusCode::NOT_FOUND;
    }
    match serde_json::from_slice::<crate::telegram::Update>(&body) {
        Ok(update) => {
            if let Err(e) = service.telegram_update(update).await {
                tracing::warn!("telegram webhook: {e}");
            }
        }
        // Обновления бывают и не наши (вступил в чат, отредактировал
        // сообщение). Это не ошибка, и повторять их Telegram не должен.
        Err(e) => tracing::debug!("telegram webhook: unparsed update: {e}"),
    }
    StatusCode::OK
}

/// Сравнение, не зависящее от того, где строки разошлись.
fn same_secret(given: &str, expected: &str) -> bool {
    let (a, b) = (given.as_bytes(), expected.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub async fn user_logout(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<StatusCode> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    service.logout(token).await?;
    Ok(StatusCode::OK)
}

pub async fn user_me(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<UserDto>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    Ok(Json(UserDto::from(&user)))
}

pub async fn user_link_bookings(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<LinkBookingsRequest>,
) -> Result<Json<serde_json::Value>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    let linked = service.link_bookings(user.id, &body.cancel_tokens).await?;
    Ok(Json(serde_json::json!({ "linked": linked })))
}

pub async fn user_profile_bookings(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<UserBookingDto>>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    let bookings = service.get_user_bookings(user.id).await?;
    Ok(Json(bookings))
}

pub async fn user_profile_orders(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<UserOrderDto>>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    // Adopt any orphan guest orders sent from this account's email (legacy rows or
    // ones submitted while logged out) before listing.
    // Только подтверждённая почта, по той же причине, что и у прошений выше.
    if user.email_confirmed()
        && let Some(email) = user.email.as_deref()
    {
        let _ = service.link_orders_to_user(user.id, email).await;
    }
    let orders = service.get_user_orders(user.id).await?;
    Ok(Json(orders))
}

pub async fn user_profile_certificates(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<CollectorCertificateDto>>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    let certificates = service.get_user_certificates(user.id).await?;
    Ok(Json(certificates))
}

pub async fn get_public_certificate(
    State(service): State<AppService>,
    Path(token): Path<String>,
) -> Result<Json<PublicCertificateDto>> {
    service
        .get_public_certificate(&token)
        .await?
        .map(Json)
        .ok_or_else(|| AppError::NotFound("Certificate not found".to_string()))
}

pub async fn issue_order_certificate(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<Json<CollectorCertificateDto>> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::BadRequest("Invalid order ID".to_string()))?;
    let certificate = service.issue_order_certificate(id).await?;
    Ok(Json(certificate))
}

pub async fn revoke_order_certificate(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<Json<CollectorCertificateDto>> {
    let id =
        Uuid::parse_str(&id).map_err(|_| AppError::BadRequest("Invalid order ID".to_string()))?;
    let certificate = service.revoke_order_certificate(id).await?;
    Ok(Json(certificate))
}

pub async fn issue_commission_certificate(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<Json<CollectorCertificateDto>> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid commission ID".to_string()))?;
    let certificate = service.issue_commission_certificate(id).await?;
    Ok(Json(certificate))
}

pub async fn revoke_commission_certificate(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<Json<CollectorCertificateDto>> {
    let id = Uuid::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid commission ID".to_string()))?;
    let certificate = service.revoke_commission_certificate(id).await?;
    Ok(Json(certificate))
}

pub async fn user_get_wishlist(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<String>>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    let ids = service.get_user_wishlist(user.id).await?;
    Ok(Json(ids))
}

pub async fn user_profile_waitlist(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<WaitlistEntryDto>>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    let entries = service.get_user_waitlist(user.id).await?;
    Ok(Json(entries))
}

pub async fn user_set_wishlist(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<SetWishlistRequest>,
) -> Result<Json<Vec<String>>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    let ids = service
        .set_user_wishlist(user.id, body.figurine_ids)
        .await?;
    Ok(Json(ids))
}

pub async fn user_link_claim(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<LinkClaimRequest>,
) -> Result<Json<LinkClaimResponse>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    let result = service.link_claim_by_token(&user, &body.token).await?;
    Ok(Json(result))
}

// ============================================================
// ADMIN USER MANAGEMENT HANDLERS
// ============================================================

pub async fn admin_list_users(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>> {
    let search = params.get("search").map(|s| s.as_str());
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = params
        .get("perPage")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    let (items, total) = service.admin_list_users(search, page, per_page).await?;
    Ok(Json(
        serde_json::json!({ "items": items, "total": total, "page": page, "perPage": per_page }),
    ))
}

pub async fn admin_get_user(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<AdminUserDetail>> {
    let detail = service.admin_get_user_detail(id).await?;
    Ok(Json(detail))
}

pub async fn admin_revoke_user_sessions(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>> {
    let revoked = service.admin_revoke_user_sessions(id).await?;
    Ok(Json(serde_json::json!({ "revoked": revoked })))
}

pub async fn admin_update_user_notes(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateUserAdminNotesRequest>,
) -> Result<StatusCode> {
    service
        .admin_update_user_notes(id, body.admin_notes.as_deref())
        .await?;
    Ok(StatusCode::OK)
}

pub async fn admin_set_user_blocked(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<SetUserBlockedRequest>,
) -> Result<StatusCode> {
    service.admin_set_user_blocked(id, body.blocked).await?;
    Ok(StatusCode::OK)
}

pub async fn admin_generate_reset_token(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<ResetTokenResponse>> {
    let resp = service.admin_generate_reset_token(id).await?;
    Ok(Json(resp))
}

pub async fn validate_reset_token(
    State(service): State<AppService>,
    Path(token): Path<String>,
) -> Result<Json<UserDto>> {
    let user = service.validate_reset_token(&token).await?;
    Ok(Json(user))
}

pub async fn apply_password_reset(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<ApplyPasswordResetRequest>,
) -> Result<Json<ApplyPasswordResetResponse>> {
    let ip = extract_ip(&headers);
    service.check_rate_limit("reset", &ip, 10, 3600).await?;
    Ok(Json(
        service
            .apply_password_reset(&body, client_ip(&ip), extract_user_agent(&headers))
            .await?,
    ))
}

pub async fn forgot_password(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<ForgotPasswordRequest>,
) -> Result<StatusCode> {
    let ip = extract_ip(&headers);
    service.check_rate_limit("forgot", &ip, 5, 3600).await?;
    // Always 200 — the response never reveals whether the account exists.
    service
        .request_password_reset(&body.email, client_ip(&ip), extract_user_agent(&headers))
        .await?;
    Ok(StatusCode::OK)
}

// ============================================================
// COMMENTS
// ============================================================

/// Адрес, с которого пришли.
///
/// Берётся первое значение `X-Forwarded-For`, и это верно ровно потому, что
/// край сети (nginx, `real_ip`) ставит туда РОВНО ОДИН адрес — тот, который
/// увидел сам. Пока nginx дописывал к присланному (`$proxy_add_x_forwarded_for`),
/// первым значением была строка из браузера: любой предел «столько-то в час»
/// обходился одной подделанной строкой, а в журнал входов и в записку бота
/// («Chrome, Москва») записывалось то, что назвал пришедший.
///
/// Значение проверяется на то, что это вообще адрес. Не проверять нельзя:
/// по нему заводится ключ в таблице пределов, и строка произвольной длины
/// была бы бесплатным способом растить её без конца.
fn extract_ip(headers: &HeaderMap) -> String {
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(str::trim)
        .filter(|s| s.parse::<std::net::IpAddr>().is_ok())
        .map(str::to_string)
        .unwrap_or_else(|| "unknown".to_string())
}

/// The IP for storage: drop the `"unknown"` sentinel so we persist NULL rather
/// than a fake address (see `extract_ip`, which keeps it for rate-limit keys).
fn client_ip(ip: &str) -> Option<String> {
    (ip != "unknown").then(|| ip.to_string())
}

pub(crate) fn client_ip_from_headers(headers: &HeaderMap) -> Option<String> {
    client_ip(&extract_ip(headers))
}

/// Raw User-Agent header, truncated to a sane length for storage.
fn extract_user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.chars().take(512).collect())
}

pub(crate) fn extract_user_agent_from_headers(headers: &HeaderMap) -> Option<String> {
    extract_user_agent(headers)
}

pub async fn get_figurine_comments(
    State(service): State<AppService>,
    Path(handle): Path<String>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Vec<CommentDto>>> {
    let figurine_id = service.resolve_public_figurine_uuid(&handle).await?;
    let newest_first = params.get("sort").map(|v| v == "newest").unwrap_or(false);
    let comments = service
        .get_figurine_comments(figurine_id, newest_first)
        .await?;
    Ok(Json(comments))
}

pub async fn submit_comment(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(handle): Path<String>,
    Json(body): Json<SubmitCommentRequest>,
) -> Result<StatusCode> {
    let figurine_id = service.resolve_public_figurine_uuid(&handle).await?;
    let user = if let Some(token) = bearer_token(&headers) {
        service.get_user_from_session(token).await.ok()
    } else {
        None
    };
    let ip = extract_ip(&headers);
    service
        .submit_comment(figurine_id, user.as_ref(), &body, &ip)
        .await?;
    Ok(StatusCode::CREATED)
}

pub async fn admin_list_comments(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<AdminCommentsPage>> {
    let only_pending = params.get("pending").map(|v| v == "true").unwrap_or(false);
    let newest_first = params.get("sort").map(|v| v == "newest").unwrap_or(true);
    let figurine_filter = params
        .get("figurineId")
        .and_then(|v| Uuid::parse_str(v).ok());
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = params
        .get("perPage")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    let page_data = service
        .admin_list_comments(only_pending, figurine_filter, newest_first, page, per_page)
        .await?;
    Ok(Json(page_data))
}

pub async fn admin_moderate_comment(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<ModerateCommentRequest>,
) -> Result<Json<AdminCommentDto>> {
    let comment = service
        .admin_moderate_comment(id, body.is_approved, body.admin_reply.as_deref())
        .await?;
    Ok(Json(comment))
}

pub async fn admin_delete_comment(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_comment(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// === БАЙКИ: ОТКЛИК ЧИТАТЕЛЯ ===

pub async fn get_tale_comments(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Vec<CommentDto>>> {
    let newest_first = params.get("sort").map(|v| v == "newest").unwrap_or(false);
    Ok(Json(service.get_tale_comments(id, newest_first).await?))
}

pub async fn submit_tale_comment(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<SubmitCommentRequest>,
) -> Result<StatusCode> {
    let user = if let Some(token) = bearer_token(&headers) {
        service.get_user_from_session(token).await.ok()
    } else {
        None
    };
    let ip = extract_ip(&headers);
    service
        .submit_tale_comment(id, user.as_ref(), &body, &ip)
        .await?;
    Ok(StatusCode::CREATED)
}

/// Голос читателя: +1, −1 или 0. Число минусов в публичном ответе есть, но
/// страница его не печатает — печатает стол рассказов.
pub async fn set_tale_vote(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::models::TaleVoteRequest>,
) -> Result<Json<crate::models::TaleVoteResponse>> {
    // Голос — только с именем. Метку «читателя» гость присылал сам, и сколько
    // раз он называл новую, столько раз и голосовал: предел по адресу ставил
    // потолок в час, а не в одного человека. Имя одно, и голос у него один.
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    service
        .check_rate_limit("tale_vote", &extract_ip(&headers), 60, 3600)
        .await?;
    let (value, likes, dislikes) = service
        .set_tale_vote(id, &req.visitor_token, Some(user.id), req.value)
        .await?;
    Ok(Json(crate::models::TaleVoteResponse {
        value,
        likes,
        dislikes,
    }))
}

pub async fn record_tale_view(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::models::TaleViewRequest>,
) -> Result<StatusCode> {
    service
        .check_rate_limit("tale_view", &extract_ip(&headers), 120, 3600)
        .await?;
    service.record_tale_view(id, &req.visitor_token).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_tale_stats(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<crate::models::TaleStatsDto>> {
    let token = params.get("visitorToken").map(String::as_str);
    Ok(Json(service.get_tale_stats(id, token, false).await?))
}

// === БАЙКИ: ЧИТАТЕЛЬ ПОСЛЕ ПОСЛЕДНЕЙ СТРОКИ ===

/// Кто этот человек, если он вошёл. Сессия не обязательна: байку читают и
/// гостем, и недействительный жетон здесь просто значит «гость».
async fn reader_user(service: &AppService, headers: &HeaderMap) -> Option<crate::models::User> {
    let token = bearer_token(headers)?;
    service.get_user_from_session(token).await.ok()
}

#[derive(Debug, serde::Deserialize)]
pub struct TaleDoorsQuery {
    /// Язык читателя: по нему выбирается канал, на который его зовут.
    pub lang: Option<String>,
}

pub async fn get_tale_doors(
    State(service): State<AppService>,
    Query(q): Query<TaleDoorsQuery>,
) -> Json<crate::models::TaleDoorsDto> {
    Json(service.tale_doors(crate::lang::Lang::from_tag(q.lang.as_deref())).await)
}

pub async fn set_tale_sequel_wish(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::models::TaleSequelWishRequest>,
) -> Result<Json<crate::models::TaleSequelWishResponse>> {
    service
        .check_rate_limit("tale_sequel", &extract_ip(&headers), 60, 3600)
        .await?;
    let user = reader_user(&service, &headers).await;
    Ok(Json(service.set_tale_sequel_wish(id, &req, user.as_ref()).await?))
}

pub async fn get_tale_poll(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Option<crate::models::TalePollDto>>> {
    let token = params.get("visitorToken").map(String::as_str);
    Ok(Json(service.current_tale_poll(token).await?))
}

pub async fn vote_tale_poll(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::models::TalePollVoteRequest>,
) -> Result<Json<crate::models::TalePollVoteResponse>> {
    // Тот же закон, что у голоса за байку: голосует имя, а не выдуманная метка.
    // Голосование решает, о ком писать следующую байку, и накрутить его
    // выдуманными «читателями» с одного адреса было нечем остановить.
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    service
        .check_rate_limit("tale_poll", &extract_ip(&headers), 60, 3600)
        .await?;
    Ok(Json(service.vote_tale_poll(id, &req, &user).await?))
}

pub async fn admin_tale_polls(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::AdminTalePollDto>>> {
    Ok(Json(service.admin_tale_polls().await?))
}

pub async fn admin_open_tale_poll(
    State(service): State<AppService>,
    Json(req): Json<crate::models::OpenTalePollRequest>,
) -> Result<StatusCode> {
    service.admin_open_tale_poll(req.figurine_ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_close_tale_poll(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::models::CloseTalePollRequest>,
) -> Result<StatusCode> {
    service
        .admin_close_tale_poll(id, req.winner_figurine_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_delete_tale_poll(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_tale_poll(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_sequel_wishes(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<crate::models::AdminSequelWishRow>>> {
    Ok(Json(service.admin_sequel_wishes(id).await?))
}

pub async fn admin_tale_letters_forecast(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<crate::models::TaleLettersForecast>> {
    Ok(Json(service.admin_tale_letters_forecast(id).await?))
}

pub async fn get_tale_scene(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<Option<crate::models::TaleScene>>> {
    Ok(Json(service.get_tale_scene(id).await?))
}

pub async fn admin_get_tale_scene(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<Option<crate::models::TaleScene>>> {
    Ok(Json(service.admin_get_tale_scene(id).await?))
}

pub async fn admin_put_tale_scene(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(scene): Json<crate::models::TaleScene>,
) -> Result<Json<crate::models::TaleScene>> {
    Ok(Json(service.admin_put_tale_scene(id, scene).await?))
}

pub async fn admin_delete_tale_scene(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_tale_scene(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_set_tale_book_cover(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::models::SetTaleBookCoverRequest>,
) -> Result<StatusCode> {
    service.admin_set_tale_book_cover(id, req.url).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_set_tale_book_cover_text(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::models::SetTaleBookCoverTextRequest>,
) -> Result<StatusCode> {
    service.admin_set_tale_book_cover_text(id, req.text).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_set_tale_sequel(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::models::SetTaleSequelRequest>,
) -> Result<StatusCode> {
    service.admin_set_tale_sequel(id, req.of).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_list_tale_comments(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<crate::models::AdminTaleCommentsPage>> {
    let only_pending = params.get("pending").map(|v| v == "true").unwrap_or(false);
    let newest_first = params.get("sort").map(|v| v == "newest").unwrap_or(true);
    let tale_filter = params.get("taleId").and_then(|v| Uuid::parse_str(v).ok());
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = params
        .get("perPage")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    Ok(Json(
        service
            .admin_list_tale_comments(only_pending, tale_filter, newest_first, page, per_page)
            .await?,
    ))
}

pub async fn admin_moderate_tale_comment(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<ModerateCommentRequest>,
) -> Result<StatusCode> {
    service
        .admin_moderate_tale_comment(id, body.is_approved, body.admin_reply.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_delete_tale_comment(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_tale_comment(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Свод по всем байкам: просмотры, голоса, отклик. Только для стола.
pub async fn admin_tale_stats(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::AdminTaleStatRow>>> {
    Ok(Json(service.admin_tale_stats().await?))
}

// === VISITOR IMPRESSIONS ("Book of Impressions") ===

pub async fn submit_impression(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<SubmitImpressionRequest>,
) -> Result<StatusCode> {
    let ip = extract_ip(&headers);
    service.submit_impression(&body, &ip).await?;
    Ok(StatusCode::CREATED)
}

pub async fn get_featured_impressions(
    State(service): State<AppService>,
) -> Result<Json<Vec<ImpressionDto>>> {
    Ok(Json(service.get_featured_impressions().await?))
}

pub async fn admin_list_impressions(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<AdminImpressionsPage>> {
    let only_pending = params.get("pending").map(|v| v == "true").unwrap_or(false);
    let newest_first = params.get("sort").map(|v| v == "newest").unwrap_or(true);
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = params
        .get("perPage")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(20)
        .clamp(1, 100);
    let page_data = service
        .admin_list_impressions(only_pending, newest_first, page, per_page)
        .await?;
    Ok(Json(page_data))
}

pub async fn admin_moderate_impression(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<ModerateImpressionRequest>,
) -> Result<Json<AdminImpressionDto>> {
    let impression = service
        .admin_moderate_impression(id, body.is_approved, body.is_featured)
        .await?;
    Ok(Json(impression))
}

pub async fn admin_delete_impression(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_impression(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_get_smtp_settings(
    State(service): State<AppService>,
) -> Result<Json<SmtpSettings>> {
    let settings = service.get_smtp_settings().await?;
    Ok(Json(settings))
}

pub async fn admin_save_smtp_settings(
    State(service): State<AppService>,
    Json(body): Json<SmtpSettings>,
) -> Result<Json<SmtpSettings>> {
    service.save_smtp_settings(body.clone()).await?;
    Ok(Json(body))
}

pub async fn get_contact_settings(
    State(service): State<AppService>,
) -> Result<Json<ContactSettings>> {
    Ok(Json(service.get_contact_settings().await?))
}

pub async fn admin_save_contact_settings(
    State(service): State<AppService>,
    Json(body): Json<ContactSettings>,
) -> Result<Json<ContactSettings>> {
    service.save_contact_settings(body.clone()).await?;
    Ok(Json(body))
}

// === WORKSHOP FEATURE ===

pub async fn get_programme_settings(
    State(service): State<AppService>,
) -> Result<Json<ProgrammeSettings>> {
    Ok(Json(service.get_programme_settings().await?))
}

pub async fn save_programme_settings(
    State(service): State<AppService>,
    Json(body): Json<ProgrammeSettings>,
) -> Result<Json<ProgrammeSettings>> {
    service.save_programme_settings(body.clone()).await?;
    Ok(Json(body))
}

// === THEME CONFIG ===

pub async fn get_theme_config(State(service): State<AppService>) -> Result<Json<ThemeConfig>> {
    Ok(Json(service.get_theme_config().await?))
}

pub async fn save_theme_config(
    State(service): State<AppService>,
    Json(body): Json<ThemeConfig>,
) -> Result<Json<ThemeConfig>> {
    service.save_theme_config(body.clone()).await?;
    Ok(Json(body))
}

// === COPY OVERRIDES ===

pub async fn get_copy_overrides(State(service): State<AppService>) -> Result<Json<CopyOverrides>> {
    Ok(Json(service.get_copy_overrides().await?))
}

pub async fn save_copy_overrides(
    State(service): State<AppService>,
    Json(body): Json<CopyOverrides>,
) -> Result<Json<CopyOverrides>> {
    service.save_copy_overrides(body.clone()).await?;
    Ok(Json(body))
}

// === HOME LAYOUT CONFIG ===

pub async fn get_home_layout(State(service): State<AppService>) -> Result<Json<HomeLayoutConfig>> {
    Ok(Json(service.get_home_layout().await?))
}

pub async fn save_home_layout(
    State(service): State<AppService>,
    Json(body): Json<HomeLayoutConfig>,
) -> Result<Json<HomeLayoutConfig>> {
    service.save_home_layout(body.clone()).await?;
    Ok(Json(body))
}

// === REEL THEME ===

pub async fn get_reel_theme(State(service): State<AppService>) -> Result<Json<ReelTheme>> {
    Ok(Json(service.get_reel_theme().await?))
}

pub async fn save_reel_theme(
    State(service): State<AppService>,
    Json(body): Json<ReelTheme>,
) -> Result<Json<ReelTheme>> {
    service.save_reel_theme(body.clone()).await?;
    Ok(Json(body))
}

pub async fn get_header_decor(State(service): State<AppService>) -> Result<Json<HeaderDecor>> {
    Ok(Json(service.get_header_decor().await?))
}

pub async fn save_header_decor(
    State(service): State<AppService>,
    Json(body): Json<HeaderDecor>,
) -> Result<Json<HeaderDecor>> {
    Ok(Json(service.save_header_decor(body).await?))
}

pub async fn get_header_portrait(
    State(service): State<AppService>,
) -> Result<Json<HeaderPortraitShown>> {
    Ok(Json(service.get_header_portrait_shown().await?))
}

pub async fn admin_get_header_portrait(
    State(service): State<AppService>,
) -> Result<Json<HeaderPortrait>> {
    Ok(Json(service.get_header_portrait().await?))
}

pub async fn save_header_portrait(
    State(service): State<AppService>,
    Json(body): Json<HeaderPortrait>,
) -> Result<Json<HeaderPortrait>> {
    Ok(Json(service.save_header_portrait(body).await?))
}

pub async fn get_nav_seals(State(service): State<AppService>) -> Result<Json<NavSeals>> {
    Ok(Json(service.get_nav_seals().await?))
}

pub async fn save_nav_seals(
    State(service): State<AppService>,
    State(config): State<Config>,
    Json(body): Json<NavSeals>,
) -> Result<Json<NavSeals>> {
    let before = service.get_nav_seals().await?;
    let saved = service.save_nav_seals(body).await?;
    // Картинки, которых в сохранённом уже нет, стираются со склада: иначе каждая
    // замена оставляла бы по два файла навсегда. Сбой стирания ничего не ломает.
    let kept: std::collections::HashSet<&str> = saved
        .sections
        .values()
        .flat_map(|s| s.images.iter())
        .flat_map(|i| [i.url.as_str(), i.url_small.as_str()])
        .collect();
    for sec in before.sections.values() {
        for img in &sec.images {
            for url in [&img.url, &img.url_small] {
                if kept.contains(url.as_str()) {
                    continue;
                }
                if let Some(rel) = url.strip_prefix("/static/") {
                    let _ = fs::remove_file(std::path::Path::new(&config.upload_dir).join(rel)).await;
                }
            }
        }
    }
    Ok(Json(saved))
}

/// Долгая сторона крупной копии картинки печати и малой. Печать стоит 58 px (в
/// свёрнутой шапке 30) и чуть выходит за круг: 192 хватает на тройную плотность,
/// 96 — на обычный экран. Больше картинка нигде не рисуется, остальное — лишние
/// байты на каждой странице.
const SEAL_LARGE_PX: u32 = 192;
const SEAL_SMALL_PX: u32 = 96;

struct EncodedSeal {
    large: Vec<u8>,
    small: Vec<u8>,
    width: u32,
    height: u32,
    width_small: u32,
}

/// Уменьшает картинку до двух размеров. Прозрачность сохраняется; цвет перед
/// уменьшением умножается на неё и потом возвращается — иначе тёмный цвет
/// невидимых пикселей красил бы кромку медальона. Меньше своего размера
/// картинка не растягивается.
fn build_seal_images(data: &[u8]) -> Result<EncodedSeal> {
    let decoded = image::load_from_memory(data)
        .map_err(|e| AppError::BadRequest(format!("Invalid image file: {}", e)))?;
    if (decoded.width() as u64) * (decoded.height() as u64) > MAX_IMAGE_PIXELS {
        return Err(AppError::BadRequest("Image dimensions are too large".into()));
    }
    let rgba = decoded.to_rgba8();
    let mut premultiplied = rgba.clone();
    for p in premultiplied.pixels_mut() {
        let a = p.0[3] as u32;
        for c in 0..3 {
            p.0[c] = ((p.0[c] as u32 * a + 127) / 255) as u8;
        }
    }
    let fit = |long: u32| -> image::RgbaImage {
        let (w, h) = (premultiplied.width(), premultiplied.height());
        let scale = (long as f64 / w.max(h) as f64).min(1.0);
        let nw = ((w as f64 * scale).round() as u32).max(1);
        let nh = ((h as f64 * scale).round() as u32).max(1);
        let mut out = if (nw, nh) == (w, h) {
            premultiplied.clone()
        } else {
            image::imageops::resize(&premultiplied, nw, nh, FilterType::Lanczos3)
        };
        for p in out.pixels_mut() {
            let a = p.0[3] as u32;
            if a > 0 && a < 255 {
                for c in 0..3 {
                    p.0[c] = ((p.0[c] as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        out
    };
    let large = fit(SEAL_LARGE_PX);
    let small = fit(SEAL_SMALL_PX);
    Ok(EncodedSeal {
        large: encode_webp_rgba(&large),
        small: encode_webp_rgba(&small),
        width: large.width(),
        height: large.height(),
        width_small: small.width(),
    })
}

pub async fn admin_upload_nav_seal(
    State(config): State<Config>,
    mut multipart: Multipart,
) -> Result<Json<NavSealImage>> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        if field.name() != Some("file") {
            continue;
        }
        let data = field
            .bytes()
            .await
            .map_err(|e| AppError::BadRequest(e.to_string()))?;
        if data.len() > MAX_IMAGE_BYTES {
            return Err(AppError::BadRequest("Image file is too large".into()));
        }
        let bytes = data.to_vec();
        let seal = tokio::task::spawn_blocking(move || build_seal_images(&bytes))
            .await
            .map_err(|e| AppError::Internal(format!("Seal processing task failed: {}", e)))??;

        let id = Uuid::new_v4().to_string();
        let large = format!("seals/{id}.webp");
        let small = format!("seals/{id}-s.webp");
        write_bytes(&config.upload_dir, &large, &seal.large).await?;
        write_bytes(&config.upload_dir, &small, &seal.small).await?;
        tracing::info!(
            target: "gotiga_server::media",
            event = "nav_seal_uploaded",
            path = %large,
            bytes = seal.large.len(),
            bytes_small = seal.small.len(),
            outcome = "ok",
            "menu seal picture uploaded"
        );
        return Ok(Json(NavSealImage {
            id,
            url: public_static_url(&large),
            url_small: public_static_url(&small),
            width: seal.width,
            height: seal.height,
            width_small: seal.width_small,
        }));
    }
    Err(AppError::BadRequest("No file field found".to_string()))
}

pub async fn admin_get_reel_theme_presets(
    State(service): State<AppService>,
) -> Result<Json<Vec<ReelThemePreset>>> {
    Ok(Json(service.get_reel_theme_presets().await?))
}

pub async fn admin_save_reel_theme_presets(
    State(service): State<AppService>,
    Json(body): Json<Vec<ReelThemePreset>>,
) -> Result<Json<Vec<ReelThemePreset>>> {
    service.save_reel_theme_presets(body.clone()).await?;
    Ok(Json(body))
}

pub async fn admin_get_home_layout_presets(
    State(service): State<AppService>,
) -> Result<Json<Vec<HomeLayoutPreset>>> {
    Ok(Json(service.get_home_layout_presets().await?))
}

pub async fn admin_save_home_layout_presets(
    State(service): State<AppService>,
    Json(body): Json<Vec<HomeLayoutPreset>>,
) -> Result<Json<Vec<HomeLayoutPreset>>> {
    service.save_home_layout_presets(body.clone()).await?;
    Ok(Json(body))
}

// === DISPLAY CONFIG PRESETS ===

pub async fn admin_get_display_presets(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::DisplayConfigPreset>>> {
    Ok(Json(service.get_display_presets().await?))
}

pub async fn admin_save_display_presets(
    State(service): State<AppService>,
    Json(body): Json<Vec<crate::models::DisplayConfigPreset>>,
) -> Result<Json<Vec<crate::models::DisplayConfigPreset>>> {
    service.save_display_presets(body.clone()).await?;
    Ok(Json(body))
}

pub async fn user_update_profile(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<UpdateProfileRequest>,
) -> Result<Json<UserDto>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    let updated = service.update_profile(user.id, &body.display_name).await?;
    Ok(Json(updated))
}

/// Убрать файл прежнего аватара. Только собственные файлы дома по точному виду
/// адреса (`/static/avatars/<uuid>.jpg`): чужой или повреждённый адрес не
/// превращается в путь на диске.
async fn remove_old_avatar(upload_dir: &str, old_url: Option<&str>) {
    let Some(name) = old_url.and_then(|u| u.strip_prefix("/static/avatars/")) else {
        return;
    };
    let Some(stem) = name.strip_suffix(".jpg") else {
        return;
    };
    if Uuid::parse_str(stem).is_err() {
        return;
    }
    let _ = fs::remove_file(format!("{upload_dir}/avatars/{name}")).await;
}

pub async fn user_upload_avatar(
    State(service): State<AppService>,
    State(config): State<Config>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<UserDto>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    // Смена аватара — дело редкое: десять в час на имя.
    service
        .check_rate_limit("user_avatar", &user.id.to_string(), 10, 3600)
        .await?;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        if field.name().unwrap_or("") == "file" {
            let data = field
                .bytes()
                .await
                .map_err(|e| AppError::Io(std::io::Error::other(e)))?;

            if data.len() > 10 * 1024 * 1024 {
                return Err(AppError::BadRequest(
                    "Avatar image is too large (max 10MB).".into(),
                ));
            }

            // Decode + resize + encode off the async runtime.
            let data_owned = data.to_vec();
            let buf = tokio::task::spawn_blocking(move || -> Result<Vec<u8>> {
                let img = image::load_from_memory(&data_owned)
                    .map_err(|e| AppError::BadRequest(format!("Invalid image: {}", e)))?;
                if (img.width() as u64) * (img.height() as u64) > MAX_IMAGE_PIXELS {
                    return Err(AppError::BadRequest(
                        "Image dimensions are too large".into(),
                    ));
                }
                let thumb = img.resize_to_fill(200, 200, FilterType::Lanczos3).to_rgb8();
                encode_jpeg_bytes(&thumb, 88)
            })
            .await
            .map_err(|e| AppError::Internal(format!("Image processing task failed: {}", e)))??;

            let id = Uuid::new_v4();
            let avatar_dir = format!("{}/avatars", config.upload_dir);
            fs::create_dir_all(&avatar_dir)
                .await
                .map_err(AppError::Io)?;

            let file_path = format!("{}/{}.jpg", avatar_dir, id);
            fs::write(&file_path, &buf).await.map_err(AppError::Io)?;

            let url = format!("/static/avatars/{}.jpg", id);
            let updated = service.set_user_avatar(user.id, &url).await?;
            // Прежний аватар больше никому не нужен. Раньше каждая замена
            // оставляла на диске новый файл, а старый лежал там навсегда.
            remove_old_avatar(&config.upload_dir, user.avatar_url.as_deref()).await;
            return Ok(Json(updated));
        }
    }
    Err(AppError::BadRequest("No file field found".to_string()))
}

pub async fn user_delete_account(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<StatusCode> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    service.delete_account(user.id).await?;
    Ok(StatusCode::OK)
}

// === MESSAGING THREADS ===

pub async fn user_get_threads(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    let threads = service.get_user_threads(user.id).await?;
    let unread = service.count_unread_threads(user.id).await?;
    Ok(Json(
        serde_json::json!({ "threads": threads, "unread": unread }),
    ))
}

pub async fn user_get_thread(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<ThreadDetailDto>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    Ok(Json(service.get_thread_detail(id, user.id).await?))
}

pub async fn user_create_thread(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<CreateThreadRequest>,
) -> Result<Json<ThreadDetailDto>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    Ok(Json(
        service
            .user_create_thread(
                user.id,
                body.subject,
                body.body,
                body.category,
                body.attachment_urls,
            )
            .await?,
    ))
}

pub async fn user_reply_to_thread(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<ReplyToThreadRequest>,
) -> Result<Json<ThreadMessageDto>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    Ok(Json(
        service
            .user_reply_to_thread(id, user.id, body.body, body.attachment_urls)
            .await?,
    ))
}

pub async fn admin_list_threads(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>> {
    let category = params.get("category").cloned();
    let status = params.get("status").cloned();
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(1)
        .max(1);
    let per_page = params
        .get("perPage")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(25)
        .clamp(1, 100);
    Ok(Json(
        service
            .admin_list_threads(category, status, page, per_page)
            .await?,
    ))
}

pub async fn admin_get_thread(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<ThreadDetailDto>> {
    Ok(Json(service.admin_get_thread_detail(id).await?))
}

pub async fn admin_create_thread_for_user(
    State(service): State<AppService>,
    Path(user_id): Path<Uuid>,
    Json(body): Json<CreateThreadRequest>,
) -> Result<Json<ThreadDetailDto>> {
    Ok(Json(
        service
            .admin_create_thread(
                user_id,
                body.subject,
                body.body,
                body.category,
                None,
                body.attachment_urls,
            )
            .await?,
    ))
}

pub async fn admin_reply_to_thread(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<ReplyToThreadRequest>,
) -> Result<Json<ThreadMessageDto>> {
    Ok(Json(
        service
            .admin_reply_to_thread(id, body.body, body.attachment_urls)
            .await?,
    ))
}

pub async fn admin_resolve_thread(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_resolve_thread(id).await?;
    Ok(StatusCode::OK)
}

pub async fn admin_reopen_thread(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_reopen_thread(id).await?;
    Ok(StatusCode::OK)
}

// === BOOKING RULES ===

pub async fn get_booking_rules(State(service): State<AppService>) -> Result<Json<BookingRules>> {
    Ok(Json(service.get_booking_rules().await?))
}

pub async fn save_booking_rules(
    State(service): State<AppService>,
    Json(body): Json<BookingRules>,
) -> Result<StatusCode> {
    service.save_booking_rules(body).await?;
    Ok(StatusCode::OK)
}

// === RESCHEDULE BOOKING ===

pub async fn reschedule_booking_by_token(
    State(service): State<AppService>,
    Path(token): Path<String>,
    Json(body): Json<RescheduleBookingRequest>,
) -> Result<Json<BookingCancelInfo>> {
    Ok(Json(
        service.reschedule_booking_by_token(&token, body).await?,
    ))
}

// === WAITLIST ===

pub async fn join_waitlist(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<CreateWaitlistRequest>,
) -> Result<Json<crate::models::WaitlistCreatedResponse>> {
    service
        .check_rate_limit("waitlist", &extract_ip(&headers), 15, 3600)
        .await?;
    let user_id = if let Some(token) = bearer_token(&headers) {
        service
            .get_user_from_session(token)
            .await
            .ok()
            .map(|u| u.id)
    } else {
        None
    };
    Ok(Json(service.join_waitlist(id, body, user_id).await?))
}

pub async fn get_waitlist_by_token(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<Json<crate::models::WaitlistCancelInfo>> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    service
        .get_waitlist_by_token(&token)
        .await?
        .map(Json)
        .ok_or_else(|| crate::error::AppError::NotFound("Queue entry not found".to_string()))
}

pub async fn leave_waitlist_by_token(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<StatusCode> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    service.leave_waitlist_by_token(&token).await?;
    Ok(StatusCode::OK)
}

pub async fn admin_notify_waitlist(
    State(service): State<AppService>,
    Path(figurine_id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    Ok(Json(service.admin_notify_waitlist(figurine_id).await?))
}

pub async fn admin_list_waitlist(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Vec<WaitlistEntryDto>>> {
    let figurine_id = params.get("figurineId").cloned();
    Ok(Json(service.list_waitlist_admin(figurine_id).await?))
}

pub async fn admin_remove_from_waitlist(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.remove_waitlist_entry(id).await?;
    Ok(StatusCode::OK)
}

// === NEWSLETTER ("visitor book") ===

pub async fn subscribe(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<CreateSubscriptionRequest>,
) -> Result<Json<SubscriptionCreatedResponse>> {
    let ip = extract_ip(&headers);
    service.check_rate_limit("subscribe", &ip, 10, 3600).await?;
    Ok(Json(service.subscribe(body, Some(ip)).await?))
}

/// Подписка на книгу дома в Telegram. Вошедший через Telegram подписывается
/// сразу; остальные получают ссылку на бота с кодом.
pub async fn subscribe_via_telegram(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::TelegramSubscribeRequest>,
) -> Result<Json<crate::models::TelegramSubscribeResponse>> {
    let ip = extract_ip(&headers);
    service.check_rate_limit("subscribe_telegram", &ip, 10, 3600).await?;
    let user = match bearer_token(&headers) {
        Some(token) => service.get_user_from_session(token).await.ok(),
        None => None,
    };
    Ok(Json(
        service
            .subscribe_via_telegram(body, user.as_ref(), client_ip(&ip))
            .await?,
    ))
}

/// Открытый ключ сервера для подписки на уведомления. Заводит пару ключей, если её ещё нет.
pub async fn push_config(
    State(service): State<AppService>,
) -> Result<Json<crate::models::PushConfigResponse>> {
    Ok(Json(crate::models::PushConfigResponse {
        public_key: service.push_public_key().await?,
    }))
}

/// Подписка устройства на уведомления. Без входа: подписка принадлежит устройству.
pub async fn push_subscribe(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::PushSubscribeRequest>,
) -> Result<StatusCode> {
    // Предел «новых подписок в час» проверяет сама служба: обновления известных подписок
    // под него не попадают.
    service.push_subscribe(body, &extract_ip(&headers)).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn push_unsubscribe(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::PushUnsubscribeRequest>,
) -> Result<StatusCode> {
    service.push_unsubscribe(&body.endpoint, &extract_ip(&headers)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Ссылка из письма «подтвердите адрес». POST, а не GET: почтовые сканеры
/// открывают все ссылки в письме, и подтверждение, сделанное чтением, давало бы
/// подписку любому, кому письмо просто доставили.
pub async fn confirm_subscription(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<StatusCode> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    if service.confirm_subscription(&token).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound("Confirmation link not found or expired".into()))
    }
}

pub async fn get_subscription_by_token(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<Json<SubscriberInfo>> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    service
        .get_subscriber_by_token(&token)
        .await?
        .map(Json)
        .ok_or_else(|| crate::error::AppError::NotFound("Subscription not found".to_string()))
}

pub async fn unsubscribe_by_token(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<StatusCode> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    service.unsubscribe_by_token(&token).await?;
    Ok(StatusCode::OK)
}

pub async fn admin_list_subscribers(
    State(service): State<AppService>,
) -> Result<Json<Vec<SubscriberDto>>> {
    Ok(Json(service.list_subscribers_admin().await?))
}

pub async fn admin_remove_subscriber(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.remove_subscriber(id).await?;
    Ok(StatusCode::OK)
}

// === CONTACT MESSAGES ("write to the author") ===

pub async fn submit_contact_message(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<CreateContactMessageRequest>,
) -> Result<StatusCode> {
    let ip = extract_ip(&headers);
    service
        .check_rate_limit("contact_message", &ip, 5, 3600)
        .await?;
    service.submit_contact_message(body, Some(ip)).await?;
    Ok(StatusCode::OK)
}

pub async fn admin_list_contact_messages(
    State(service): State<AppService>,
) -> Result<Json<Vec<ContactMessageDto>>> {
    Ok(Json(service.list_contact_messages_admin().await?))
}

pub async fn admin_mark_contact_message_read(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.mark_contact_message_read(id).await?;
    Ok(StatusCode::OK)
}

pub async fn admin_remove_contact_message(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.remove_contact_message(id).await?;
    Ok(StatusCode::OK)
}

// === CABINET GAZETTE ===

pub async fn get_gazette_home(State(service): State<AppService>) -> Result<Json<GazetteHomeDto>> {
    Ok(Json(service.get_gazette_home().await?))
}

pub async fn get_gazette_room(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<GazetteRoomDto>> {
    let year = params.get("year").and_then(|s| s.parse::<i32>().ok());
    Ok(Json(service.get_gazette_room(year).await?))
}

pub async fn list_gazette_for_work(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<GazetteLeafDto>>> {
    Ok(Json(service.list_gazette_for_work(id).await?))
}

pub async fn list_gazette(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<GazetteLeavesPage>> {
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(1);
    let per_page = params
        .get("perPage")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(12);
    Ok(Json(service.list_gazette_public(page, per_page).await?))
}

pub async fn list_tales(State(service): State<AppService>) -> Result<Json<Vec<GazetteLeafDto>>> {
    Ok(Json(service.list_tales_public().await?))
}

/// Какой язык предложить по стране посетителя. Ответ зависит от адреса, поэтому
/// ни браузер, ни общий кэш его хранить не должны.
pub async fn site_locale(
    State(service): State<AppService>,
    headers: HeaderMap,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> impl IntoResponse {
    let ip = client_ip_from_headers(&headers);
    let locale = service.site_locale(ip.as_deref(), params.get("country").map(String::as_str));
    (
        [(axum::http::header::CACHE_CONTROL, "private, no-store")],
        Json(locale),
    )
}

pub async fn section_counts(
    State(service): State<AppService>,
    Query(q): Query<SectionCountsQuery>,
) -> Result<Json<SectionCounts>> {
    Ok(Json(service.section_counts(q).await?))
}

pub async fn admin_reorder_tales(
    State(service): State<AppService>,
    Json(body): Json<ReorderTalesRequest>,
) -> Result<StatusCode> {
    service.admin_reorder_tales(body.ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_gazette_leaf(
    State(service): State<AppService>,
    Path(slug): Path<String>,
) -> Result<Json<GazetteLeafDto>> {
    Ok(Json(service.get_gazette_leaf_public(&slug).await?))
}

pub async fn admin_list_gazette_leaves(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<GazetteLeavesPage>> {
    let status = params
        .get("status")
        .map(|s| s.trim())
        .filter(|s| !s.is_empty() && *s != "all");
    let kind = params
        .get("kind")
        .map(|s| s.trim())
        .filter(|s| !s.is_empty() && *s != "all");
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(1);
    let per_page = params
        .get("perPage")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(20);
    Ok(Json(
        service
            .admin_list_gazette_leaves(status, kind, page, per_page)
            .await?,
    ))
}

pub async fn admin_get_gazette_leaf(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<GazetteLeafDto>> {
    Ok(Json(service.admin_get_gazette_leaf(id).await?))
}

pub async fn admin_create_gazette_leaf(
    State(service): State<AppService>,
    Json(body): Json<SaveGazetteLeafRequest>,
) -> Result<(StatusCode, Json<GazetteLeafDto>)> {
    let leaf = service.admin_create_gazette_leaf(body).await?;
    Ok((StatusCode::CREATED, Json(leaf)))
}

pub async fn admin_update_gazette_leaf(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<SaveGazetteLeafRequest>,
) -> Result<Json<GazetteLeafDto>> {
    Ok(Json(service.admin_update_gazette_leaf(id, body).await?))
}

pub async fn admin_delete_gazette_leaf(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_gazette_leaf(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_list_gazette_feeds(
    State(service): State<AppService>,
) -> Result<Json<Vec<GazetteFeedDto>>> {
    Ok(Json(service.admin_list_gazette_feeds().await?))
}

pub async fn admin_create_gazette_feed(
    State(service): State<AppService>,
    Json(body): Json<SaveGazetteFeedRequest>,
) -> Result<(StatusCode, Json<GazetteFeedDto>)> {
    let feed = service.admin_create_gazette_feed(body).await?;
    Ok((StatusCode::CREATED, Json(feed)))
}

pub async fn admin_update_gazette_feed(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<SaveGazetteFeedRequest>,
) -> Result<Json<GazetteFeedDto>> {
    Ok(Json(service.admin_update_gazette_feed(id, body).await?))
}

pub async fn admin_delete_gazette_feed(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_gazette_feed(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_refresh_gazette_desk(
    State(service): State<AppService>,
) -> Result<Json<GazetteRefreshReport>> {
    Ok(Json(service.refresh_gazette_desk().await?))
}

pub async fn admin_list_gazette_cuttings(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<GazetteCuttingsPage>> {
    let bucket = if params
        .get("dismissed")
        .map(|v| v == "true")
        .unwrap_or(false)
    {
        "aside"
    } else {
        params.get("bucket").map(|s| s.as_str()).unwrap_or("inbox")
    };
    let feed_id = params.get("feedId").and_then(|s| Uuid::parse_str(s).ok());
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(1);
    let per_page = params
        .get("perPage")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(20);
    Ok(Json(
        service
            .admin_list_gazette_cuttings(bucket, feed_id, page, per_page)
            .await?,
    ))
}

pub async fn admin_dismiss_gazette_cutting(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_dismiss_gazette_cutting(id, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_restore_gazette_cutting(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_dismiss_gazette_cutting(id, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_pin_gazette_cutting(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_pin_gazette_cutting(id, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_unpin_gazette_cutting(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_pin_gazette_cutting(id, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_promote_gazette_cutting(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<GazetteLeafDto>> {
    Ok(Json(service.admin_promote_gazette_cutting(id).await?))
}

pub async fn watch_gazette_leaf(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Json(body): Json<WatchGazetteLeafRequest>,
) -> Result<Json<GazetteWatchCreatedResponse>> {
    service
        .check_rate_limit("gazette_watch", &extract_ip(&headers), 15, 3600)
        .await?;
    let (user_id, email, confirmed, name) = if let Some(token) = bearer_token(&headers) {
        match service.get_user_from_session(token).await {
            Ok(u) => {
                let confirmed = u.email_confirmed();
                (Some(u.id), u.email, confirmed, Some(u.display_name))
            }
            Err(_) => (None, None, false, None),
        }
    } else {
        (None, None, false, None)
    };
    Ok(Json(
        service
            .watch_gazette_leaf(&slug, body, user_id, email.as_deref(), confirmed, name.as_deref())
            .await?,
    ))
}

/// Ссылка из письма слежения. POST по той же причине, что и у книги дома.
pub async fn confirm_gazette_watch(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<StatusCode> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    if service.confirm_gazette_watch(&token).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound("Confirmation link not found or expired".into()))
    }
}

pub async fn get_gazette_watch(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<Json<GazetteWatchInfo>> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    service
        .get_gazette_watch_by_token(&token)
        .await?
        .map(Json)
        .ok_or_else(|| AppError::NotFound("Watch not found".into()))
}

pub async fn leave_gazette_watch(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<StatusCode> {
    service
        .check_rate_limit("token", &extract_ip(&headers), 60, 3600)
        .await?;
    service.leave_gazette_watch(&token).await?;
    Ok(StatusCode::OK)
}

pub async fn user_profile_gazette_watches(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<GazetteWatchDto>>> {
    let token = bearer_token(&headers).ok_or(AppError::Unauthorized)?;
    let user = service.get_user_from_session(token).await?;
    Ok(Json(
        service
            .list_user_gazette_watches(user.id, user.email.as_deref())
            .await?,
    ))
}

// === СКРОМНЫЕ ЭПИЧЕСКИЕ БИТВЫ ===

pub async fn list_battle_cards(
    State(service): State<AppService>,
) -> Result<Json<Vec<BattleCardDto>>> {
    Ok(Json(service.list_battle_cards_public().await?))
}

pub async fn list_battle_etude_cards(
    State(service): State<AppService>,
) -> Result<Json<Vec<BattleCardDto>>> {
    Ok(Json(service.list_battle_cards_etude_only().await?))
}

pub async fn get_battle_frames(
    State(service): State<AppService>,
) -> Result<Json<crate::battles::BattleFrames>> {
    Ok(Json(service.get_battle_frames().await?))
}

pub async fn admin_list_battle_cards(
    State(service): State<AppService>,
) -> Result<Json<Vec<BattleCardDto>>> {
    Ok(Json(service.admin_list_battle_cards().await?))
}

pub async fn admin_get_battle_card(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<BattleCardDto>> {
    Ok(Json(service.admin_get_battle_card(id).await?))
}

pub async fn admin_create_battle_card(
    State(service): State<AppService>,
    Json(body): Json<SaveBattleCardRequest>,
) -> Result<(StatusCode, Json<BattleCardDto>)> {
    let card = service.admin_create_battle_card(body).await?;
    Ok((StatusCode::CREATED, Json(card)))
}

pub async fn admin_update_battle_card(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<SaveBattleCardRequest>,
) -> Result<Json<BattleCardDto>> {
    Ok(Json(service.admin_update_battle_card(id, body).await?))
}

pub async fn admin_delete_battle_card(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_battle_card(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_reorder_battle_cards(
    State(service): State<AppService>,
    Json(body): Json<ReorderBattleCardsRequest>,
) -> Result<StatusCode> {
    service.admin_reorder_battle_cards(body.ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_save_battle_frames(
    State(service): State<AppService>,
    Json(body): Json<crate::battles::BattleFrames>,
) -> Result<Json<crate::battles::BattleFrames>> {
    Ok(Json(service.save_battle_frames(body).await?))
}

/// The keeper's saved dresses. Not on the public frames route: a preset is
/// something the desk keeps in a drawer, not something a card wears.
pub async fn admin_get_battle_frame_presets(
    State(service): State<AppService>,
) -> Result<Json<crate::battles::BattleFramePresets>> {
    Ok(Json(service.get_battle_frame_presets().await?))
}

pub async fn admin_save_battle_frame_presets(
    State(service): State<AppService>,
    Json(body): Json<crate::battles::BattleFramePresets>,
) -> Result<Json<crate::battles::BattleFramePresets>> {
    Ok(Json(service.save_battle_frame_presets(body).await?))
}

/// Upload one card-frame picture, keeping its transparency.
///
/// Deliberately NOT the ordinary `/upload`: that writes four JPEG renditions,
/// and a JPEG of a cut-out frame is a rectangle of white where the card should
/// show through. Frames are UI chrome and live apart from the archive's images.
pub async fn admin_upload_battle_frame_art(
    State(config): State<Config>,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        if field.name() != Some("file") {
            continue;
        }
        let data = field
            .bytes()
            .await
            .map_err(|e| AppError::BadRequest(e.to_string()))?;
        if data.len() > MAX_IMAGE_BYTES {
            return Err(AppError::BadRequest("Image file is too large".into()));
        }
        let bytes = data.to_vec();
        let asset = tokio::task::spawn_blocking(move || build_frame_asset(&bytes))
            .await
            .map_err(|e| AppError::Internal(format!("Frame processing task failed: {}", e)))??;

        let relative = format!("frames/{}.webp", Uuid::new_v4());
        write_bytes(&config.upload_dir, &relative, &asset.webp).await?;
        tracing::info!(
            target: "gotiga_server::media",
            event = "battle_frame_uploaded",
            path = %relative,
            bytes = asset.webp.len(),
            outcome = "ok",
            "card frame uploaded"
        );
        return Ok(Json(serde_json::json!({
            "url": public_static_url(&relative),
            "width": asset.width,
            "height": asset.height,
            "hasAlpha": asset.has_alpha,
        })));
    }
    Err(AppError::BadRequest("No file field found".to_string()))
}

/// Ширина уменьшенной копии рамки. Карта на полке (261 px) и в клетке боя (140 px)
/// на экране двойной плотности занимает до 522 px, этому хватает 480; лист взятия
/// (400 px) читает полную картинку. Полная рамка весит 380–560 КБ, копия около 95.
const FRAME_SMALL_PX: u32 = 480;

/// Уменьшить рамку до `FRAME_SMALL_PX` по ширине. Рамка и так не шире — отдаётся
/// как есть. Цвет перед уменьшением умножается на прозрачность и потом
/// возвращается: иначе тёмный цвет невидимых пикселей отверстия красил бы
/// его кромку.
fn build_small_frame(data: &[u8]) -> Result<Vec<u8>> {
    let decoded = image::load_from_memory(data)
        .map_err(|e| AppError::BadRequest(format!("Invalid image file: {}", e)))?;
    if decoded.width() <= FRAME_SMALL_PX {
        return Ok(data.to_vec());
    }
    let rgba = decoded.to_rgba8();
    let mut premultiplied = rgba.clone();
    for p in premultiplied.pixels_mut() {
        let a = p.0[3] as u32;
        for c in 0..3 {
            p.0[c] = ((p.0[c] as u32 * a + 127) / 255) as u8;
        }
    }
    let height = ((rgba.height() as u64 * FRAME_SMALL_PX as u64) / rgba.width() as u64).max(1) as u32;
    let mut small = image::imageops::resize(&premultiplied, FRAME_SMALL_PX, height, FilterType::Lanczos3);
    for p in small.pixels_mut() {
        let a = p.0[3] as u32;
        if a > 0 && a < 255 {
            for c in 0..3 {
                p.0[c] = ((p.0[c] as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    let out = encode_webp_rgba(&small);
    Ok(if out.len() < data.len() { out } else { data.to_vec() })
}

/// Уменьшенная копия рамки: `/static/frames-s/<имя>.webp` отдаёт то, что лежит в
/// `frames/<имя>.webp`, шириной не больше `FRAME_SMALL_PX`.
///
/// Копия делается при первом запросе и кладётся рядом на склад (`frames-s/`):
/// ни переноса старых рамок, ни согласования выкладки с сервером не нужно, а
/// перерисованная картинка (файл новее копии) пересобирается сама.
pub async fn battle_frame_small(
    State(config): State<Config>,
    Path(file): Path<String>,
) -> Result<impl IntoResponse> {
    let stem = file
        .strip_suffix(".webp")
        .filter(|s| !s.is_empty() && s.len() <= 100)
        .filter(|s| s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .ok_or_else(|| AppError::NotFound("Frame picture".into()))?;
    let root = std::path::Path::new(&config.upload_dir);
    let source = root.join("frames").join(format!("{stem}.webp"));
    let small = root.join("frames-s").join(format!("{stem}.webp"));

    let source_time = fs::metadata(&source)
        .await
        .map_err(|_| AppError::NotFound("Frame picture".into()))?
        .modified()
        .ok();
    let small_time = fs::metadata(&small).await.ok().and_then(|m| m.modified().ok());
    let fresh = match (source_time, small_time) {
        (Some(src), Some(sm)) => sm >= src,
        (_, Some(_)) => true,
        _ => false,
    };

    let bytes = if fresh {
        fs::read(&small).await.map_err(AppError::Io)?
    } else {
        let original = fs::read(&source).await.map_err(AppError::Io)?;
        let built = tokio::task::spawn_blocking(move || build_small_frame(&original))
            .await
            .map_err(|e| AppError::Internal(format!("Frame processing task failed: {}", e)))??;
        // Сначала во временный файл: читатель не должен увидеть половину картинки.
        let relative = format!("frames-s/{stem}.webp");
        let tmp = format!("frames-s/.{stem}-{}.tmp", Uuid::new_v4());
        write_bytes(&config.upload_dir, &tmp, &built).await?;
        fs::rename(root.join(&tmp), root.join(&relative))
            .await
            .map_err(AppError::Io)?;
        built
    };
    Ok((
        StatusCode::OK,
        [
            (axum::http::header::CONTENT_TYPE, "image/webp"),
            (axum::http::header::CACHE_CONTROL, "public, max-age=604800"),
        ],
        bytes,
    ))
}

// === ДВИЖЕНИЯ ===

/// Свод движений — публично, как и рамки: сцена читает его на каждом событии.
pub async fn get_battle_motions(
    State(service): State<AppService>,
) -> Result<Json<crate::battles::BattleMotions>> {
    Ok(Json(service.get_battle_motions().await?))
}

pub async fn admin_save_battle_motions(
    State(service): State<AppService>,
    Json(body): Json<crate::battles::BattleMotions>,
) -> Result<Json<crate::battles::BattleMotions>> {
    Ok(Json(service.save_battle_motions(body).await?))
}

// === BATTLE ASSETS ===

pub async fn admin_list_battle_asset_sheets(
    State(service): State<AppService>,
) -> Result<Json<Vec<BattleAssetSheetDto>>> {
    Ok(Json(service.list_battle_asset_sheets().await?))
}

/// The sheet is stored in the bytes it arrived in — no rendition, no resize.
/// A JPEG copy of a sheet with an alpha channel would throw away the very
/// thing the cut reads.
pub async fn admin_add_battle_asset_sheet(
    State(service): State<AppService>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<BattleAssetSheetDto>)> {
    let mut name: Option<String> = None;
    let mut file_name: Option<String> = None;
    let mut data: Option<Bytes> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        match field.name().unwrap_or("") {
            "name" => name = field.text().await.ok().filter(|s| !s.trim().is_empty()),
            "file" => {
                file_name = field.file_name().map(|f| f.to_string());
                data = Some(
                    field
                        .bytes()
                        .await
                        .map_err(|e| AppError::BadRequest(e.to_string()))?,
                );
            }
            _ => {}
        }
    }

    let data = data.ok_or_else(|| AppError::BadRequest("No file field found".to_string()))?;
    if data.len() > MAX_IMAGE_BYTES {
        return Err(AppError::BadRequest("Image file is too large".into()));
    }
    // Falling back to the file's own name, stem only: an upload with nothing
    // typed still arrives with something a keeper recognises.
    let fallback = file_name
        .as_deref()
        .map(|f| f.rsplit('/').next().unwrap_or(f))
        .and_then(|f| f.rsplit_once('.').map(|(stem, _)| stem).or(Some(f)))
        .unwrap_or("Лист")
        .to_string();
    let sheet = service
        .admin_add_battle_asset_sheet(name.as_deref().unwrap_or(&fallback), data.to_vec())
        .await?;
    Ok((StatusCode::CREATED, Json(sheet)))
}

pub async fn admin_rename_battle_asset_sheet(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<SaveBattleAssetSheetRequest>,
) -> Result<Json<BattleAssetSheetDto>> {
    Ok(Json(
        service.admin_rename_battle_asset_sheet(id, &body.name).await?,
    ))
}

pub async fn admin_delete_battle_asset_sheet(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_battle_asset_sheet(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Show what a cut would produce, without writing a file. POST rather than GET
/// because the settings are a body, not a query string — and because a
/// proposal is a piece of work, not a lookup.
pub async fn admin_slice_battle_asset_sheet(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<SliceSheetRequest>,
) -> Result<Json<BattleSheetCutDto>> {
    Ok(Json(
        service
            .admin_slice_battle_asset_sheet(id, body.settings)
            .await?,
    ))
}

pub async fn admin_cut_battle_asset_sheet(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<CutSheetRequest>,
) -> Result<(StatusCode, Json<Vec<BattleAssetDto>>)> {
    let saved = service
        .admin_cut_battle_asset_sheet(id, body.settings, body.picks)
        .await?;
    Ok((StatusCode::CREATED, Json(saved)))
}

/// One part of a proposed cut at full size, for drawing rectangles on. The
/// review grid's previews are shrunk to fit eighty of them in one reply; this
/// fetches the single piece being worked on.
pub async fn admin_battle_sheet_part(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<BattleSheetPartRequest>,
) -> Result<Json<BattleSheetPartFullDto>> {
    Ok(Json(
        service
            .admin_battle_sheet_part(id, body.settings, body.index)
            .await?,
    ))
}

/// Take hand-drawn rectangles off a part already in the store. The part
/// itself stays: the rectangles are additions, not a replacement.
pub async fn admin_split_battle_asset(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<SplitBattleAssetRequest>,
) -> Result<(StatusCode, Json<Vec<BattleAssetDto>>)> {
    let saved = service.admin_split_battle_asset(id, body.rects).await?;
    Ok((StatusCode::CREATED, Json(saved)))
}

pub async fn admin_list_battle_assets(
    State(service): State<AppService>,
    Query(query): Query<ListBattleAssetsQuery>,
) -> Result<Json<Vec<BattleAssetDto>>> {
    let sheet = match query.sheet_id.as_deref().map(str::trim) {
        None | Some("") => AssetSheetFilter::Any,
        Some("loose") => AssetSheetFilter::Loose,
        Some(raw) => AssetSheetFilter::One(
            Uuid::parse_str(raw).map_err(|_| AppError::BadRequest("That is not a sheet id".into()))?,
        ),
    };
    Ok(Json(
        service.list_battle_assets(sheet, query.role, query.q).await?,
    ))
}

pub async fn admin_add_battle_asset(
    State(service): State<AppService>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<BattleAssetDto>)> {
    let mut name: Option<String> = None;
    let mut role: Option<String> = None;
    let mut data: Option<Bytes> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        match field.name().unwrap_or("") {
            "name" => name = field.text().await.ok().filter(|s| !s.trim().is_empty()),
            "role" => role = field.text().await.ok().filter(|s| !s.trim().is_empty()),
            "file" => {
                data = Some(
                    field
                        .bytes()
                        .await
                        .map_err(|e| AppError::BadRequest(e.to_string()))?,
                );
            }
            _ => {}
        }
    }

    let data = data.ok_or_else(|| AppError::BadRequest("No file field found".to_string()))?;
    if data.len() > MAX_IMAGE_BYTES {
        return Err(AppError::BadRequest("Image file is too large".into()));
    }
    let asset = service
        .admin_add_battle_asset(
            name.as_deref().unwrap_or("Деталь"),
            role.as_deref(),
            data.to_vec(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(asset)))
}

pub async fn admin_update_battle_asset(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<SaveBattleAssetRequest>,
) -> Result<Json<BattleAssetDto>> {
    Ok(Json(service.admin_update_battle_asset(id, body).await?))
}

pub async fn admin_delete_battle_asset(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_battle_asset(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_reorder_battle_assets(
    State(service): State<AppService>,
    Json(body): Json<ReorderBattleCardsRequest>,
) -> Result<StatusCode> {
    service.admin_reorder_battle_assets(body.ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

// === TOOLS ===

/// Convert one image to another common format and hand the result straight
/// back — the only handler in this server that returns raw image bytes
/// instead of a saved file's URL, because there is nothing to save: this is
/// a one-off conversion for the keeper's own use, never written to disk or
/// the media library.
pub async fn admin_convert_image(mut multipart: Multipart) -> Result<impl IntoResponse> {
    let mut format: Option<String> = None;
    let mut max_dimension: Option<u32> = None;
    let mut file_name: Option<String> = None;
    let mut file_data: Option<Bytes> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "format" {
            format = field.text().await.ok().filter(|s| !s.trim().is_empty());
        } else if name == "maxDimension" {
            // Forgiving on purpose: an empty or unparsable value just means
            // "no cap", the same as the field being absent entirely.
            max_dimension = field
                .text()
                .await
                .ok()
                .and_then(|s| s.trim().parse::<u32>().ok())
                .filter(|n| *n > 0);
        } else if name == "file" {
            file_name = Some(field.file_name().unwrap_or("image").to_string());
            file_data = Some(
                field
                    .bytes()
                    .await
                    .map_err(|e| AppError::Io(std::io::Error::other(e)))?,
            );
        }
    }

    let format =
        format.ok_or_else(|| AppError::BadRequest("No target format given".to_string()))?;
    let file_name = file_name.unwrap_or_else(|| "image".to_string());
    let data = file_data.ok_or_else(|| AppError::BadRequest("No file field found".to_string()))?;
    if data.len() > MAX_IMAGE_BYTES {
        return Err(AppError::BadRequest("Image file is too large".into()));
    }

    let bytes = data.to_vec();
    let (mime, ext, out) =
        tokio::task::spawn_blocking(move || convert_image(&bytes, &format, max_dimension))
            .await
            .map_err(|e| AppError::Internal(format!("Conversion task failed: {}", e)))??;

    let base = sanitize_download_basename(&file_name);
    Ok((
        [
            (axum::http::header::CONTENT_TYPE, mime.to_string()),
            (
                axum::http::header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{base}.{ext}\""),
            ),
        ],
        out,
    ))
}

// === RACES ===

/// The scales, on a card that is still being written.
///
/// A `GET` would have been nicer, but the thing being weighed is a whole card
/// with its abilities — that is a body, not a query string.
pub async fn admin_weigh_battle_card(
    State(_service): State<AppService>,
    Json(body): Json<SaveBattleCardRequest>,
) -> Result<Json<BattleWeighDto>> {
    Ok(Json(AppService::weigh_battle_card(&body)))
}

// ── Испытания и партии ───────────────────────────────────────────────────────

/// The visitor behind a bearer token, or a refusal.
///
/// A match belongs to a person: the ledger it can credit is theirs, and the
/// board it moves is theirs. Anonymous play would mean a wallet in the browser,
/// which is the same as infinite money.
async fn current_user(service: &AppService, headers: &HeaderMap) -> Result<crate::models::User> {
    let token = bearer_token(headers).ok_or(AppError::Unauthorized)?;
    service.get_user_from_session(token).await
}

/// Игрок боя: вошедший или гость боя. Только ручки партий берут его, остальные —
/// `current_user`, который гостя не пускает.
async fn current_player(service: &AppService, headers: &HeaderMap) -> Result<crate::models::User> {
    let token = bearer_token(headers).ok_or(AppError::Unauthorized)?;
    service.get_player_from_session(token).await
}

/// Гость боя: имя без почты и дверей, чтобы первый бой обучения шёл без входа.
pub async fn guest_player(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>> {
    let token = service
        .begin_guest_player(
            client_ip_from_headers(&headers),
            extract_user_agent_from_headers(&headers),
        )
        .await?;
    Ok(Json(serde_json::json!({ "sessionToken": token })))
}

/// The shelf of challenges. Visible to a guest without an account — the room
/// shows what is there and asks for a name only when something is at stake.
pub async fn list_battle_challenges(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<BattleChallengeDto>>> {
    let user_id = match bearer_token(&headers) {
        Some(token) => service
            .get_player_from_session(token)
            .await
            .ok()
            .map(|u| u.id),
        None => None,
    };
    Ok(Json(service.list_battle_challenges(user_id, true).await?))
}

pub async fn get_battle_me(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<crate::models::BattleMeDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.battle_me(user.id).await?))
}

/// Стол гостя — с досчитанным заёмом. Принадлежит человеку, как и партия.
pub async fn get_battle_deck(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<crate::models::BattleDeckDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.read_battle_deck(user.id).await?))
}

/// Разложить стол. Целиком, а не по одному месту: половина сохранённой
/// расстановки — не расстановка, а состояние, в котором её застали.
pub async fn save_battle_deck(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::SaveBattleDeckRequest>,
) -> Result<Json<crate::models::BattleDeckDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.save_battle_deck(user.id, &body).await?))
}

pub async fn buy_battle_card(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(req): Json<crate::models::BuyBattleCardRequest>,
) -> Result<Json<crate::models::BuyBattleCardResponse>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.buy_battle_card(user.id, &req).await?))
}

pub async fn raise_battle_card_level(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(req): Json<crate::models::RaiseBattleCardRequest>,
) -> Result<Json<crate::models::RaiseBattleCardResponse>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.raise_battle_card_level(user.id, &req).await?))
}

/// The card has been looked at; the mark comes off.
pub async fn mark_battle_card_seen(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(card_id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.mark_battle_card_seen(user.id, card_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A beacon, not a request: a page reports attention as it goes.
///
/// Rate-limited by address as well as by ledger key. The key alone already caps
/// what any account can ever earn — one grain per work, per tale — but nothing
/// should be able to hammer the wallet table for free.
pub async fn grant_battle_attention(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(req): Json<crate::models::BattleAttentionRequest>,
) -> Result<Json<crate::models::BattleAttentionResponse>> {
    let user = current_user(&service, &headers).await?;
    service
        .check_rate_limit("battle_attention", &extract_ip(&headers), 120, 3600)
        .await?;
    Ok(Json(
        service
            .grant_attention_dust(user.id, &req.kind, req.id, &service.attention_hashes(&headers))
            .await?,
    ))
}

/// Войти в комнату: дар первого входа и проявка.
///
/// POST, а не чтение полки, намеренно — см. `enter_battle_room`: страница,
/// чтение которой пишет строки в книгу, рано или поздно будет прочитана в цикле.
pub async fn enter_battle_room(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(req): Json<crate::models::BattleEnterRequest>,
) -> Result<Json<crate::models::BattleEnterResponse>> {
    let user = current_user(&service, &headers).await?;
    // Оба движения защищены ключом книги, так что предел здесь — про таблицу,
    // а не про деньги: входить в комнату шестьдесят раз в час незачем.
    service
        .check_rate_limit("battle_enter", &extract_ip(&headers), 60, 3600)
        .await?;
    Ok(Json(service.enter_battle_room(user.id, req).await?))
}

/// Лист поручений. Только отчёт: ни одной строки в книгу.
pub async fn list_battle_errands(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<crate::models::BattleErrandDto>>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.list_battle_errands(user.id).await?))
}

pub async fn admin_list_battle_errands(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::AdminBattleErrandDto>>> {
    Ok(Json(service.admin_list_battle_errands().await?))
}

pub async fn admin_save_battle_errand(
    State(service): State<AppService>,
    Json(req): Json<crate::models::SaveBattleErrandRequest>,
) -> Result<Json<crate::models::AdminBattleErrandDto>> {
    Ok(Json(service.admin_save_battle_errand(req).await?))
}

pub async fn admin_delete_battle_errand(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_battle_errand(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_reorder_battle_errands(
    State(service): State<AppService>,
    Json(req): Json<crate::models::ReorderBattleErrandsRequest>,
) -> Result<StatusCode> {
    service.admin_reorder_battle_errands(&req.ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Студия ───────────────────────────────────────────────────────────────────

/// Что видит человек, открывший студию: пустили ли, чем занят ящик, свои рамки.
pub async fn get_studio(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<crate::models::StudioStateDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.studio_state(user.id).await?))
}

/// Библиотека дома — открытые детали склада. Без сессии: из них собирают рамку,
/// и увидеть их должен всякий, кто пришёл посмотреть.
pub async fn get_studio_library(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Vec<crate::models::BattleAssetDto>>> {
    let role = params.get("role").map(|s| s.as_str());
    Ok(Json(service.studio_library(role).await?))
}

/// Своя деталь в ящик. Тем же приёмом, что и деталь рамы дома — лоссовый WebP
/// с альфой: обычный `/upload` пишет JPEG-копии и залил бы бумагой ту самую
/// дыру, ради которой деталь и вырезали.
///
/// Место проверяется ДО записи файла: отказ после того, как байты уже легли на
/// диск, оставил бы мусор, которого никто не считает.
pub async fn add_studio_asset(
    State(service): State<AppService>,
    State(config): State<Config>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<crate::models::StudioAssetDto>> {
    let user = current_user(&service, &headers).await?;
    let mut name = String::new();
    let mut role = String::from("other");
    let mut file: Option<Vec<u8>> = None;
    // Сперва читается ВСЁ, и только потом делается дело. Иначе имя и роль,
    // присланные после файла, не читаются вовсе: обработчик уже ответил, а
    // порядок полей в multipart выбирает не он.
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        match field.name().unwrap_or("") {
            "name" => name = field.text().await.unwrap_or_default(),
            "role" => role = field.text().await.unwrap_or_else(|_| "other".into()),
            "file" => {
                let data = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(e.to_string()))?;
                if data.len() > MAX_IMAGE_BYTES {
                    return Err(AppError::BadRequest("Image file is too large".into()));
                }
                // Место — до всякой работы: отказ после того, как байты уже
                // легли на диск, оставил бы мусор, которого никто не считает.
                service.studio_room_for(user.id, data.len()).await?;
                file = Some(data.to_vec());
            }
            _ => {}
        }
    }
    let bytes = file.ok_or_else(|| AppError::BadRequest("No file field found".to_string()))?;
    let asset = tokio::task::spawn_blocking(move || build_frame_asset(&bytes))
        .await
        .map_err(|e| AppError::Internal(format!("Frame processing failed: {}", e)))??;
    // Второй раз, уже по настоящему весу: WebP обычно легче присланного, но
    // бывает и тяжелее, а ящик считает то, что ляжет на диск.
    service.studio_room_for(user.id, asset.webp.len()).await?;
    let relative = format!("studio/{}.webp", Uuid::new_v4());
    write_bytes(&config.upload_dir, &relative, &asset.webp).await?;
    Ok(Json(
        service
            .add_studio_asset(
                user.id,
                &name,
                &role,
                &format!("/static/{}", relative),
                asset.width as i32,
                asset.height as i32,
                asset.webp.len() as i32,
            )
            .await?,
    ))
}

pub async fn remove_studio_asset(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.remove_studio_asset(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Выложить рамку ОДНИМ ПАКЕТОМ: тело и все её картинки в одном запросе.
///
/// Не двадцатью загрузками подряд. Оборванная на пятнадцатой картинке выкладка
/// оставила бы половину рамки на складе и никого, кто это уберёт, — а человек
/// увидел бы работу, часть которой молча исчезла.
///
/// Поэтому порядок такой: сперва читается и пережимается ВСЁ, потом
/// проверяется место под всё, и только потом пишется на диск. Если запись
/// сорвалась посередине, уже написанное убирается — пакет либо лёг целиком,
/// либо не лёг вовсе.
///
/// Картинки приходят под своими ключами (`local:<uuid>`), теми же, что стоят в
/// теле рамы. Сервер меняет ключ на адрес склада — клиенту не приходится
/// склеивать тело из ответов, а значит и нечему разъехаться.
pub async fn package_studio_frame(
    State(service): State<AppService>,
    State(config): State<Config>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<crate::models::StudioFrameDto>> {
    let user = current_user(&service, &headers).await?;
    let mut id: Option<Uuid> = None;
    let mut name = String::new();
    let mut body: Option<serde_json::Value> = None;
    let mut publish = false;
    let mut lang = String::from("en");
    let mut raw: Vec<(String, Vec<u8>)> = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        let field_name = field.name().unwrap_or("").to_string();
        match field_name.as_str() {
            "id" => {
                let text = field.text().await.unwrap_or_default();
                id = Uuid::parse_str(text.trim()).ok();
            }
            "name" => name = field.text().await.unwrap_or_default(),
            "publish" => publish = matches!(field.text().await.as_deref(), Ok("1") | Ok("true")),
            // Язык, на котором человек работал, когда отдавал раму: на нём с ним
            // и заговорят, когда решение придёт — днём позже.
            "lang" => {
                if let Ok(l) = field.text().await {
                    if let Some(parsed) = crate::lang::Lang::parse(&l) {
                        lang = parsed.code().into();
                    }
                }
            }
            "body" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(e.to_string()))?;
                body = Some(
                    serde_json::from_str(&text)
                        .map_err(|e| AppError::BadRequest(format!("frameUnreadable: {e}")))?,
                );
            }
            key if key.starts_with("local:") => {
                let data = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(e.to_string()))?;
                if data.len() > MAX_IMAGE_BYTES {
                    return Err(AppError::BadRequest("Image file is too large".into()));
                }
                raw.push((key.to_string(), data.to_vec()));
            }
            _ => {}
        }
    }

    let mut body = body.ok_or_else(|| AppError::BadRequest("bodyMissing".into()))?;

    // ① Пережать всё. Ни одного файла ещё не написано.
    let mut made: Vec<(String, EncodedFrame)> = Vec::with_capacity(raw.len());
    for (key, bytes) in raw {
        let asset = tokio::task::spawn_blocking(move || build_frame_asset(&bytes))
            .await
            .map_err(|e| AppError::Internal(format!("Frame processing failed: {}", e)))??;
        made.push((key, asset));
    }

    // ② Место под всё сразу, а не по одной: пакет, влезающий по частям, но не
    // целиком, — это ровно та половина работы, которой быть не должно.
    let total: usize = made.iter().map(|(_, a)| a.webp.len()).sum();
    service.studio_room_for(user.id, total).await?;

    // ③ Написать. Сорвалось — убрать написанное.
    let mut written: Vec<(String, String, EncodedFrame)> = Vec::with_capacity(made.len());
    for (key, asset) in made {
        let relative = format!("studio/{}.webp", Uuid::new_v4());
        if let Err(e) = write_bytes(&config.upload_dir, &relative, &asset.webp).await {
            for (_, done, _) in &written {
                let path = std::path::Path::new(&config.upload_dir).join(done);
                let _ = fs::remove_file(&path).await;
            }
            return Err(e);
        }
        written.push((key, relative, asset));
    }

    // ④ Ключи в теле — на адреса склада.
    let mut swapped = serde_json::to_string(&body)
        .map_err(|_| AppError::Internal("Рамка не сериализуется".into()))?;
    for (key, relative, asset) in &written {
        let url = format!("/static/{}", relative);
        swapped = swapped.replace(key, &url);
        service
            .add_studio_asset(
                user.id,
                &name,
                "other",
                &url,
                asset.width as i32,
                asset.height as i32,
                asset.webp.len() as i32,
            )
            .await?;
    }
    body = serde_json::from_str(&swapped)
        .map_err(|e| AppError::Internal(format!("Рамка не читается обратно: {e}")))?;

    let req = crate::models::SaveStudioFrameRequest { name, body };
    // Куда класть: в свою запись, в новую (ссылка протухла) — или отказ словом,
    // если работа уже на людях.
    let id = service.studio_package_target(user.id, id).await?;
    let frame = match id {
        Some(id) => service.save_studio_frame(user.id, id, req).await?,
        None => service.create_studio_frame(user.id, req).await?,
    };
    service.set_studio_frame_lang(user.id, frame.id, &lang).await?;
    if publish {
        return Ok(Json(service.publish_studio_frame(user.id, frame.id).await?));
    }
    Ok(Json(frame))
}

/// Принести лист на разрез. Байты хранятся как есть: разрез можно повторить с
/// другими настройками, не спрашивая файл заново.
pub async fn add_studio_sheet(
    State(service): State<AppService>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<crate::models::StudioSheetDto>> {
    let user = current_user(&service, &headers).await?;
    let mut name = String::new();
    let mut file: Option<Vec<u8>> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        match field.name().unwrap_or("") {
            "name" => name = field.text().await.unwrap_or_default(),
            "file" => {
                let data = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(e.to_string()))?;
                file = Some(data.to_vec());
            }
            _ => {}
        }
    }
    let bytes = file.ok_or_else(|| AppError::BadRequest("No file field found".to_string()))?;
    Ok(Json(service.add_studio_sheet(user.id, &name, bytes).await?))
}

pub async fn remove_studio_sheet(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.remove_studio_sheet(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn slice_studio_sheet(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<SliceSheetRequest>,
) -> Result<Json<BattleSheetCutDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(
        service.slice_studio_sheet(user.id, id, body.settings).await?,
    ))
}

pub async fn keep_studio_cut(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<CutSheetRequest>,
) -> Result<Json<Vec<crate::models::StudioAssetDto>>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(
        service
            .keep_studio_cut(user.id, id, body.settings, body.picks)
            .await?,
    ))
}

pub async fn studio_sheet_part(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<BattleSheetPartRequest>,
) -> Result<Json<BattleSheetPartFullDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(
        service
            .studio_sheet_part(user.id, id, body.settings, body.index)
            .await?,
    ))
}

pub async fn split_studio_asset(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<SplitBattleAssetRequest>,
) -> Result<Json<Vec<crate::models::StudioAssetDto>>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.split_studio_asset(user.id, id, body.rects).await?))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameStudioAssetRequest {
    pub name: String,
    pub role: String,
}

pub async fn rename_studio_asset(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<RenameStudioAssetRequest>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service
        .rename_studio_asset(user.id, id, &body.name, &body.role)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Сезон ────────────────────────────────────────────────────────────────────

/// Страница сезона. Без имени тоже: смотреть можно всякому — на это и
/// приходят из соцсетей, — а оценивать только со входом.
pub async fn get_studio_season(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<crate::models::StudioSeasonPageDto>> {
    let viewer = studio_viewer(&service, &headers).await;
    Ok(Json(service.studio_season_page(None, viewer).await?))
}

pub async fn get_studio_season_by_number(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(number): Path<i32>,
) -> Result<Json<crate::models::StudioSeasonPageDto>> {
    let viewer = studio_viewer(&service, &headers).await;
    Ok(Json(service.studio_season_page(Some(number), viewer).await?))
}

/// Кто смотрит, если смотрит кто-то знакомый. Неизвестный токен — не отказ:
/// страница сезона видна всем, и «не вошёл» здесь не ошибка.
async fn studio_viewer(service: &AppService, headers: &HeaderMap) -> Option<Uuid> {
    let token = bearer_token(headers)?;
    service.get_user_from_session(token).await.ok().map(|u| u.id)
}

pub async fn enter_studio_season(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::EnterSeasonRequest>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.enter_studio_season(user.id, body.frame_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn rate_studio_entry(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::RateEntryRequest>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.rate_studio_entry(user.id, id, body.value).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Пожаловаться. Без имени тоже: увидеть чужой арт может и не здешний.
pub async fn report_studio_frame(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::ReportFrameRequest>,
) -> Result<StatusCode> {
    let who = studio_viewer(&service, &headers).await;
    service
        .report_studio_frame(who, id, &body.reason, body.note.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Допуск, со стола хозяина ─────────────────────────────────────────────────

pub async fn admin_list_studio_admissions(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::StudioFrameDto>>> {
    Ok(Json(service.list_studio_admissions().await?))
}

/// Утверждённые рамки людей — чтобы надеть одну на карту прямо в диалоге её
/// одобрения.
pub async fn admin_list_approved_studio_frames(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::StudioShownDto>>> {
    Ok(Json(service.list_approved_studio_frames().await?))
}

// ── Свои карты ──────────────────────────────────────────────────────────────

pub async fn get_studio_cards(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<crate::models::StudioCardDto>>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.studio_cards(user.id).await?))
}

pub async fn create_studio_card(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(req): Json<crate::models::SaveStudioCardRequest>,
) -> Result<Json<crate::models::StudioCardDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(
        service
            .save_studio_card(user.id, None, &req.body, &req.lang)
            .await?,
    ))
}

pub async fn save_studio_card(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::models::SaveStudioCardRequest>,
) -> Result<Json<crate::models::StudioCardDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(
        service
            .save_studio_card(user.id, Some(id), &req.body, &req.lang)
            .await?,
    ))
}

pub async fn show_studio_card(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.show_studio_card(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn withdraw_studio_card(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.withdraw_studio_card(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_studio_card(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.delete_studio_card(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Весы человека — ТА ЖЕ функция, что у стола хозяина. Второй счёт однажды
/// разошёлся бы с первым, и человек увидел бы «годна», а приём отказал.
pub async fn weigh_studio_card(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::SaveBattleCardRequest>,
) -> Result<Json<crate::models::BattleWeighDto>> {
    current_user(&service, &headers).await?;
    Ok(Json(AppService::weigh_studio_card(&body)))
}

// ── Свои движения ───────────────────────────────────────────────────────────

pub async fn get_studio_motions(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<crate::models::StudioMotionDto>>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.studio_motions(user.id).await?))
}

pub async fn save_studio_motions(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(req): Json<crate::models::SaveStudioMotionsRequest>,
) -> Result<Json<Vec<crate::models::StudioMotionDto>>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.save_studio_motions(user.id, &req).await?))
}

pub async fn show_studio_motion(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.show_studio_motion(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn withdraw_studio_motion(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.withdraw_studio_motion(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_studio_motion_queue(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::StudioMotionQueueDto>>> {
    Ok(Json(service.studio_motion_queue().await?))
}

pub async fn admin_deny_studio_motion(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::AdmitFrameRequest>,
) -> Result<StatusCode> {
    service
        .deny_studio_motion(id, body.word.as_deref().unwrap_or(""))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_approve_studio_motion(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>> {
    let name = service.approve_studio_motion(id).await?;
    Ok(Json(serde_json::json!({ "id": name })))
}

// ── Свои роды ───────────────────────────────────────────────────────────────

pub async fn get_studio_races(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<crate::models::StudioRaceDto>>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.studio_races(user.id).await?))
}

pub async fn create_studio_race(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(req): Json<crate::models::SaveStudioRaceRequest>,
) -> Result<Json<crate::models::StudioRaceDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.save_studio_race(user.id, None, &req).await?))
}

pub async fn save_studio_race(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::models::SaveStudioRaceRequest>,
) -> Result<Json<crate::models::StudioRaceDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.save_studio_race(user.id, Some(id), &req).await?))
}

pub async fn show_studio_race(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.show_studio_race(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn withdraw_studio_race(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.withdraw_studio_race(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_studio_race(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.delete_studio_race(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_studio_race_queue(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::StudioRaceQueueDto>>> {
    Ok(Json(service.studio_race_queue().await?))
}

pub async fn admin_deny_studio_race(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::AdmitFrameRequest>,
) -> Result<StatusCode> {
    service
        .deny_studio_race(id, body.word.as_deref().unwrap_or(""))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_approve_studio_race(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::ApproveStudioRaceRequest>,
) -> Result<Json<crate::models::BattleRaceDto>> {
    Ok(Json(service.approve_studio_race(id, body).await?))
}

pub async fn admin_studio_card_queue(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::StudioCardQueueDto>>> {
    Ok(Json(service.studio_card_queue().await?))
}

pub async fn admin_deny_studio_card(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::AdmitFrameRequest>,
) -> Result<StatusCode> {
    service
        .deny_studio_card(id, body.word.as_deref().unwrap_or(""))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_approve_studio_card(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::ApproveStudioCardRequest>,
) -> Result<Json<crate::models::BattleCardDto>> {
    Ok(Json(service.approve_studio_card(id, body).await?))
}

pub async fn admin_admit_studio_frame(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::AdmitFrameRequest>,
) -> Result<StatusCode> {
    service.admit_studio_frame(id, body.word.as_deref()).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_deny_studio_frame(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::AdmitFrameRequest>,
) -> Result<StatusCode> {
    service
        .deny_studio_frame(id, body.word.as_deref().unwrap_or(""))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_save_studio_season(
    State(service): State<AppService>,
    Json(body): Json<crate::models::SaveSeasonThemeRequest>,
) -> Result<Json<crate::models::StudioSeasonDto>> {
    Ok(Json(
        service
            .save_studio_season_theme(body.theme.as_deref(), body.theme_note.as_deref())
            .await?,
    ))
}

/// Подвести сезон руками. Та же функция, что и у фоновой задачи, и она
/// идемпотентна: подведённый сезон второй раз не считается.
pub async fn admin_judge_studio_season(
    State(service): State<AppService>,
) -> Result<Json<serde_json::Value>> {
    let season = service.studio_season_now().await?;
    let chosen = service.judge_studio_season(season.id).await?;
    Ok(Json(serde_json::json!({ "toKeeper": chosen })))
}

/// Галерея. Публично: это и есть страница, ради которой приходят из соцсетей.
pub async fn get_studio_gallery(
    State(service): State<AppService>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<crate::models::StudioGalleryDto>> {
    let page = params
        .get("page")
        .and_then(|p| p.parse::<i64>().ok())
        .unwrap_or(0);
    Ok(Json(service.studio_gallery(page).await?))
}

/// Зал авторов. Публично, и по слугу: адрес должен читаться словами.
pub async fn get_studio_author(
    State(service): State<AppService>,
    Path(slug): Path<String>,
) -> Result<Json<crate::models::StudioAuthorDto>> {
    Ok(Json(service.studio_author(&slug).await?))
}

/// Свои лицензии: что человек может носить и однажды продать.
pub async fn get_my_licences(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<crate::models::LicenceDto>>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.my_licences(user.id).await?))
}

/// Лавка. Видна без имени: на неё приходят смотреть.
pub async fn get_market(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::ListingDto>>> {
    Ok(Json(service.market().await?))
}

pub async fn list_licence(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::ListLicenceRequest>,
) -> Result<Json<serde_json::Value>> {
    let user = current_user(&service, &headers).await?;
    let id = service
        .list_thing(
            user.id,
            &body.kind,
            body.subject_id,
            body.price,
            &body.currency,
        )
        .await?;
    Ok(Json(serde_json::json!({ "id": id })))
}

/// Экземпляры карт на прилавке. Отдельным ответом от лицензий: право носить
/// раму и сама карта — разные вещи, и показаны они по-разному.
pub async fn get_market_copies(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::CopyListingDto>>> {
    Ok(Json(service.market_copies().await?))
}

/// Что сейчас на молотке. Видно без имени: смотреть торг приходят все.
pub async fn get_auctions(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::AuctionDto>>> {
    Ok(Json(service.auctions().await?))
}

pub async fn start_auction(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::StartAuctionRequest>,
) -> Result<Json<serde_json::Value>> {
    let user = current_user(&service, &headers).await?;
    let id = service.start_auction(user.id, &body).await?;
    Ok(Json(serde_json::json!({ "id": id })))
}

pub async fn place_bid(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::BidRequest>,
) -> Result<Json<serde_json::Value>> {
    let user = current_user(&service, &headers).await?;
    let amount = service.place_bid(user.id, id, body.amount).await?;
    Ok(Json(serde_json::json!({ "amount": amount })))
}

/// Предложить мену против объявления.
pub async fn offer_trade(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::models::OfferTradeRequest>,
) -> Result<Json<serde_json::Value>> {
    let user = current_user(&service, &headers).await?;
    let id = service.offer_trade(user.id, &body).await?;
    Ok(Json(serde_json::json!({ "id": id })))
}

pub async fn get_trades(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<crate::models::TradeDto>>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.trades(user.id).await?))
}

pub async fn accept_trade(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.accept_trade(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn refuse_trade(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.refuse_trade(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_my_copies(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Vec<crate::models::MyCopyDto>>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.my_copies(user.id).await?))
}

pub async fn withdraw_listing(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.withdraw_listing(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn buy_listing(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>> {
    let user = current_user(&service, &headers).await?;
    let balance = service.buy_listing(user.id, id).await?;
    Ok(Json(serde_json::json!({ "balance": balance })))
}

pub async fn admin_studio_queue(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::StudioEntryDto>>> {
    Ok(Json(service.studio_keeper_queue().await?))
}

pub async fn admin_approve_studio_frame(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::ApproveFrameRequest>,
) -> Result<StatusCode> {
    service.approve_studio_frame(id, body.edition_size).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_strike_studio_frame(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::AdmitFrameRequest>,
) -> Result<StatusCode> {
    service
        .strike_studio_frame(id, body.word.as_deref().unwrap_or(""))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_studio_reports(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::models::StudioReportDto>>> {
    Ok(Json(service.list_studio_reports().await?))
}

pub async fn admin_close_studio_report(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.close_studio_report(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_studio_waiting(
    State(service): State<AppService>,
) -> Result<Json<crate::models::StudioWaitingDto>> {
    Ok(Json(service.studio_waiting().await?))
}

pub async fn accept_studio_agreement(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.accept_studio_agreement(user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_studio_frame(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(req): Json<crate::models::SaveStudioFrameRequest>,
) -> Result<Json<crate::models::StudioFrameDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.create_studio_frame(user.id, req).await?))
}

pub async fn save_studio_frame(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(req): Json<crate::models::SaveStudioFrameRequest>,
) -> Result<Json<crate::models::StudioFrameDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.save_studio_frame(user.id, id, req).await?))
}

pub async fn delete_studio_frame(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let user = current_user(&service, &headers).await?;
    service.delete_studio_frame(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ── Студия ───────────────────────────────────────────────────────────────────

/// Настройки студии. Только со стола хозяина: потолки склада и ворота — это
/// хозяйство дома, а не то, о чём спрашивают гостя.
pub async fn admin_get_studio_settings(
    State(service): State<AppService>,
) -> Result<Json<crate::studio::StudioSettings>> {
    Ok(Json(service.get_studio_settings().await?))
}

pub async fn admin_save_studio_settings(
    State(service): State<AppService>,
    Json(req): Json<crate::studio::StudioSettings>,
) -> Result<Json<crate::studio::StudioSettings>> {
    Ok(Json(service.save_studio_settings(req).await?))
}

pub async fn admin_get_battle_clock(
    State(service): State<AppService>,
) -> Result<Json<crate::models::BattleClock>> {
    Ok(Json(service.get_battle_clock().await?))
}

pub async fn admin_save_battle_clock(
    State(service): State<AppService>,
    Json(req): Json<crate::models::BattleClock>,
) -> Result<Json<crate::models::BattleClock>> {
    Ok(Json(service.save_battle_clock(req).await?))
}

pub async fn admin_get_battle_gift(
    State(service): State<AppService>,
) -> Result<Json<crate::models::BattleGift>> {
    Ok(Json(service.get_battle_gift().await?))
}

pub async fn admin_save_battle_gift(
    State(service): State<AppService>,
    Json(req): Json<crate::models::BattleGift>,
) -> Result<Json<crate::models::BattleGift>> {
    Ok(Json(service.save_battle_gift(req).await?))
}

pub async fn admin_get_battle_dust_rates(
    State(service): State<AppService>,
) -> Result<Json<crate::models::BattleDustRates>> {
    Ok(Json(service.get_battle_dust_rates().await?))
}

pub async fn admin_save_battle_dust_rates(
    State(service): State<AppService>,
    Json(req): Json<crate::models::BattleDustRates>,
) -> Result<Json<crate::models::BattleDustRates>> {
    Ok(Json(service.save_battle_dust_rates(req).await?))
}

/// Расстановка гостя на поле встречи.
pub async fn get_battle_lineup(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(challenge_id): Path<Uuid>,
) -> Result<Json<crate::models::BattleLineupDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(service.read_battle_lineup(user.id, challenge_id).await?))
}

pub async fn save_battle_lineup(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(challenge_id): Path<Uuid>,
    Json(body): Json<crate::models::SaveBattleDeckRequest>,
) -> Result<Json<crate::models::BattleLineupDto>> {
    let user = current_user(&service, &headers).await?;
    Ok(Json(
        service
            .save_battle_lineup(user.id, challenge_id, &body)
            .await?,
    ))
}

pub async fn begin_battle_match(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(challenge_id): Path<Uuid>,
) -> Result<(StatusCode, Json<BattleMatchDto>)> {
    let user = current_player(&service, &headers).await?;
    let dto = service.begin_battle_match(user.id, challenge_id).await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

/// Give the field: the open match ends as the keeper's, without a move.
pub async fn yield_battle_match(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<BattleMatchDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.yield_battle_match(user.id, id).await?))
}

/// Start this challenge from the first position. An open match is dropped,
/// not counted as a loss — they asked to play it again, they did not yield.
pub async fn restart_battle_match(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(challenge_id): Path<Uuid>,
) -> Result<(StatusCode, Json<BattleMatchDto>)> {
    let user = current_player(&service, &headers).await?;
    let dto = service.restart_battle_match(user.id, challenge_id).await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

/// Маршруты забега: видны и без имени.
pub async fn list_battle_routes(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::runs::RouteDto>>> {
    Ok(Json(service.list_battle_routes().await?))
}

/// Начать забег или вернуть незаконченный.
pub async fn start_battle_run(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::runs::StartRunRequest>,
) -> Result<(StatusCode, Json<crate::runs::RunDto>)> {
    let user = current_player(&service, &headers).await?;
    Ok((StatusCode::CREATED, Json(service.start_battle_run(user.id, body).await?)))
}

pub async fn current_battle_run(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Option<crate::runs::RunDto>>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.current_battle_run(user.id).await?))
}

pub async fn get_battle_run(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<crate::runs::RunDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.read_battle_run(user.id, id).await?))
}

/// Начать волну забега или вернуть открытую.
pub async fn begin_battle_run_wave(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    body: Option<Json<crate::runs::BeginWaveRequest>>,
) -> Result<(StatusCode, Json<BattleMatchDto>)> {
    let user = current_player(&service, &headers).await?;
    let body = body.map(|b| b.0).unwrap_or_default();
    Ok((StatusCode::CREATED, Json(service.begin_run_wave(user.id, id, body).await?)))
}

/// Законченные волны забега: по ним игрок открывает пересмотр.
pub async fn list_battle_run_waves(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<crate::runs::WaveLogDto>>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.list_run_waves(user.id, id).await?))
}

/// Пересмотр своей законченной партии до ступени `upto`.
pub async fn replay_battle_match(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Query(q): Query<ReplayQuery>,
) -> Result<Json<crate::models::MatchReplayDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.replay_own_battle_match(user.id, id, q.upto).await?))
}

/// Маршрут дня и общий счёт за сутки.
pub async fn get_battle_daily(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<Option<crate::runs::DailyDto>>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.get_battle_daily(user.id).await?))
}

/// Сыграть проигранную волну снова: тренировка, забег не меняется.
pub async fn practice_battle_run_wave(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    body: Option<Json<crate::runs::BeginWaveRequest>>,
) -> Result<(StatusCode, Json<BattleMatchDto>)> {
    let user = current_player(&service, &headers).await?;
    let body = body.map(|b| b.0).unwrap_or_default();
    Ok((StatusCode::CREATED, Json(service.practice_run_wave(user.id, id, body).await?)))
}

pub async fn abandon_battle_run(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<crate::runs::RunDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.abandon_battle_run(user.id, id).await?))
}

pub async fn admin_list_battle_routes(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::runs::AdminRoute>>> {
    Ok(Json(service.admin_list_battle_routes().await?))
}

pub async fn admin_save_battle_route(
    State(service): State<AppService>,
    Json(body): Json<crate::runs::AdminRoute>,
) -> Result<Json<crate::runs::AdminRoute>> {
    Ok(Json(service.admin_save_battle_route(body).await?))
}

pub async fn admin_delete_battle_route(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_battle_route(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_start_battle_route_probe(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>> {
    let probe = service.admin_start_route_probe(id).await?;
    Ok(Json(serde_json::json!({ "id": probe })))
}

pub async fn admin_read_battle_route_probe(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<crate::runs_probe::RouteProbeState>> {
    Ok(Json(service.admin_read_route_probe(id)?))
}

pub async fn pick_battle_run_reward(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::runs::PickRewardRequest>,
) -> Result<Json<crate::runs::RunDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.pick_run_reward(user.id, id, body).await?))
}

pub async fn swap_battle_run_card(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::runs::SwapRequest>,
) -> Result<Json<crate::runs::RunDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.swap_run_card(user.id, id, body).await?))
}

/// Потратить заряд лечения на карту отряда.
pub async fn heal_battle_run_card(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::runs::HealRequest>,
) -> Result<Json<crate::runs::RunDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.heal_run_card(user.id, id, body).await?))
}

pub async fn take_battle_run_trophy(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::runs::TakeTrophyRequest>,
) -> Result<Json<crate::runs::RunDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.take_run_trophy(user.id, id, body).await?))
}

/// Рубильник и числа режима «Забег».
pub async fn admin_get_battle_run_settings(
    State(service): State<AppService>,
) -> Result<Json<crate::runs::RunSettings>> {
    Ok(Json(service.get_run_settings().await?))
}

pub async fn admin_save_battle_run_settings(
    State(service): State<AppService>,
    Json(body): Json<crate::runs::RunSettings>,
) -> Result<Json<crate::runs::RunSettings>> {
    Ok(Json(service.save_run_settings(body).await?))
}

pub async fn get_battle_match(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<BattleMatchDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.read_battle_match(user.id, id).await?))
}

/// One move by the guest and the keeper's answer, in one round trip.
pub async fn act_in_battle_match(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<BattleActRequest>,
) -> Result<Json<BattleMatchDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.act_in_battle_match(user.id, id, body).await?))
}

/// Автобой: один ход за игрока делает бот и сразу ответ противника. Только
/// для волн забега; чьей рукой ходит игрок, выбирает он сам, включая и выключая.
pub async fn auto_act_in_battle_match(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::BattleAutoRequest>,
) -> Result<Json<BattleMatchDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.auto_act_in_battle_match(user.id, id, body.seq).await?))
}

/// Предвестие: чем хранитель ответит, если ход закончить этим.
///
/// Ничего не пишет и ничего не двигает — та же партия, посчитанная на ветку
/// вперёд. Поэтому и метод, вообще говоря, читающий, а POST лишь потому, что
/// действие не помещается в строку запроса.
pub async fn foresee_battle_match(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::models::ForeseeRequest>,
) -> Result<Json<crate::models::ForeseeDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.foresee_battle_match(user.id, id, body).await?))
}

/// The bench. Admin only, and it writes nothing anywhere.
pub async fn admin_bench_battle(
    State(service): State<AppService>,
    Json(body): Json<BenchRequest>,
) -> Result<Json<BenchDto>> {
    Ok(Json(service.bench_battle(body).await?))
}

/// Сыгранные партии и сводка по ним. Единственное окно в живую игру:
/// до него баланс правился симуляцией по правилам, которых игроки не видели.
pub async fn admin_read_battle_matches(
    State(service): State<AppService>,
) -> Result<Json<crate::models::BattleMatchesDto>> {
    Ok(Json(service.admin_read_battle_matches().await?))
}

#[derive(serde::Deserialize)]
pub struct ReplayQuery {
    /// До какой ступени доиграть. Ноль — расстановка до первого хода.
    #[serde(default)]
    pub upto: usize,
}

/// Пересмотр одной записанной партии на доске.
pub async fn admin_replay_battle_match(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Query(q): Query<ReplayQuery>,
) -> Result<Json<crate::models::MatchReplayDto>> {
    Ok(Json(service.admin_replay_battle_match(id, q.upto).await?))
}

pub async fn admin_list_battle_challenges(
    State(service): State<AppService>,
) -> Result<Json<Vec<BattleChallengeDto>>> {
    Ok(Json(service.list_battle_challenges(None, false).await?))
}

pub async fn admin_create_battle_challenge(
    State(service): State<AppService>,
    Json(body): Json<SaveBattleChallengeRequest>,
) -> Result<(StatusCode, Json<BattleChallengeDto>)> {
    let dto = service.admin_save_battle_challenge(None, body).await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

pub async fn admin_update_battle_challenge(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<SaveBattleChallengeRequest>,
) -> Result<Json<BattleChallengeDto>> {
    Ok(Json(
        service.admin_save_battle_challenge(Some(id), body).await?,
    ))
}

/// Что у гостя сейчас — ровно то, что видит он сам.
pub async fn admin_read_battle_guest(
    State(service): State<AppService>,
    Path(user_id): Path<Uuid>,
) -> Result<Json<crate::models::BattleMeDto>> {
    Ok(Json(service.admin_read_battle_guest(user_id).await?))
}

/// Выдать карты гостю напрямую, минуя покупку.
pub async fn admin_give_battle_cards(
    State(service): State<AppService>,
    Json(body): Json<crate::models::GiveBattleCardsRequest>,
) -> Result<Json<crate::models::GiveBattleCardsResponse>> {
    Ok(Json(service.admin_give_battle_cards(&body).await?))
}

/// Забрать карты обратно.
pub async fn admin_revoke_battle_cards(
    State(service): State<AppService>,
    Json(body): Json<crate::models::RevokeBattleCardsRequest>,
) -> Result<Json<crate::models::GiveBattleCardsResponse>> {
    Ok(Json(service.admin_revoke_battle_cards(&body).await?))
}

/// Из рук хранителя — одному гостю, за настоящее.
pub async fn admin_grant_battle_coin(
    State(service): State<AppService>,
    Json(body): Json<crate::models::GrantBattleCoinRequest>,
) -> Result<Json<crate::models::GrantBattleCoinResponse>> {
    Ok(Json(service.admin_grant_battle_coin(&body).await?))
}

pub async fn admin_reorder_battle_challenges(
    State(service): State<AppService>,
    Json(body): Json<ReorderBattleCardsRequest>,
) -> Result<StatusCode> {
    service.admin_reorder_battle_challenges(body.ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_delete_battle_challenge(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_battle_challenge(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_battle_keywords(
    State(service): State<AppService>,
) -> Result<Json<Vec<BattleKeywordDto>>> {
    Ok(Json(service.list_battle_keywords().await?))
}

pub async fn admin_create_battle_keyword(
    State(service): State<AppService>,
    Json(body): Json<SaveBattleKeywordRequest>,
) -> Result<(StatusCode, Json<BattleKeywordDto>)> {
    let keyword = service.admin_create_battle_keyword(body).await?;
    Ok((StatusCode::CREATED, Json(keyword)))
}

pub async fn admin_update_battle_keyword(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<SaveBattleKeywordRequest>,
) -> Result<Json<BattleKeywordDto>> {
    Ok(Json(service.admin_update_battle_keyword(id, body).await?))
}

pub async fn admin_delete_battle_keyword(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_battle_keyword(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_reorder_battle_keywords(
    State(service): State<AppService>,
    Json(body): Json<ReorderBattleCardsRequest>,
) -> Result<StatusCode> {
    service.admin_reorder_battle_keywords(body.ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Справочник рас несёт таблицу урона по расам, а она меняет урон в бою.
/// Поэтому старую копию держат не десять минут, как прочие публичные чтения
/// (`public_cache_middleware`), а одну: лист карты, показавший прошлое правило,
/// врал бы игроку о бое.
pub async fn list_battle_races(
    State(service): State<AppService>,
) -> Result<(
    [(axum::http::header::HeaderName, &'static str); 1],
    Json<Vec<BattleRaceDto>>,
)> {
    Ok((
        [(
            axum::http::header::CACHE_CONTROL,
            "public, max-age=60, stale-while-revalidate=60",
        )],
        Json(service.list_battle_races().await?),
    ))
}

pub async fn admin_create_battle_race(
    State(service): State<AppService>,
    Json(body): Json<SaveBattleRaceRequest>,
) -> Result<(StatusCode, Json<BattleRaceDto>)> {
    let race = service.admin_create_battle_race(body).await?;
    Ok((StatusCode::CREATED, Json(race)))
}

pub async fn admin_update_battle_race(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Json(body): Json<SaveBattleRaceRequest>,
) -> Result<Json<BattleRaceDto>> {
    Ok(Json(service.admin_update_battle_race(id, body).await?))
}

pub async fn admin_delete_battle_race(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_battle_race(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_set_battle_cards_race(
    State(service): State<AppService>,
    Json(body): Json<crate::models::SetBattleCardsRaceRequest>,
) -> Result<Json<serde_json::Value>> {
    let changed = service
        .admin_set_battle_cards_race(body.card_ids, body.race_id)
        .await?;
    Ok(Json(serde_json::json!({ "changed": changed })))
}

pub async fn admin_reorder_battle_races(
    State(service): State<AppService>,
    Json(body): Json<ReorderBattleCardsRequest>,
) -> Result<StatusCode> {
    service.admin_reorder_battle_races(body.ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn admin_start_battle_probe(
    State(service): State<AppService>,
    Json(body): Json<crate::models::BattleProbeRequest>,
) -> Result<Json<crate::models::BattleProbeStarted>> {
    Ok(Json(service.admin_start_battle_probe(body).await?))
}

pub async fn admin_read_battle_probe(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<crate::siege::ProbeState>> {
    Ok(Json(service.admin_read_battle_probe(id)?))
}

// ── «Спросить сайт»: каталог ответов и подбор записи ─────────────────────────

#[derive(serde::Deserialize)]
pub struct AskRouteRequest {
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub lang: Option<String>,
}

/// Какая запись каталога отвечает на вопрос. Подбор гоняет кодировщик (один на
/// всех под замком), поэтому предел такой же, как у поиска. Текст вопроса
/// нигде не сохраняется.
pub async fn ask_route(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(req): Json<AskRouteRequest>,
) -> Result<Json<crate::ask::AskRoute>> {
    service
        .check_hot_limit("ask", &extract_ip(&headers), 30, 60)
        .await?;
    let lang = crate::lang::Lang::from_tag(req.lang.as_deref());
    Ok(Json(service.ask_route(&req.question, lang).await?))
}

#[derive(serde::Deserialize)]
pub struct AskQuestionsQuery {
    #[serde(default)]
    pub lang: Option<String>,
}

/// Список вопросов окна «Спросить сайт»: тема, страницы и формулировки каждого.
pub async fn ask_questions(
    State(service): State<AppService>,
    Query(q): Query<AskQuestionsQuery>,
) -> Result<Json<Vec<crate::ask::AskQuestion>>> {
    let lang = crate::lang::Lang::from_tag(q.lang.as_deref());
    Ok(Json(service.ask_questions(lang).await?))
}

pub async fn admin_list_ask_answers(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::ask::AskAnswer>>> {
    Ok(Json(service.admin_list_ask_answers().await?))
}

pub async fn admin_save_ask_answer(
    State(service): State<AppService>,
    Json(answer): Json<crate::ask::AskAnswer>,
) -> Result<Json<crate::ask::AskAnswer>> {
    Ok(Json(service.admin_save_ask_answer(answer).await?))
}

pub async fn admin_delete_ask_answer(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    service.admin_delete_ask_answer(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// === TELEGRAM-КАНАЛЫ И ПОСТ О РЕЛИЗЕ ===

pub async fn admin_channel_overview(
    State(service): State<AppService>,
) -> Result<Json<crate::models::AdminChannelOverview>> {
    Ok(Json(service.admin_channel_overview().await?))
}

pub async fn admin_channel_repost(
    State(service): State<AppService>,
    Json(body): Json<crate::models::ChannelRepostRequest>,
) -> Result<Json<crate::models::ChannelRepostResult>> {
    Ok(Json(service.admin_channel_repost(&body.kind, body.id).await?))
}

pub async fn admin_release_save_notes(
    State(service): State<AppService>,
    Path(id): Path<String>,
    Json(body): Json<crate::models::SaveReleaseNotes>,
) -> Result<Json<crate::models::AdminChannelOverview>> {
    Ok(Json(service.admin_release_save_notes(&id, body.notes).await?))
}

pub async fn admin_release_send(
    State(service): State<AppService>,
    Path(id): Path<String>,
    Json(body): Json<crate::models::SendRelease>,
) -> Result<Json<crate::models::AdminChannelOverview>> {
    Ok(Json(service.admin_release_send(&id, &body.langs).await?))
}

pub async fn admin_release_dismiss(
    State(service): State<AppService>,
    Path(id): Path<String>,
) -> Result<Json<crate::models::AdminChannelOverview>> {
    Ok(Json(service.admin_release_dismiss(&id).await?))
}

// ── «Оборона работы» (TASKS-WORK-DEFENCE.md, § 32) ──────────────────────────

/// Всё для страницы режима. Без имени — работы и отряд гостя.
pub async fn get_defence_home(
    State(service): State<AppService>,
    headers: HeaderMap,
) -> Result<Json<crate::defence::DefenceHomeDto>> {
    let user_id = match bearer_token(&headers) {
        Some(token) => service.get_player_from_session(token).await.ok().map(|u| u.id),
        None => None,
    };
    Ok(Json(service.defence_home(user_id).await?))
}

/// Начать партию или вернуть незаконченную.
pub async fn start_defence_run(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::defence::StartDefenceRequest>,
) -> Result<(StatusCode, Json<crate::defence::DefenceRunDto>)> {
    let user = current_player(&service, &headers).await?;
    Ok((StatusCode::CREATED, Json(service.start_defence_run(user.id, body).await?)))
}

/// Команда между волнами.
pub async fn defence_run_command(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::defence::DefenceCommandRequest>,
) -> Result<Json<crate::defence::DefenceRunDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.defence_command(user.id, id, body).await?))
}

/// Конец волны: запись нажатий, сервер переигрывает её сам.
pub async fn finish_defence_wave(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::defence::WaveRequest>,
) -> Result<Json<crate::defence::DefenceRunDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.defence_wave(user.id, id, body).await?))
}

pub async fn abandon_defence_run(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<crate::defence::DefenceRunDto>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.abandon_defence_run(user.id, id).await?))
}

pub async fn admin_get_defence_settings(
    State(service): State<AppService>,
) -> Result<Json<crate::defence::DefenceSettings>> {
    Ok(Json(service.get_defence_settings().await?))
}

pub async fn admin_save_defence_settings(
    State(service): State<AppService>,
    State(config): State<Config>,
    Json(body): Json<crate::defence::DefenceSettings>,
) -> Result<Json<crate::defence::DefenceSettings>> {
    let before = service.get_defence_settings().await?;
    let saved = service.save_defence_settings(body).await?;
    // Звуки, которых в пресетах больше нет, удаляются с диска.
    let kept: std::collections::HashSet<&str> = saved.fx_presets.iter().flat_map(|p| [p.sound.shot.as_str(), p.sound.hit.as_str()]).collect();
    for p in &before.fx_presets {
        for url in [p.sound.shot.as_str(), p.sound.hit.as_str()] {
            let Some(name) = url.strip_prefix("/static/audio/defence/") else { continue };
            if kept.contains(url) || name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.') {
                continue;
            }
            let _ = fs::remove_file(std::path::Path::new(&config.upload_dir).join("audio/defence").join(name)).await;
        }
    }
    Ok(Json(saved))
}

/// Звук для пресета «Эффектов ударов»: mp3, ogg или wav, до 400 КБ.
pub async fn admin_upload_defence_sound(
    State(config): State<Config>,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>> {
    const MAX_SOUND_BYTES: usize = 400 * 1024;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        if field.name() != Some("file") {
            continue;
        }
        let data = field.bytes().await.map_err(|e| AppError::BadRequest(e.to_string()))?;
        if data.len() > MAX_SOUND_BYTES {
            return Err(AppError::BadRequest("Sound file is larger than 400 KB".into()));
        }
        let ext = if data.starts_with(b"OggS") {
            "ogg"
        } else if data.len() > 12 && data.starts_with(b"RIFF") && &data[8..12] == b"WAVE" {
            "wav"
        } else if data.starts_with(b"ID3") || (data.len() > 2 && data[0] == 0xFF && data[1] & 0xE0 == 0xE0) {
            "mp3"
        } else {
            return Err(AppError::BadRequest("Use an mp3, ogg or wav file".into()));
        };
        let relative = format!("audio/defence/{}.{}", Uuid::new_v4(), ext);
        write_bytes(&config.upload_dir, &relative, &data).await?;
        return Ok(Json(serde_json::json!({ "url": public_static_url(&relative) })));
    }
    Err(AppError::BadRequest("No file field found".to_string()))
}

pub async fn admin_list_defence_works(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::defence::AdminDefenceWork>>> {
    Ok(Json(service.admin_defence_works().await?))
}

pub async fn admin_save_defence_work(
    State(service): State<AppService>,
    Json(body): Json<crate::defence::SaveDefenceWork>,
) -> Result<Json<Vec<crate::defence::AdminDefenceWork>>> {
    Ok(Json(service.admin_save_defence_work(body).await?))
}

pub async fn admin_defence_changes(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::defence::DefenceChangeDto>>> {
    Ok(Json(service.admin_defence_changes(200).await?))
}

// Протокол боя «Обороны работы»: партии, проверка, записи, выгрузка, пакетный прогон, проверка по одному.

pub async fn admin_defence_protocol_runs(
    State(service): State<AppService>,
) -> Result<Json<Vec<crate::services::ProtocolRunDto>>> {
    Ok(Json(service.admin_defence_protocol_runs().await?))
}

pub async fn admin_defence_protocol_report(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<crate::services::ProtocolReportDto>> {
    Ok(Json(service.defence_protocol_report(id).await?))
}

pub async fn admin_defence_protocol_records(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    Query(q): Query<crate::services::ProtocolRecordsQuery>,
) -> Result<Json<crate::services::ProtocolRecordsDto>> {
    Ok(Json(service.admin_defence_protocol_records(id, q).await?))
}

pub async fn admin_defence_protocol_export(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse> {
    let text = service.admin_defence_protocol_export(id).await?;
    Ok((
        [
            (axum::http::header::CONTENT_TYPE, "application/x-ndjson".to_string()),
            (axum::http::header::CONTENT_DISPOSITION, format!("attachment; filename=\"defence-{id}.ndjson\"")),
        ],
        text,
    ))
}

pub async fn admin_defence_protocol_batch(
    State(service): State<AppService>,
    Json(body): Json<crate::services::ProtocolBatchRequest>,
) -> Result<Json<defence_core::batch::Summary>> {
    Ok(Json(service.admin_defence_protocol_batch(body).await?))
}

pub async fn admin_defence_protocol_bot_run(
    State(service): State<AppService>,
    Json(body): Json<crate::services::ProtocolBotRunRequest>,
) -> Result<Json<crate::services::ProtocolReportDto>> {
    Ok(Json(service.admin_defence_protocol_bot_run(body.game).await?))
}

pub async fn admin_defence_protocol_one_by_one(
    State(service): State<AppService>,
) -> Result<Json<crate::services::ProtocolOneByOneDto>> {
    Ok(Json(service.admin_defence_protocol_one_by_one().await?))
}

pub async fn admin_defence_probe(
    State(service): State<AppService>,
    Json(body): Json<crate::defence::DefenceProbeRequest>,
) -> Result<Json<crate::defence::DefenceProbeDto>> {
    Ok(Json(service.admin_defence_probe(body).await?))
}

pub async fn admin_get_defence_balance(
    State(service): State<AppService>,
) -> Result<Json<crate::defence::BalanceView>> {
    Ok(Json(service.admin_defence_balance().await?))
}

pub async fn admin_save_defence_balance(
    State(service): State<AppService>,
    Json(body): Json<crate::defence::SaveBalanceRequest>,
) -> Result<Json<crate::defence::SaveBalanceResult>> {
    Ok(Json(service.admin_save_defence_balance(body).await?))
}

pub async fn admin_defence_balance_record(
    State(service): State<AppService>,
    Path(id): Path<i64>,
) -> Result<Json<defence_core::balance::Balance>> {
    Ok(Json(service.admin_defence_balance_record(id).await?))
}

pub async fn admin_rollback_defence_balance(
    State(service): State<AppService>,
    Path(id): Path<i64>,
) -> Result<Json<crate::defence::SaveBalanceResult>> {
    Ok(Json(service.admin_rollback_defence_balance(id).await?))
}

pub async fn admin_save_defence_balance_preset(
    State(service): State<AppService>,
    Json(body): Json<crate::defence::SaveBalancePreset>,
) -> Result<Json<Vec<crate::defence::BalancePresetDto>>> {
    Ok(Json(service.admin_save_defence_balance_preset(body).await?))
}

pub async fn admin_delete_defence_balance_preset(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<crate::defence::BalancePresetDto>>> {
    Ok(Json(service.admin_delete_defence_balance_preset(id).await?))
}

/// Волны движка: редактор админки начинает с них, когда своих нет.
pub async fn admin_defence_built_in_waves() -> Json<Vec<Vec<defence_core::waves::Group>>> {
    Json(defence_core::waves::built_in())
}

// ── «Оборона работы» вместе ─────────────────────────────────────────────

/// Открытые совместные партии: ещё не начаты и ждут игроков.
pub async fn list_defence_coop(State(service): State<AppService>, headers: HeaderMap) -> Result<Json<Vec<crate::coop::RoomSummary>>> {
    current_player(&service, &headers).await?;
    Ok(Json(service.coop_list().await?))
}

pub async fn create_defence_coop(
    State(service): State<AppService>,
    headers: HeaderMap,
    Json(body): Json<crate::services::CoopCreateRequest>,
) -> Result<Json<crate::services::CoopCreated>> {
    let user = current_player(&service, &headers).await?;
    Ok(Json(service.coop_create(user.id, &user.display_name, body).await?))
}

/// Войти по номеру или коду приглашения. Пароль приходит в теле, не в адресе.
pub async fn join_defence_coop(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(key): Path<String>,
    Json(body): Json<crate::services::CoopJoinRequest>,
) -> Result<Json<serde_json::Value>> {
    let user = current_player(&service, &headers).await?;
    let id = service.coop_join(user.id, &user.display_name, &key, body).await?;
    Ok(Json(serde_json::json!({ "id": id })))
}

pub async fn add_defence_coop_local(State(service): State<AppService>, headers: HeaderMap, Path(id): Path<Uuid>) -> Result<Json<serde_json::Value>> {
    let user = current_player(&service, &headers).await?;
    service.coop_add_local(user.id, &user.display_name, id).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn remove_defence_coop_local(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::services::CoopSeatRequest>,
) -> Result<Json<serde_json::Value>> {
    let user = current_player(&service, &headers).await?;
    service.coop_remove_local(user.id, id, body.seat).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn rename_defence_coop_local(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::services::CoopNameRequest>,
) -> Result<Json<serde_json::Value>> {
    let user = current_player(&service, &headers).await?;
    service.coop_rename_local(user.id, id, body.seat, &body.name).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn set_defence_coop_card(
    State(service): State<AppService>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<crate::services::CoopCardRequest>,
) -> Result<Json<serde_json::Value>> {
    let user = current_player(&service, &headers).await?;
    service.coop_set_card(user.id, id, body).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

/// Идущие совместные партии и закрытие одной из них (ключ админа).
pub async fn admin_list_defence_coop(State(service): State<AppService>) -> Result<Json<Vec<serde_json::Value>>> {
    Ok(Json(service.coop_admin_list()))
}

pub async fn admin_close_defence_coop(State(service): State<AppService>, Path(id): Path<Uuid>) -> Result<Json<serde_json::Value>> {
    service.coop_admin_close(id);
    Ok(Json(serde_json::json!({ "ok": true })))
}

/// Смотреть партию без места.
pub async fn defence_coop_watch_socket(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    ws: axum::extract::ws::WebSocketUpgrade,
) -> impl axum::response::IntoResponse {
    ws.max_message_size(1024).on_upgrade(move |socket| async move { service.coop_watch_socket(id, socket).await })
}

/// Соединение партии. Ключ входа приходит первым сообщением, а не в адресе.
pub async fn defence_coop_socket(
    State(service): State<AppService>,
    Path(id): Path<Uuid>,
    ws: axum::extract::ws::WebSocketUpgrade,
) -> impl axum::response::IntoResponse {
    ws.max_message_size(4096).on_upgrade(move |socket| async move { service.coop_socket(id, socket).await })
}
