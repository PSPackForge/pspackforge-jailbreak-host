// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

use std::fs::{self, File};
use std::io::{Cursor, Read};
use std::path::{Component, Path};

use base64::Engine;

#[derive(Debug, Clone, Default)]
pub struct ElninoExtractResult {
    pub file_count: usize,
    pub supported_firmwares: Vec<String>,
    pub wip_firmwares: Vec<String>,
}

fn is_fw_version_token(raw: &str) -> bool {
    let Some((maj, min)) = raw.split_once('.') else {
        return false;
    };
    !maj.is_empty()
        && min.len() == 2
        && maj.bytes().all(|b| b.is_ascii_digit())
        && min.bytes().all(|b| b.is_ascii_digit())
}

/// Parses supported and WIP firmware lists from `BreadJS/elnino` `README.md`
/// and `src/firmware/supported.js` so UI labels update automatically on sync.
pub fn parse_elnino_firmware_status(
    readme: Option<&str>,
    supported_js: Option<&str>,
) -> (Vec<String>, Vec<String>) {
    let mut supported = Vec::new();
    let mut wip = Vec::new();

    if let Some(md) = readme {
        for line in md.lines() {
            let trimmed = line.trim();
            if !trimmed.starts_with('|') {
                continue;
            }
            let cells: Vec<&str> = trimmed
                .split('|')
                .map(str::trim)
                .filter(|c| !c.is_empty())
                .collect();
            if cells.len() < 2 {
                continue;
            }
            let fw = cells[0].trim_matches('`').trim();
            if !is_fw_version_token(fw) {
                continue;
            }
            let status_lower = cells[1].to_ascii_lowercase();
            let is_wip = cells[1].contains('🔴')
                || status_lower.contains("not yet")
                || status_lower.contains("wip");
            let is_supported = !is_wip
                && (cells[1].contains('🟢') || status_lower.contains("supported"));
            if is_supported && !supported.iter().any(|x| x == fw) {
                supported.push(fw.to_string());
            } else if is_wip && !wip.iter().any(|x| x == fw) {
                wip.push(fw.to_string());
            }
        }
    }

    if let Some(js) = supported_js {
        let array_slice = js
            .find("SUPPORTED_FIRMWARES")
            .and_then(|pos| js[pos..].find('[').map(|b| &js[pos + b..]))
            .and_then(|s| s.find(']').map(|end| &s[..=end]))
            .unwrap_or("");
        for part in array_slice.split(['\'', '"']) {
            let candidate = part.trim();
            if is_fw_version_token(candidate)
                && !wip.iter().any(|x| x == candidate)
                && !supported.iter().any(|x| x == candidate)
            {
                supported.push(candidate.to_string());
            }
        }
    }

    supported.sort();
    wip.sort();
    (supported, wip)
}

/// Extracts static web and payload assets from a `BreadJS/elnino` GitHub zipball
/// and parses supported/WIP firmware lists from `README.md` and `src/firmware/supported.js`.
pub fn extract_elnino_zipball_assets(
    zip_bytes: &[u8],
    dest_dir: &Path,
) -> Result<ElninoExtractResult, String> {
    extract_github_zipball_with_filter(
        zip_bytes,
        dest_dir,
        &[
            "index.html",
            "styles.css",
            "elfldr.elf",
            "project-logo.png",
            "src",
            "payloads",
        ],
    )
}

/// Extracts static web and payload assets from an `ArabPixel/WebKitty` GitHub zipball.
pub fn extract_webkitty_zipball_assets(zip_bytes: &[u8], dest_dir: &Path) -> Result<usize, String> {
    let res = extract_github_zipball_with_filter(
        zip_bytes,
        dest_dir,
        &["index.html", "exploit.html", "cache.html", "includes", "src"],
    )?;
    Ok(res.file_count)
}

/// Parses supported PS5 firmware bounds (`[min, max]`, e.g. `["3.00", "13.60"]`)
/// from `itsPLK/ps5-webkit-autoloader`'s `frontend/pointer/index.html` runtime gate
/// (`fw < X.XX || fw > Y.YY`) with fallback to its `README.md`.
pub fn parse_autoloader_firmware_range(
    pointer_html: Option<&str>,
    readme_text: Option<&str>,
) -> Vec<String> {
    let parse_fw = |s: &str| -> Option<String> {
        let token: String = s
            .trim()
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let (maj_s, min_s) = token.split_once('.')?;
        if min_s.len() != 2 || !min_s.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let maj = maj_s.parse::<u16>().ok()?;
        let min = min_s.parse::<u16>().ok()?;
        if !(1..=30).contains(&maj) || min > 99 {
            return None;
        }
        Some(format!("{maj}.{min:02}"))
    };

    if let Some(html) = pointer_html {
        if let Some(lt_idx) = html.find("fw <") {
            let after_lt = &html[lt_idx + 4..];
            if let Some(min_fw) = parse_fw(after_lt) {
                if let Some(gt_idx) = after_lt.find("fw >") {
                    if let Some(max_fw) = parse_fw(&after_lt[gt_idx + 4..]) {
                        return vec![min_fw, max_fw];
                    }
                }
            }
        }
    }

    if let Some(readme) = readme_text {
        for line in readme.lines() {
            if line.to_ascii_lowercase().contains("supports firmwares") {
                let normalized = line
                    .replace("&ndash;", "-")
                    .replace("&mdash;", "-")
                    .replace('–', "-")
                    .replace('—', "-")
                    .replace("<b>", " ")
                    .replace("</b>", " ");
                for word in normalized.split_whitespace() {
                    if let Some((a, b)) = word.split_once('-') {
                        if let (Some(min_fw), Some(max_fw)) = (parse_fw(a), parse_fw(b)) {
                            return vec![min_fw, max_fw];
                        }
                    }
                }
            }
        }
    }

    Vec::new()
}

