//! The manual's checks, against pages made for each case.

use super::{
    anchors, animated_problems, animation_problems, image_problems, images, links, page_problems, pointer_problems, readme_problems, slug,
};

/// [RULE] R-DOC-7: a chapter opens with its title, then its Contents line.
#[test]
fn a_chapter_needs_its_title_and_contents_line() {
    let paths = vec!["doc/user/02-x.md".to_owned()];
    assert_eq!(page_problems("doc/user/02-x.md", "# X\n\n[Contents](README.md)\n", &paths), Vec::<String>::new());
    assert_eq!(page_problems("doc/user/02-x.md", "X\n\n[Contents](README.md)\n", &paths).len(), 1);
    assert_eq!(page_problems("doc/user/02-x.md", "# X\n\nText\n", &paths).len(), 1);
}

/// [RULE] R-DOC-7: a volume's README lists every page of its folder.
#[test]
fn a_volume_lists_each_of_its_pages() {
    let paths = vec!["doc/user/README.md".to_owned(), "doc/user/01-a.md".to_owned(), "doc/user/02-b.md".to_owned()];
    let text = "# Volume I\n\n[Turborel Studio Documentation](../README.md)\n\n- [A](01-a.md)\n";
    assert_eq!(page_problems("doc/user/README.md", text, &paths), ["doc/user/README.md: does not list 02-b.md (R-DOC-7)"]);
}

/// [RULE] R-DOC-7 [DESIGN] D60: doc/ holds its images in doc/images/
/// alone, PNG, GIF or SVG.
#[test]
fn an_image_is_kept_in_its_folder_alone() {
    assert_eq!(page_problems("doc/user/shot.png", "", &[]).len(), 1);
    assert_eq!(page_problems("doc/images/shot.bmp", "", &[]).len(), 1);
    assert_eq!(page_problems("doc/images/shot-light.png", "", &[]), Vec::<String>::new());
    assert_eq!(page_problems("doc/images/shot.svg", "", &[]), Vec::<String>::new());
}

/// [RULE] R-DOC-7 [DESIGN] D60: an image says what it shows, and is
/// known as the file it shows, its fragment aside; a picture of a theme
/// is shown as its pair, the light image, then at once the dark one of the
/// same alt text, each of its theme's marker, as GitHub and the
/// documentation site show the one of the reader's theme; an alt text of
/// another picture, "The same", is refused; an image is shown, never
/// linked alone; and an animation is bounded in size.
#[test]
fn an_image_says_what_it_shows() {
    let text = "![The window](../images/w.png) and ![](../images/x.gif)\n```\n![no](y.png)\n```\n";
    assert_eq!(images(text), [("The window".to_owned(), "../images/w.png".to_owned()), (String::new(), "../images/x.gif".to_owned())]);
    let mut linked = Vec::new();
    let problems = image_problems("doc/user/02-window.md", text, &mut linked);
    assert_eq!(problems.len(), 1);
    assert_eq!(linked, ["doc/images/w.png", "doc/images/x.gif"]);
    let pair = "![The window](../images/w-light.png#gh-light-mode-only)\n![The window](../images/w-dark.png#gh-dark-mode-only)\n";
    let mut paired = Vec::new();
    assert_eq!(image_problems("doc/user/02-window.md", pair, &mut paired), Vec::<String>::new());
    assert_eq!(paired, ["doc/images/w-light.png", "doc/images/w-dark.png"]);
    let unmarked = "![The window](../images/w-light.png)\n![The window](../images/w-dark.png)\n";
    assert_eq!(image_problems("doc/user/02-window.md", unmarked, &mut Vec::new()).len(), 4);
    let linked_alone = "![The window](../images/w-light.png#gh-light-mode-only)\n[The window](../images/w-dark.png#gh-dark-mode-only)\n";
    let problems = image_problems("doc/user/02-window.md", linked_alone, &mut Vec::new());
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(problems.iter().any(|p| p.contains("linked, not shown")));
    let same =
        "![The window](../images/w-light.png#gh-light-mode-only)\n![The same, in the dark theme](../images/w-dark.png#gh-dark-mode-only)\n";
    assert_eq!(image_problems("doc/user/02-window.md", same, &mut Vec::new()).len(), 3);
    let other = "![The window](../images/w-light.png#gh-light-mode-only)\n![The worksheet](../images/w-dark.png#gh-dark-mode-only)\n";
    assert_eq!(image_problems("doc/user/02-window.md", other, &mut Vec::new()).len(), 2);
    assert_eq!(animation_problems("doc/images/x.gif", 2 * 1024 * 1024), Vec::<String>::new());
    assert_eq!(animation_problems("doc/images/x.gif", 2 * 1024 * 1024 + 1).len(), 1);
    assert_eq!(animation_problems("doc/images/x.png", 9 * 1024 * 1024), Vec::<String>::new());
}

