//! The manual's layout, as turborel.com's documentation site reads it
//! (R-DOC-7): each page's `# Title`, its `[Contents](README.md)` line, each
//! volume listing its pages, no images in `doc/`, each animation showing
//! the pointer (RULES.md D60), and every relative link of every Markdown
//! file resolving, to a file and to a heading.

use std::path::{Path, PathBuf};

use crate::command::root;
use crate::error::{Result, fail};
use crate::files::ext_is;
use crate::images::MAX_GIF_BYTES;

/// The line that follows a chapter's title (R-DOC-7).
const CONTENTS: &str = "[Contents](README.md)";
/// The link back to the set that a volume's README holds.
const THE_SET: &str = "](../README.md)";

/// Checks the manual, and the links of every Markdown file of `paths`.
pub fn check_manual(paths: &[String]) -> Result<()> {
    let mut problems = Vec::new();
    let mut linked = Vec::new();
    for path in paths.iter().filter(|p| p.starts_with("doc/")) {
        let text = if ext_is(path, "md") { std::fs::read_to_string(root().join(path))? } else { String::new() };
        problems.extend(page_problems(path, &text, paths));
    }
    for path in paths.iter().filter(|p| ext_is(p, "md")) {
        let text = std::fs::read_to_string(root().join(path))?;
        problems.extend(link_problems(path, &text));
        problems.extend(image_problems(path, &text, &mut linked));
    }
    problems.extend(readme_problems(&std::fs::read_to_string(root().join("README.md"))?, paths));
    let animations = std::fs::read_to_string(root().join(ANIMATIONS))?;
    problems.extend(animated_problems(&animations, &|page| std::fs::read_to_string(root().join(page)).ok()));
    for image in paths.iter().filter(|p| p.starts_with(IMAGES)) {
        if !linked.iter().any(|l| l == image) {
            problems.push(format!("{image}: no page links the image (R-DOC-7)"));
        }
        problems.extend(animation_problems(image, std::fs::metadata(root().join(image)).map_or(0, |m| m.len())));
        if ext_is(image, "gif") {
            problems.extend(pointer_problems(image, &std::fs::read(root().join(image))?));
        }
    }
    if problems.is_empty() { Ok(()) } else { fail(problems.join("\n")) }
}

/// What is wrong with the manual's page `path`, of `text`, among `paths`.
pub fn page_problems(path: &str, text: &str, paths: &[String]) -> Vec<String> {
    if path.starts_with(IMAGES) && IMAGE_KINDS.iter().any(|k| ext_is(path, k)) {
        return Vec::new();
    }
    if !ext_is(path, "md") {
        return vec![format!("{path}: doc/ holds its pages and, in {IMAGES}, PNG, GIF and SVG images alone (R-DOC-7)")];
    }
    let lines: Vec<&str> = text.lines().collect();
    let mut problems = Vec::new();
    if !lines.first().is_some_and(|l| l.starts_with("# ")) {
        problems.push(format!("{path}: does not open with its # Title (R-DOC-7)"));
    }
    let depth = path.matches('/').count();
    let is_readme = path.ends_with("/README.md");
    if is_readme && depth == 2 {
        if !text.contains(THE_SET) {
            problems.push(format!("{path}: a volume's README links back to the set (R-DOC-7)"));
        }
        problems.extend(unlisted(path, text, paths));
    } else if !is_readme && lines.get(2).copied() != Some(CONTENTS) {
        problems.push(format!("{path}: its third line is not {CONTENTS} (R-DOC-7)"));
    }
    problems
}

/// The pages of the volume whose README is `readme`, of `text`, that it
/// does not list.
fn unlisted(readme: &str, text: &str, paths: &[String]) -> Vec<String> {
    let folder = readme.trim_end_matches("README.md");
    paths
        .iter()
        .filter_map(|p| p.strip_prefix(folder))
        .filter(|name| !name.contains('/') && ext_is(name, "md") && *name != "README.md")
        .filter(|name| !text.contains(&format!("]({name})")))
        .map(|name| format!("{readme}: does not list {name} (R-DOC-7)"))
        .collect()
}

/// The relative links of `text`, outside fenced code.
pub fn links(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let mut rest = line;
        while let Some(at) = rest.find("](") {
            let after = rest.get(at.saturating_add(2)..).unwrap_or_default();
            let end = after.find(')').unwrap_or(after.len());
            found.push(after.get(..end).unwrap_or_default().to_owned());
            rest = after.get(end..).unwrap_or_default();
        }
    }
    found.retain(|l| !l.starts_with("http://") && !l.starts_with("https://") && !l.starts_with("mailto:"));
    found
}

