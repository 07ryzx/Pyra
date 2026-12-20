use crate::color::RgbaColor;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CssError {
    #[error("unterminated CSS block or comment")]
    SyntaxError,
    #[error("invalid CSS rule: {0}")]
    InvalidRule(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Specificity(pub u32, pub u32, pub u32);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CssDeclaration {
    pub property: String,
    pub value: String,
    pub important: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CssRule {
    pub selectors: Vec<String>,
    pub declarations: Vec<CssDeclaration>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Stylesheet {
    pub imports: Vec<String>,
    pub variables: HashMap<String, String>,
    pub rules: Vec<CssRule>,
}

#[derive(Debug, Clone, Default)]
pub struct NodeQuery<'a> {
    pub tag: &'a str,
    pub id: Option<&'a str>,
    pub classes: &'a [&'a str],
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComputedStyle {
    pub properties: HashMap<String, String>,
}

impl ComputedStyle {
    pub fn get(&self, prop: &str) -> Option<&str> {
        self.properties.get(prop).map(String::as_str)
    }

    pub fn background_color(&self) -> Option<RgbaColor> {
        self.get("background-color")
            .or_else(|| self.get("background"))
            .and_then(RgbaColor::parse)
    }

    pub fn color(&self) -> Option<RgbaColor> {
        self.get("color").and_then(RgbaColor::parse)
    }

    pub fn opacity(&self) -> Option<f32> {
        self.get("opacity").and_then(|v| v.parse::<f32>().ok())
    }

    pub fn border_radius_px(&self) -> Option<f32> {
        self.get("border-radius")
            .and_then(|v| v.trim_end_matches("px").parse::<f32>().ok())
    }

    pub fn font_family(&self) -> Option<&str> {
        self.get("font-family")
    }

    pub fn is_hidden(&self) -> bool {
        matches!(self.get("display"), Some("none"))
            || matches!(self.get("visibility"), Some("hidden"))
    }
}

impl Stylesheet {
    pub fn parse(input: &str) -> Result<Self, CssError> {
        let cleaned = strip_comments(input);
        let mut sheet = Stylesheet::default();
        let mut rest = cleaned.trim();

        while !rest.is_empty() {
            if rest.starts_with("@import") {
                if let Some(semi) = rest.find(';') {
                    let stmt = rest[..semi].trim();
                    let target = stmt
                        .trim_start_matches("@import")
                        .trim()
                        .trim_start_matches("url(")
                        .trim_end_matches(')')
                        .trim_matches(|c| c == '"' || c == '\'')
                        .to_string();
                    if !target.is_empty() {
                        sheet.imports.push(target);
                    }
                    rest = rest[semi + 1..].trim();
                    continue;
                } else {
                    return Err(CssError::SyntaxError);
                }
            }

            let open = match rest.find('{') {
                Some(idx) => idx,
                None => break,
            };
            let header = rest[..open].trim();
            let after_open = &rest[open + 1..];
            let close = find_matching_brace(after_open).ok_or(CssError::SyntaxError)?;
            let body = &after_open[..close];

            if header.starts_with("@keyframes") || header.starts_with("@font-face") {
                rest = after_open[close + 1..].trim();
                continue;
            }
            if header.starts_with("@media") {
                let inner = Stylesheet::parse(body)?;
                sheet.variables.extend(inner.variables);
                sheet.rules.extend(inner.rules);
                rest = after_open[close + 1..].trim();
                continue;
            }

            let selectors: Vec<String> = header
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .collect();

            let declarations = parse_declarations(body);
            let is_root = selectors.iter().any(|s| s == ":root" || s == "*");
            if is_root {
                for decl in &declarations {
                    if decl.property.starts_with("--") {
                        sheet
                            .variables
                            .insert(decl.property.clone(), decl.value.clone());
                    }
                }
            }

            if !selectors.is_empty() && !declarations.is_empty() {
                sheet.rules.push(CssRule {
                    selectors,
                    declarations,
                });
            }

            rest = after_open[close + 1..].trim();
        }

        Ok(sheet)
    }

    pub fn merge(&mut self, other: Stylesheet) {
        self.imports.extend(other.imports);
        self.variables.extend(other.variables);
        self.rules.extend(other.rules);
    }

    pub fn resolve_value(&self, raw: &str) -> String {
        let mut visited = HashSet::new();
        self.resolve_value_inner(raw, &mut visited)
    }

    fn resolve_value_inner(&self, raw: &str, visited: &mut HashSet<String>) -> String {
        let mut out = raw.trim().to_string();
        let mut iterations = 0;
        while let Some(start) = out.find("var(") {
            if iterations > 16 {
                break;
            }
            iterations += 1;
            let after = &out[start + 4..];
            let Some(end_rel) = find_matching_paren(after) else {
                break;
            };
            let inner = &after[..end_rel];
            let (var_name, fallback) = match inner.find(',') {
                Some(comma) => (inner[..comma].trim(), Some(inner[comma + 1..].trim())),
                None => (inner.trim(), None),
            };

            let replacement = if visited.insert(var_name.to_string()) {
                let val = if let Some(found) = self.variables.get(var_name) {
                    self.resolve_value_inner(found, visited)
                } else if let Some(fb) = fallback {
                    self.resolve_value_inner(fb, visited)
                } else {
                    String::new()
                };
                visited.remove(var_name);
                val
            } else {
                fallback.unwrap_or("").to_string()
            };

            out.replace_range(start..start + 4 + end_rel + 1, &replacement);
        }
        out
    }

    pub fn compute_style(&self, node: &NodeQuery<'_>) -> ComputedStyle {
        let mut matched: Vec<(bool, Specificity, usize, String, String)> = Vec::new();
        let mut order = 0usize;

        for rule in &self.rules {
            for sel in &rule.selectors {
                if let Some(spec) = match_selector(sel, node) {
                    for decl in &rule.declarations {
                        if !decl.property.starts_with("--") {
                            let resolved = self.resolve_value(&decl.value);
                            matched.push((
                                decl.important,
                                spec,
                                order,
                                decl.property.clone(),
                                resolved,
                            ));
                        }
                        order += 1;
                    }
                }
            }
        }

        matched.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));

        let mut props = HashMap::new();
        for (_, _, _, prop, val) in matched {
            props.insert(prop, val);
        }
        ComputedStyle { properties: props }
    }
}

fn strip_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        if ch == '/' && input[i + 1..].starts_with('*') {
            chars.next();
            let mut closed = false;
            while let Some((j, c2)) = chars.next() {
                if c2 == '*' && input[j + 1..].starts_with('/') {
                    chars.next();
                    closed = true;
                    break;
                }
            }
            if !closed {
                break;
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn find_matching_brace(s: &str) -> Option<usize> {
    let mut depth = 1usize;
    for (idx, ch) in s.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(idx);
                }
            }
            _ => {}
        }
    }
    None
}

