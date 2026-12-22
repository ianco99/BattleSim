use serde::Serialize;
use ts_rs::TS;

use crate::ApiError;

pub struct MapImage {
    pub content_type: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
pub struct UploadedMap {
    pub image_id: String,
}

impl MapImage {
    pub const MAXIMUM_SIZE_IN_BYTES: usize = 8 * 1024 * 1024;
    const PNG_START: &'static [u8] = b"\x89PNG\r\n\x1a\n";
    const JPEG_START: &'static [u8] = b"\xff\xd8\xff";
    const RIFF_START: &'static [u8] = b"RIFF";
    const WEBP_MARK: &'static [u8] = b"WEBP";
    const WEBP_MARK_OFFSET: usize = 8;

    pub fn read(bytes: Vec<u8>) -> Result<MapImage, ApiError> {
        if bytes.len() > MapImage::MAXIMUM_SIZE_IN_BYTES {
            return Err(ApiError::invalid_input(format!(
                "A map image has at most {} MB",
                MapImage::MAXIMUM_SIZE_IN_BYTES / 1024 / 1024
            )));
        }
        let content_type: &str = MapImage::find_content_type(&bytes)
            .ok_or_else(|| ApiError::invalid_input("A map is a PNG, JPEG or WebP image"))?;
        Ok(MapImage {
            content_type: content_type.to_string(),
            bytes,
        })
    }

    fn find_content_type(bytes: &[u8]) -> Option<&'static str> {
        if bytes.starts_with(MapImage::PNG_START) {
            return Some("image/png");
        }
        if bytes.starts_with(MapImage::JPEG_START) {
            return Some("image/jpeg");
        }
        let is_webp: bool = bytes.starts_with(MapImage::RIFF_START)
            && bytes
                .get(MapImage::WEBP_MARK_OFFSET..)
                .is_some_and(|rest: &[u8]| rest.starts_with(MapImage::WEBP_MARK));
        if is_webp {
            return Some("image/webp");
        }
        None
    }
}