/// The User's Guide's chapters of what Studio does, each a feature the
/// README's list links: those after Installing and The Window.
const FEATURE_CHAPTERS: &str = "doc/user/";
/// The chapters of the User's Guide that are of no one feature.
const NOT_FEATURES: [&str; 3] = ["01-installing.md", "02-window.md", "README.md"];

/// What the README, `readme`, does not say of what Studio does: each
/// chapter of the User's Guide of a feature, among `paths`, its feature
/// list links (R-DOC-9), so a feature that comes without the README
/// following it is refused.
pub fn readme_problems(readme: &str, paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .filter_map(|p| p.strip_prefix(FEATURE_CHAPTERS))
        .filter(|name| !name.contains('/') && ext_is(name, "md") && !NOT_FEATURES.contains(name))
        .filter(|name| !readme.contains(&format!("](doc/user/{name})")))
        .map(|name| format!("README.md: its feature list links not doc/user/{name}, the chapter of a feature (R-DOC-9)"))
        .collect()
}

/// The folder of the manual's images (RULES.md D60).
const IMAGES: &str = "doc/images/";
/// The kinds of image the manual holds.
const IMAGE_KINDS: [&str; 3] = ["png", "gif", "svg"];

/// The images `text` shows, outside fenced code: each one's alt text and target.
pub fn images(text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        let mut rest = line;
        while !fenced && let Some(at) = rest.find("![") {
            let after = rest.get(at.saturating_add(2)..).unwrap_or_default();
            let Some(close) = after.find("](") else { break };
            let alt = after.get(..close).unwrap_or_default().to_owned();
            let target = after.get(close.saturating_add(2)..).unwrap_or_default();
            let end = target.find(')').unwrap_or(target.len());
            found.push((alt, target.get(..end).unwrap_or_default().to_owned()));
            rest = target.get(end..).unwrap_or_default();
        }
    }
    found
}