fn find_matching_paren(s: &str) -> Option<usize> {
    let mut depth = 1usize;
    for (idx, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(idx);
                }
            }
            _ => {}
        }
    }
    None
}

fn parse_declarations(body: &str) -> Vec<CssDeclaration> {
    let mut decls = Vec::new();
    for raw_stmt in body.split(';') {
        let stmt = raw_stmt.trim();
        if stmt.is_empty() {
            continue;
        }
        let Some(colon) = stmt.find(':') else {
            continue;
        };
        let prop = stmt[..colon].trim().to_ascii_lowercase();
        let mut val = stmt[colon + 1..].trim().to_string();
        let important = if val.to_ascii_lowercase().ends_with("!important") {
            let new_len = val.len() - "!important".len();
            val.truncate(new_len);
            val = val.trim().to_string();
            true
        } else {
            false
        };
        if !prop.is_empty() && !val.is_empty() {
            decls.push(CssDeclaration {
                property: prop,
                value: val,
                important,
            });
        }
    }
    decls
}

fn match_selector(selector: &str, node: &NodeQuery<'_>) -> Option<Specificity> {
    let target = selector.split_whitespace().last()?.trim();
    if target == "*" {
        return Some(Specificity(0, 0, 0));
    }

    let mut ids = 0u32;
    let mut classes = 0u32;
    let mut tags = 0u32;

    let mut rest = target;
    if !rest.starts_with('.') && !rest.starts_with('#') && !rest.starts_with(':') {
        let end = rest.find(['.', '#', ':']).unwrap_or(rest.len());
        let tag = &rest[..end];
        if !tag.eq_ignore_ascii_case(node.tag) {
            return None;
        }
        tags += 1;
        rest = &rest[end..];
    }

    while !rest.is_empty() {
        let prefix = rest.chars().next()?;
        let after = &rest[1..];
        let end = after.find(['.', '#', ':']).unwrap_or(after.len());
        let ident = &after[..end];
        match prefix {
            '#' => {
                if node.id != Some(ident) {
                    return None;
                }
                ids += 1;
            }
            '.' => {
                if !node.classes.contains(&ident) {
                    return None;
                }
                classes += 1;
            }
            ':' => {
                classes += 1;
            }
            _ => return None,
        }
        rest = &after[end..];
    }

    Some(Specificity(ids, classes, tags))
}