/// [RULE] R-DOC-7: links in fenced code are not links, and web addresses
/// are not checked.
#[test]
fn links_are_read_outside_code_alone() {
    let text = "See [a](a.md#b) and [web](https://example.org).\n```\n[no](x.md)\n```\n";
    assert_eq!(links(text), ["a.md#b"]);
}

/// [RULE] R-DOC-7: anchors are made as GitHub makes them.
#[test]
fn anchors_are_githubs() {
    assert_eq!(slug("The Object Explorer's tree"), "the-object-explorers-tree");
    assert_eq!(slug("D5. The version"), "d5-the-version");
    assert_eq!(anchors("# A b\ntext\n## C, d\n"), ["a-b", "c-d"]);
}

/// [RULE] R-DOC-9: the README's feature list links each chapter of a
/// feature, so a feature cannot come without the README saying so.
#[test]
fn the_readme_links_each_features_chapter() {
    let paths: Vec<String> =
        ["doc/user/01-installing.md", "doc/user/02-window.md", "doc/user/03-a.md", "doc/user/04-b.md", "doc/user/README.md"]
            .map(str::to_owned)
            .to_vec();
    assert_eq!(readme_problems("- [A](doc/user/03-a.md)", &paths).len(), 1);
    assert_eq!(readme_problems("- [A](doc/user/03-a.md)\n- [B](doc/user/04-b.md)", &paths), Vec::<String>::new());
}

/// [DESIGN] D60: an animation of no frame showing the pointer is refused,
/// one with it taken, and a file that is not a GIF told.
#[test]
fn an_animation_without_the_pointer_is_refused() {
    let dir = std::env::temp_dir().join(format!("studio-docs-pointer-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let plain = crate::images::Pixels { width: 60, height: 60, rgba: [0xF6, 0xF4, 0xF4, 0xFF].repeat(3600) };
    let mut pointed = plain.clone();
    crate::pointer::draw_arrow(&mut pointed, (20, 10));
    crate::images::write_gif(&[(plain.clone(), 10)], &dir.join("plain.gif")).unwrap();
    crate::images::write_gif(&[(plain, 10), (pointed, 10)], &dir.join("pointed.gif")).unwrap();
    let problems = pointer_problems("doc/images/x.gif", &std::fs::read(dir.join("plain.gif")).unwrap());
    assert_eq!(problems.len(), 1);
    assert!(problems.first().unwrap().contains("no frame shows the pointer"));
    assert_eq!(pointer_problems("doc/images/x.gif", &std::fs::read(dir.join("pointed.gif")).unwrap()), Vec::<String>::new());
    assert_eq!(pointer_problems("doc/images/x.gif", b"GIF89a").len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// [DESIGN] D60: an interactive feature listed is refused where its page
/// shows not its animation in each theme, or names no page, or its line is
/// not of three parts; one shown in both is taken.
#[test]
fn an_interactive_feature_without_its_animation_is_refused() {
    let page = |p: &str| {
        (p == "doc/user/a.md")
            .then(|| "![x](../images/a-light.gif#gh-light-mode-only)\n![x](../images/a-dark.gif#gh-dark-mode-only)".to_owned())
    };
    assert_eq!(animated_problems("# a comment\ndoc/user/a.md\ta\tthe feature\n", &page), Vec::<String>::new());
    let missing = animated_problems("doc/user/a.md\tb\tanother", &page);
    assert_eq!(missing.len(), 2);
    assert!(missing.iter().all(|m| m.contains("another is an interactive feature")), "{missing:?}");
    assert_eq!(animated_problems("doc/user/none.md\ta\tx", &page).len(), 1);
    assert_eq!(animated_problems("doc/user/a.md a feature", &page).len(), 1);
}