/// `target`, a link of a file in `base`, as a path from the root.
fn resolved(base: &Path, target: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for part in base.join(target).components() {
        match part {
            std::path::Component::ParentDir => {
                parts.pop();
            }
            std::path::Component::Normal(p) => parts.push(p.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    parts.join("/")
}

/// The marker of each theme's picture, as GitHub reads it, and the
/// documentation site.
const MARKERS: [(&str, &str); 2] = [("light", "#gh-light-mode-only"), ("dark", "#gh-dark-mode-only")];

/// `target` without its fragment, the file it names.
fn file_of(target: &str) -> &str {
    target.split_once('#').map_or(target, |(file, _)| file)
}

/// The stem and theme of an image named `NAME-light.EXT` or `NAME-dark.EXT`.
fn themed(target: &str) -> Option<(&str, &str)> {
    let file = file_of(target);
    let name = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    name.strip_suffix("-light").map(|stem| (stem, "light")).or_else(|| name.strip_suffix("-dark").map(|stem| (stem, "dark")))
}

/// What is wrong with the images of the Markdown file `path`, of `text`:
/// an alt text that is empty, or that begins "The same", which says of
/// another picture rather than of what it shows; a picture of a theme
/// shown without its pair, the light image then at once the dark, of the
/// same alt text, each of its theme's marker, `#gh-light-mode-only` or
/// `#gh-dark-mode-only`, by which GitHub and the documentation site show
/// the one of the reader's theme; and an image linked rather than shown.
/// Each image it shows, as a path from the root, is added to `linked`.
fn image_problems(path: &str, text: &str, linked: &mut Vec<String>) -> Vec<String> {
    let base = Path::new(path).parent().map_or_else(PathBuf::new, Path::to_path_buf);
    let shown = images(text);
    let mut problems = Vec::new();
    for (at, (alt, target)) in shown.iter().enumerate() {
        if alt.trim().is_empty() || alt.starts_with("The same") {
            problems
                .push(format!("{path}: the image {target} says not what it shows: its alt text is empty, or of another picture (R-DOC-7)"));
        }
        problems.extend(pair_problems(path, &shown, at));
        linked.push(resolved(&base, file_of(target)));
    }
    let mut links = links(text);
    for (_, target) in &shown {
        if let Some(at) = links.iter().position(|l| l == target) {
            links.remove(at);
        }
    }
    for link in links.iter().filter(|l| IMAGE_KINDS.iter().any(|k| ext_is(file_of(l), k))) {
        problems.push(format!("{path}: the image {link} is linked, not shown: a picture is shown, its pair by theme (R-DOC-7)"));
    }
    problems
}

/// What is wrong with the pair of the image at `at` of `shown`, if it is
/// of a theme: its marker, and its partner of the other theme, of the same
/// alt text and its own marker, after it or before it.
fn pair_problems(path: &str, shown: &[(String, String)], at: usize) -> Vec<String> {
    let Some((alt, target)) = shown.get(at) else { return Vec::new() };
    let Some((stem, theme)) = themed(target) else { return Vec::new() };
    let marked = |t: &str, theme: &str| MARKERS.iter().any(|(th, marker)| *th == theme && t.ends_with(marker));
    let mut problems = Vec::new();
    if !marked(target, theme) {
        problems.push(format!("{path}: the image {target} lacks its theme's marker, #gh-{theme}-mode-only (R-DOC-7)"));
    }
    let (near, other) = if theme == "light" { (at.checked_add(1), "dark") } else { (at.checked_sub(1), "light") };
    let partner = near.and_then(|n| shown.get(n)).filter(|(a, t)| a == alt && themed(t) == Some((stem, other)) && marked(t, other));
    if partner.is_none() {
        problems.push(format!(
            "{path}: the image {target} is not beside its {other} one of the same alt text and marker, the pair shown by theme (R-DOC-7)"
        ));
    }
    problems
}

/// What is wrong with the manual's animation `path`, of `bytes`: more
/// than an animation may take, so the pages load fast (R-DOC-7).
pub fn animation_problems(path: &str, bytes: u64) -> Vec<String> {
    if ext_is(path, "gif") && bytes > MAX_GIF_BYTES {
        vec![format!("{path}: {bytes} bytes, more than an animation may take, {MAX_GIF_BYTES} (R-DOC-7)")]
    } else {
        Vec::new()
    }
}

/// The list of the interactive features the manual shows as they are used
/// (RULES.md D60).
const ANIMATIONS: &str = "xtask/animations.tsv";

/// What is wrong of the features `list` names, each a line of its page,
/// its animation's name and the feature, by tabs, `#` lines aside: a page
/// `read` cannot read, or one that does not show the feature's animation
/// in the light theme and the dark.
pub fn animated_problems(list: &str, read: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let mut problems = Vec::new();
    for line in list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let mut parts = line.split('\t');
        let (Some(page), Some(gif), Some(feature)) = (parts.next(), parts.next(), parts.next()) else {
            problems.push(format!("{ANIMATIONS}: the line {line} is not a page, an animation and a feature, by tabs"));
            continue;
        };
        let Some(text) = read(page) else {
            problems.push(format!("{ANIMATIONS}: {page}, of {feature}, is no page"));
            continue;
        };
        for theme in ["light", "dark"] {
            if !text.contains(&format!("../images/{gif}-{theme}.gif")) {
                problems.push(format!(
                    "{page}: {feature} is an interactive feature, and the page shows no animation of it, {gif}-{theme}.gif (RULES.md D60)"
                ));
            }
        }
    }
    problems
}

/// What is wrong with the manual's animation `path`, of `bytes`: no frame
/// that shows the pointer `cargo xtask screenshots` draws (RULES.md D60),
/// as the window's screenshots hold none, so an animation made without it
/// shows clicks of no pointer; or a file that is not a GIF.
pub fn pointer_problems(path: &str, bytes: &[u8]) -> Vec<String> {
    match crate::pointer::gif_frames(bytes) {
        Ok(frames) if frames.iter().any(crate::pointer::shows_arrow) => Vec::new(),
        Ok(_) => vec![format!("{path}: no frame shows the pointer `cargo xtask screenshots` draws (RULES.md D60)")],
        Err(e) => vec![format!("{path}: {e}")],
    }
}

/// What is wrong with the links of the Markdown file `path`, of `text`.
fn link_problems(path: &str, text: &str) -> Vec<String> {
    let base = Path::new(path).parent().map_or_else(PathBuf::new, Path::to_path_buf);
    let mut problems = Vec::new();
    for link in links(text) {
        let (file, fragment) = link.split_once('#').map_or((link.as_str(), None), |(f, h)| (f, Some(h)));
        // An image's fragment is its theme's marker, not a heading.
        let fragment = fragment.filter(|_| !IMAGE_KINDS.iter().any(|k| ext_is(file, k)));
        let target = if file.is_empty() { PathBuf::from(path) } else { base.join(file) };
        let full = root().join(&target);
        if !full.exists() {
            problems.push(format!("{path}: the link {link} names no file"));
            continue;
        }
        if let Some(fragment) = fragment {
            let headings = std::fs::read_to_string(&full).unwrap_or_default();
            if !anchors(&headings).iter().any(|a| a == fragment) {
                problems.push(format!("{path}: the link {link} names no heading"));
            }
        }
    }
    problems
}

/// The anchors of a Markdown text's headings, as GitHub makes them.
pub fn anchors(text: &str) -> Vec<String> {
    text.lines().filter(|l| l.starts_with('#')).map(|l| slug(l.trim_start_matches('#').trim())).collect()
}

/// A heading's anchor, as GitHub makes it: lower case, spaces as hyphens,
/// other punctuation dropped.
pub fn slug(heading: &str) -> String {
    heading
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests;
