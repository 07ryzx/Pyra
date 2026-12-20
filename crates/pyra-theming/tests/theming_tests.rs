use pyra_theming::{NodeQuery, RgbaColor, Stylesheet, ThemeManager};

#[test]
fn test_color_parsing() {
    assert_eq!(RgbaColor::parse("#5865f2"), Some(RgbaColor::new(88, 101, 242, 255)));
    assert_eq!(RgbaColor::parse("#fff"), Some(RgbaColor::new(255, 255, 255, 255)));
    assert_eq!(RgbaColor::parse("rgb(10, 20, 30)"), Some(RgbaColor::new(10, 20, 30, 255)));
    assert_eq!(RgbaColor::parse("rgba(0, 0, 0, 0.5)"), Some(RgbaColor::new(0, 0, 0, 128)));
    assert_eq!(RgbaColor::parse("hsl(0, 100%, 50%)"), Some(RgbaColor::new(255, 0, 0, 255)));
}

#[test]
fn test_css_cascade_specificity_and_vars() {
    let css = r#"
        @import url("https://example.com/base.css");
        :root {
            --bg-main: #1e1e2e;
            --accent: #cba6f7;
        }
        div.card {
            background-color: #000000;
            color: var(--accent);
        }
        .card {
            background-color: var(--bg-main) !important;
        }
    "#;

    let sheet = Stylesheet::parse(css).expect("valid css");
    assert_eq!(sheet.imports, vec!["https://example.com/base.css"]);

    let style = sheet.compute_style(&NodeQuery {
        tag: "div",
        id: None,
        classes: &["card"],
    });
    assert_eq!(style.background_color(), Some(RgbaColor::new(30, 30, 46, 255)));
    assert_eq!(style.color(), Some(RgbaColor::new(203, 166, 247, 255)));
}

#[test]
fn test_theme_manager_catalog_and_quick_css() {
    let mut mgr = ThemeManager::with_builtin_themes();
    assert!(mgr.list_themes().len() >= 3);
    assert!(mgr.catalog().len() >= 6);

    mgr.apply_exclusive("catppuccin-mocha").unwrap();
    let app_style = mgr
        .resolve_node_style(&NodeQuery {
            tag: "div",
            id: None,
            classes: &["phoenix-app"],
        })
        .unwrap();
    assert_eq!(app_style.background_color().unwrap().to_hex(), "#1e1e2e");

    mgr.set_quick_css(".phoenix-app { background-color: #123456; }");
    let overridden = mgr
        .resolve_node_style(&NodeQuery {
            tag: "div",
            id: None,
            classes: &["phoenix-app"],
        })
        .unwrap();
    assert_eq!(overridden.background_color().unwrap().to_hex(), "#123456");
}