/// Parses supported PS4 firmware versions from a synced `ArabPixel/WebKitty`
/// directory (`includes/js/firmware.js` `min:`/`max:` bounds and `index.html`
/// `<option value="X.YY">` entries), returning a sorted, deduplicated list.
pub fn parse_webkitty_supported_firmwares(webkitty_dir: &Path) -> Vec<String> {
    let mut found: Vec<(u16, String)> = Vec::new();
    let mut push_fw = |token: &str| {
        let trimmed = token.trim();
        let Some((maj_s, min_s)) = trimmed.split_once('.') else {
            return;
        };
        if min_s.len() != 2 || !min_s.chars().all(|c| c.is_ascii_digit()) {
            return;
        }
        let Ok(maj) = maj_s.parse::<u16>() else {
            return;
        };
        let Ok(min) = min_s.parse::<u16>() else {
            return;
        };
        if !(4..=20).contains(&maj) || min > 99 {
            return;
        }
        let code = maj * 100 + min;
        let formatted = format!("{maj}.{min:02}");
        if !found.iter().any(|(c, _)| *c == code) {
            found.push((code, formatted));
        }
    };

    if let Ok(fw_js) = fs::read_to_string(webkitty_dir.join("includes/js/firmware.js")) {
        for line in fw_js.lines() {
            let trimmed = line.trim();
            for key in ["min:", "max:"] {
                if let Some(rest) = trimmed.strip_prefix(key) {
                    let num: String = rest
                        .trim()
                        .chars()
                        .take_while(|c| c.is_ascii_digit() || *c == '.')
                        .collect();
                    push_fw(&num);
                }
            }
        }
    }

    if let Ok(index_html) = fs::read_to_string(webkitty_dir.join("index.html")) {
        for part in index_html.split("<option value=\"").skip(1) {
            if let Some((val, _)) = part.split_once('"') {
                push_fw(val);
            }
        }
    }

    found.sort_by_key(|(code, _)| *code);
    found.into_iter().map(|(_, s)| s).collect()
}

fn extract_github_zipball_with_filter(
    zip_bytes: &[u8],
    dest_dir: &Path,
    allowed_top: &[&str],
) -> Result<ElninoExtractResult, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes))
        .map_err(|e| format!("Failed opening GitHub zipball archive: {e}"))?;

    let mut file_count = 0usize;
    let mut readme_text: Option<String> = None;
    let mut supported_js_text: Option<String> = None;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed reading zip entry {i}: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let Some(enclosed) = entry.enclosed_name() else {
            continue;
        };
        let components: Vec<_> = enclosed
            .components()
            .filter_map(|c| match c {
                Component::Normal(s) => s.to_str(),
                _ => None,
            })
            .collect();
        if components.len() < 2 {
            continue;
        }
        let rel_parts = &components[1..];
        let rel_joined = rel_parts.join("/");
        let top_entry = rel_parts[0];

        let wants_readme = rel_joined.eq_ignore_ascii_case("README.md");
        let wants_supported_js = rel_joined == "src/firmware/supported.js";
        let extract_file = allowed_top.contains(&top_entry);

        if !extract_file && !wants_readme {
            continue;
        }

        let mut buf = Vec::new();
        entry
            .read_to_end(&mut buf)
            .map_err(|e| format!("Failed reading {rel_joined}: {e}"))?;

        if wants_readme {
            readme_text = Some(String::from_utf8_lossy(&buf).to_string());
        }
        if wants_supported_js {
            supported_js_text = Some(String::from_utf8_lossy(&buf).to_string());
        }
        if !extract_file {
            continue;
        }

        let mut out_path = dest_dir.to_path_buf();
        for seg in rel_parts {
            out_path.push(seg);
        }
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed creating directory {}: {e}", parent.display()))?;
        }
        fs::write(&out_path, &buf)
            .map_err(|e| format!("Failed writing {}: {e}", out_path.display()))?;
        file_count += 1;
    }

    let (supported_firmwares, wip_firmwares) =
        parse_elnino_firmware_status(readme_text.as_deref(), supported_js_text.as_deref());

    Ok(ElninoExtractResult {
        file_count,
        supported_firmwares,
        wip_firmwares,
    })
}

