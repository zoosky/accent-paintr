//! Photos of the site. The picture only has their address, and Accent makes them smaller.

use accent_paintr_core::prelude::*;

/// The longest side of a photo in pixels. Accent makes no images above 4096.
const LONGEST_SIDE: f32 = 2000.;

const KINDS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "gif"];

/// Returns the size in pixels for a picture with this size on the page.
pub fn size(width: f32, height: f32) -> (u32, u32) {
    let scale = (LONGEST_SIDE / width.max(height)).min(1.);
    let pixels = |side: f32| (side * scale).round().max(1.) as u32;
    (pixels(width), pixels(height))
}

/// Returns the address of the folder with the photos beside a page, without a slash at its end.
///
/// Accent 0.30.0-rc.10 and later send it as the setting `media-folder`. Older versions only send the address of the
/// page, which is another one for a page such as `storm.md` and for a page with its own address.
pub fn folder(
    settings: &[(String, String)],
    page: Option<&str>,
    languages: &str,
) -> Option<String> {
    let sent = settings.iter().find(|(key, _)| key == "media-folder");
    if let Some((_, folder)) = sent {
        return Some(folder.trim_end_matches('/').to_string());
    }
    let page = without_language(page?.trim_matches('/'), languages);
    // The address of the page has some escapes already, so a `%` in it stays as it is.
    let page = escape(page, "/%");
    Some(
        format!("/content-media/{page}")
            .trim_end_matches('/')
            .to_string(),
    )
}

/// Returns the photo with a name in a recipe: a file in the folder of the page, or its address on the site.
pub fn linked(folder: Option<&str>, name: &str, size: (u32, u32)) -> Result<Image> {
    let address = ["/media", "/content-media"].into_iter().find_map(|folder| {
        let file = name.strip_prefix(folder)?;
        Some((folder, file.strip_prefix('/')?))
    });
    let (folder, file) = match address {
        Some(address) => address,
        // Accent does not publish files in folders below the page.
        None if name.contains('/') => anyhow::bail!(
            "it has to be a file beside the page, or start with /media/ or /content-media/"
        ),
        None => {
            let folder = folder.ok_or_else(|| anyhow::anyhow!("this text is not in a page"))?;
            (folder, name)
        }
    };
    let is_wrong = |part: &str| part.is_empty() || part.starts_with('.') || part.contains('\\');
    if file.split('/').any(is_wrong) {
        anyhow::bail!("this is not the name of a file");
    }
    let kind = file.rsplit_once('.').map(|(_, kind)| kind.to_lowercase());
    if !kind.is_some_and(|kind| KINDS.contains(&kind.as_str())) {
        anyhow::bail!("its name has to end with one of {}", KINDS.join(", "));
    }
    let file = escape(file, "/");
    let (width, height) = size;
    // JPEG, because Accent makes much larger WebP files.
    let address = format!("{folder}/{file}?w={width}&h={height}&fit=cover&fmt=jpeg");
    Image::linked(address, size)
}

/// Returns the path of a translated page as that of the page in the main language, because they are in
/// the same folder. The languages are those in the settings of the plugin, such as `de, fr`.
fn without_language<'a>(page: &'a str, languages: &str) -> &'a str {
    let (first, rest) = page.split_once('/').unwrap_or((page, ""));
    // A list in the settings comes as the text `["de", "fr"]`.
    let is_other = |letter: char| !letter.is_alphanumeric() && letter != '-' && letter != '_';
    let mut languages = languages.split(is_other).filter(|l| !l.is_empty());
    match languages.any(|language| language == first) {
        true => rest,
        false => page,
    }
}

/// Returns a path as it is in an address. These other characters also stay as they are.
fn escape(path: &str, others: &str) -> String {
    let is_plain = |byte: u8| {
        byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) || others.as_bytes().contains(&byte)
    };
    let bytes = path.bytes().map(|byte| match is_plain(byte) {
        true => char::from(byte).to_string(),
        false => format!("%{byte:02X}"),
    });
    bytes.collect()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn the_folder_from_accent_is_used() {
        let sent = [
            ("other".to_string(), "value".to_string()),
            (
                "media-folder".to_string(),
                "/content-media/trips%20%26%20more".to_string(),
            ),
        ];
        let folder = folder(&sent, Some("/de/else/where"), "[\"de\"]");
        assert_eq!(folder.as_deref(), Some("/content-media/trips%20%26%20more"));
    }

    #[test]
    fn older_versions_only_send_the_page() {
        let folder = |page| folder(&[], page, "[\"de\", \"fr\"]");
        let expected = |path: &str| Some(path.to_string());
        assert_eq!(
            folder(Some("/trips/glacier")),
            expected("/content-media/trips/glacier")
        );
        assert_eq!(
            folder(Some("/de/trips/glacier/")),
            expected("/content-media/trips/glacier")
        );
        assert_eq!(
            folder(Some("/A%20walk & more")),
            expected("/content-media/A%20walk%20%26%20more")
        );
        assert_eq!(folder(Some("/")), expected("/content-media"));
        assert_eq!(folder(None), None);
    }
}