/// Extracts the base64-encoded ZIP payload embedded in a runtime-fetched
/// `itsPLK/ps5-webkit-autoloader` release host script.
pub fn extract_embedded_zip_from_host_script(
    script: &str,
    dest_dir: &Path,
) -> Result<usize, String> {
    let marker = "EMBEDDED_ZIP_B64";
    let start_idx = script
        .find(marker)
        .ok_or_else(|| "EMBEDDED_ZIP_B64 marker not found in host script".to_string())?;
    let after = &script[start_idx + marker.len()..];
    let open_paren = after
        .find('(')
        .ok_or_else(|| "Malformed EMBEDDED_ZIP_B64 tuple".to_string())?;
    let mut b64 = String::new();
    let mut in_quote = false;
    let mut quote_char = '"';
    for ch in after[open_paren + 1..].chars() {
        if !in_quote {
            if ch == ')' {
                break;
            }
            if ch == '"' || ch == '\'' {
                in_quote = true;
                quote_char = ch;
            }
        } else if ch == quote_char {
            in_quote = false;
        } else if !ch.is_whitespace() {
            b64.push(ch);
        }
    }
    if b64.is_empty() {
        return Err("Empty EMBEDDED_ZIP_B64 payload".to_string());
    }

    let zip_bytes = base64::engine::general_purpose::STANDARD
        .decode(b64.as_bytes())
        .map_err(|e| format!("Failed decoding embedded zip base64: {e}"))?;

    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes))
        .map_err(|e| format!("Failed opening embedded zip archive: {e}"))?;

    let mut count = 0usize;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed reading zip entry {i}: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let rel = entry
            .enclosed_name()
            .ok_or_else(|| "Unsafe path in embedded zip".to_string())?
            .to_path_buf();
        let out_path = dest_dir.join(&rel);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed creating directory {}: {e}", parent.display()))?;
        }
        let mut buf = Vec::new();
        entry
            .read_to_end(&mut buf)
            .map_err(|e| format!("Failed reading {}: {e}", rel.display()))?;
        let mut out_file = File::create(&out_path)
            .map_err(|e| format!("Failed creating {}: {e}", out_path.display()))?;
        std::io::Write::write_all(&mut out_file, &buf)
            .map_err(|e| format!("Failed writing {}: {e}", out_path.display()))?;
        count += 1;
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_elnino_firmware_status_from_readme_and_supported_js() {
        let readme = "\
| Firmware | Status |
| :------: | :----- |
| 14.23    | 🟢 Supported |
| 14.22    | 🟢 Supported |
| 14.20    | 🔴 Not yet — coming very soon |
| 14.10    | 🟢 Supported |
| 14.00    | 🟢 Supported |
";
        let (supported, wip) = parse_elnino_firmware_status(Some(readme), None);
        assert_eq!(supported, vec!["14.00", "14.10", "14.22", "14.23"]);
        assert_eq!(wip, vec!["14.20"]);

        let js = "const SUPPORTED_FIRMWARES = ['14.00', '14.10', '14.22', '14.23', '14.40', '14.42'];";
        let (supported2, wip2) = parse_elnino_firmware_status(Some(readme), Some(js));
        assert_eq!(
            supported2,
            vec!["14.00", "14.10", "14.22", "14.23", "14.40", "14.42"]
        );
        assert_eq!(wip2, vec!["14.20"]);
    }

    #[test]
    fn extracts_elnino_and_webkitty_zipballs() {
        let mut zip_buf = Vec::new();
        {
            let mut zw = zip::ZipWriter::new(Cursor::new(&mut zip_buf));
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("BreadJS-elnino-abc123/index.html", opts).unwrap();
            std::io::Write::write_all(&mut zw, b"<html>elnino</html>").unwrap();
            zw.start_file("BreadJS-elnino-abc123/elfldr.elf", opts).unwrap();
            std::io::Write::write_all(&mut zw, b"ELF").unwrap();
            zw.finish().unwrap();
        }
        let tmp = tempfile::tempdir().unwrap();
        let res = extract_elnino_zipball_assets(&zip_buf, tmp.path()).unwrap();
        assert_eq!(res.file_count, 2);
        assert_eq!(
            fs::read_to_string(tmp.path().join("index.html")).unwrap(),
            "<html>elnino</html>"
        );
    }

    #[test]
    fn extracts_embedded_zip_from_host_script() {
        let mut zip_buf = Vec::new();
        {
            let mut zw = zip::ZipWriter::new(Cursor::new(&mut zip_buf));
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("index.html", opts).unwrap();
            std::io::Write::write_all(&mut zw, b"<html>ok</html>").unwrap();
            zw.finish().unwrap();
        }
        let b64 = base64::engine::general_purpose::STANDARD.encode(&zip_buf);
        let script = format!("EMBEDDED_ZIP_B64 = (\n  \"{b64}\"\n)\n");
        let tmp = tempfile::tempdir().unwrap();
        let count = extract_embedded_zip_from_host_script(&script, tmp.path()).unwrap();
        assert_eq!(count, 1);
        assert_eq!(
            fs::read_to_string(tmp.path().join("index.html")).unwrap(),
            "<html>ok</html>"
        );
    }
}
