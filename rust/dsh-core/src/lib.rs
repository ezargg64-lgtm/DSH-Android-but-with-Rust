//! Rust port of the pure hot paths in
//! `app/src/main/java/io/github/jackwener/dsh/core/capability/ScreenModel.kt`:
//! [`ScreenDiff::of`], [`LimitNotice::find`] and [`OutwardAction::matches`].
//!
//! Semantics intentionally match the Kotlin originals exactly, including
//! UTF-16 length checks (Kotlin `String.length`) and Unicode lower-casing,
//! so the Kotlin implementations can stay as the fallback until the JNI
//! wiring in `docs/rust.md` lands.

use std::collections::{HashMap, HashSet};

#[cfg(feature = "jni")]
mod jni_bridge;

/// One element of a screen read. Mirrors the Kotlin `UiElement` fields the
/// ported functions need.
#[derive(Debug, Clone, PartialEq)]
pub struct UiElement {
    pub cls: String,
    pub text: Option<String>,
    pub desc: Option<String>,
    pub res_id: Option<String>,
    pub x: i32,
    pub y: i32,
    pub flags: Vec<String>,
    pub editable: bool,
    /// Status bar / notification shade (ignored by diffs).
    pub system: bool,
}

impl UiElement {
    pub fn label(&self) -> Option<&str> {
        self.text
            .as_deref()
            .filter(|t| !t.trim().is_empty())
            .or_else(|| self.desc.as_deref().filter(|d| !d.trim().is_empty()))
    }

    /// `[e3] Button "OK" desc="…" #res {flags} @x,y`, without indentation.
    pub fn line(&self, id: &str) -> String {
        let mut s = String::new();
        s.push('[');
        s.push_str(id);
        s.push_str("] ");
        s.push_str(&self.cls);
        if let Some(text) = self.text.as_deref().filter(|t| !t.trim().is_empty()) {
            s.push_str(" \"");
            s.push_str(&text.replace('\n', " "));
            s.push('"');
        }
        if let Some(desc) = self
            .desc
            .as_deref()
            .filter(|d| !d.trim().is_empty() && Some(*d) != self.text.as_deref())
        {
            s.push_str(" desc=\"");
            s.push_str(&desc.replace('\n', " "));
            s.push('"');
        }
        if let Some(res_id) = &self.res_id {
            s.push_str(" #");
            s.push_str(res_id);
        }
        if !self.flags.is_empty() {
            s.push_str(" {");
            s.push_str(&self.flags.join(","));
            s.push('}');
        }
        s.push_str(&format!(" @{},{}", self.x, self.y));
        s
    }

    /// The line without the position.
    pub fn content(&self) -> String {
        let line = self.line("");
        match line.rfind(" @") {
            Some(i) => line[..i].to_string(),
            None => line,
        }
    }
}

/// A screen read with stable ids (`ids` parallel to `elements`).
#[derive(Debug, Clone)]
pub struct Frame {
    pub package_name: Option<String>,
    pub elements: Vec<UiElement>,
    pub ids: Vec<String>,
}

/// What changed between the read the model saw and the read after an action.
/// `removed` indexes into the old frame, the rest into the new one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenDiff {
    pub added: Vec<usize>,
    pub removed: Vec<usize>,
    pub changed: Vec<usize>,
    pub page_changed: bool,
}

impl ScreenDiff {
    /// More than this share of the elements came or went: a new page.
    pub const PAGE_SHARE: f64 = 0.5;

    pub fn empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }

    pub fn of(old: &Frame, new: &Frame) -> ScreenDiff {
        let old_contents: Vec<String> = old.elements.iter().map(|e| e.content()).collect();
        let new_contents: Vec<String> = new.elements.iter().map(|e| e.content()).collect();
        Self::of_parts(
            old.package_name.as_deref(),
            &old.ids,
            &old_contents,
            &old.elements.iter().map(|e| e.system).collect::<Vec<_>>(),
            new.package_name.as_deref(),
            &new.ids,
            &new_contents,
            &new.elements.iter().map(|e| e.system).collect::<Vec<_>>(),
        )
    }

    /// Batch-array form used by the JNI bridge: parallel ids, element
    /// contents (see [`UiElement::content`]) and system flags per frame,
    /// so one JNI crossing carries the whole diff.
    #[allow(clippy::too_many_arguments)]
    pub fn of_parts(
        old_package: Option<&str>,
        old_ids: &[String],
        old_contents: &[String],
        old_system: &[bool],
        new_package: Option<&str>,
        new_ids: &[String],
        new_contents: &[String],
        new_system: &[bool],
    ) -> ScreenDiff {
        let old_app: Vec<usize> = (0..old_ids.len()).filter(|&i| !old_system[i]).collect();
        let new_app: Vec<usize> = (0..new_ids.len()).filter(|&i| !new_system[i]).collect();
        // Kotlin associateBy keeps the last index for a duplicate id.
        let mut old_by_id: HashMap<&str, usize> = HashMap::new();
        for &i in &old_app {
            old_by_id.insert(old_ids[i].as_str(), i);
        }
        let new_id_set: HashSet<&str> = new_app.iter().map(|&i| new_ids[i].as_str()).collect();
        let added: Vec<usize> = new_app
            .iter()
            .copied()
            .filter(|&i| !old_by_id.contains_key(new_ids[i].as_str()))
            .collect();
        let removed: Vec<usize> = old_app
            .iter()
            .copied()
            .filter(|&i| !new_id_set.contains(old_ids[i].as_str()))
            .collect();
        let changed: Vec<usize> = new_app
            .iter()
            .copied()
            .filter(|&i| {
                old_by_id
                    .get(new_ids[i].as_str())
                    .is_some_and(|&j| old_contents[j] != new_contents[i])
            })
            .collect();
        let total = old_app.len().max(new_app.len()).max(1) as f64;
        let page = old_package != new_package
            || (added.len() + removed.len()) as f64 / (2.0 * total) > Self::PAGE_SHARE
            || (!old_app.is_empty()
                && removed.len() as f64 / old_app.len() as f64 > Self::PAGE_SHARE);
        ScreenDiff {
            added,
            removed,
            changed,
            page_changed: page,
        }
    }
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// "Too frequent / limit reached" messages that appeared after an action.
/// Only short texts that were not on screen before count.
pub struct LimitNotice;

impl LimitNotice {
    const WORDS: &[&str] = &[
        "过于频繁",
        "太频繁",
        "频繁了",
        "操作太快",
        "手速太快",
        "请求过多",
        "访问量过大",
        "限流",
        "次数已用完",
        "次数不足",
        "额度已用完",
        "今日已用完",
        "今日上限",
        "今天的次数",
        "稍后再试",
        "稍后重试",
        "请稍后再",
        "休息一下",
        "明天再来",
        "明日再试",
        "暂时无法操作",
        "暂时被限制",
        // English (compacted: no spaces, lower case).
        "toomanyrequests",
        "toomanyattempts",
        "toomany",
        "ratelimit",
        "slowdown",
        "limitreached",
        "reachedthelimit",
        "reachedyourlimit",
        "dailylimit",
        "limitexceeded",
        "tryagainlater",
        "tryagaintomorrow",
        "temporarilyblocked",
        "temporarilyrestricted",
        "doingthattoooften",
    ];
    const MAX_CHARS: usize = 120;

    pub fn find(before: Option<&Frame>, after: &Frame) -> Option<String> {
        let before_labels: Vec<Option<String>> = before
            .map(|f| {
                f.elements
                    .iter()
                    .map(|e| e.label().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let after_labels: Vec<Option<String>> = after
            .elements
            .iter()
            .map(|e| e.label().map(str::to_string))
            .collect();
        let after_editable: Vec<bool> = after.elements.iter().map(|e| e.editable).collect();
        let after_system: Vec<bool> = after.elements.iter().map(|e| e.system).collect();
        Self::find_labels(
            &before_labels,
            &after_labels,
            &after_editable,
            &after_system,
        )
    }

    /// Batch-array form used by the JNI bridge. Labels are the Kotlin
    /// `UiElement.label` values (already text-or-desc resolved).
    pub fn find_labels(
        before_labels: &[Option<String>],
        after_labels: &[Option<String>],
        after_editable: &[bool],
        after_system: &[bool],
    ) -> Option<String> {
        let earlier: HashSet<String> = before_labels
            .iter()
            .filter_map(|l| l.as_deref())
            .map(Self::compact)
            .collect();
        after_labels
            .iter()
            .enumerate()
            .filter(|(i, _)| !after_editable[*i] && !after_system[*i])
            .filter_map(|(_, l)| l.as_deref())
            .find(|t| {
                let c = Self::compact(t);
                utf16_len(&c) <= Self::MAX_CHARS
                    && !earlier.contains(&c)
                    && (Self::WORDS.iter().any(|w| c.contains(w)) || Self::reached(&c))
            })
            .map(|t| t.trim().to_string())
    }

    fn compact(t: &str) -> String {
        t.chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_lowercase()
    }

    /// Kotlin regex `(已达|达到|超过|超出)[^，,。.!！?？]{0,6}上限`.
    fn reached(c: &str) -> bool {
        const HEADS: [&str; 4] = ["已达", "达到", "超过", "超出"];
        const STOPS: [char; 8] = ['，', ',', '。', '.', '!', '！', '?', '？'];
        let chars: Vec<char> = c.chars().collect();
        for head in HEADS {
            let head_chars: Vec<char> = head.chars().collect();
            for start in 0..chars.len().saturating_sub(head_chars.len() - 1) {
                if chars[start..start + head_chars.len()] != head_chars[..] {
                    continue;
                }
                let rest = &chars[start + head_chars.len()..];
                for gap in 0..=6usize {
                    if rest.len() < gap + 2 {
                        break;
                    }
                    if rest[..gap].iter().any(|ch| STOPS.contains(ch)) {
                        break;
                    }
                    if rest[gap] == '上' && rest[gap + 1] == '限' {
                        return true;
                    }
                }
            }
        }
        false
    }
}

/// Taps that reach other people (send, post, follow, apply…): these are
/// paced. States and views are not, nor asking for a verification code.
pub struct OutwardAction;

impl OutwardAction {
    const WORDS: &[&str] = &[
        "发送",
        "提交",
        "发布",
        "发表",
        "评论",
        "打招呼",
        "投递",
        "关注",
        "回复",
        "立即沟通",
        "send",
        "submit",
        "post",
        "reply",
        "comment",
        "follow",
    ];
    const MAX_CHARS: usize = 10;

    pub fn matches(label: Option<&str>) -> bool {
        let Some(l) = label
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty() && utf16_len(s) <= Self::MAX_CHARS)
        else {
            return false;
        };
        // Kotlin regex `^(已|取消|查看)|验证码`.
        if l.starts_with('已')
            || l.starts_with("取消")
            || l.starts_with("查看")
            || l.contains("验证码")
        {
            return false;
        }
        Self::WORDS.iter().any(|w| {
            if w.as_bytes()[0] < 0x80 {
                l == *w || l.starts_with(&format!("{w} ")) || l.ends_with(&format!(" {w}"))
            } else {
                l.contains(w)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn el(text: &str, y: i32) -> UiElement {
        UiElement {
            cls: "TextView".into(),
            text: Some(text.into()),
            desc: None,
            res_id: None,
            x: 100,
            y,
            flags: vec![],
            editable: false,
            system: false,
        }
    }

    fn frame(pkg: &str, elements: Vec<UiElement>, ids: Vec<&str>) -> Frame {
        Frame {
            package_name: Some(pkg.into()),
            elements,
            ids: ids.into_iter().map(String::from).collect(),
        }
    }

    #[test]
    fn diff_lists_added_removed_and_changed() {
        let mut old_els: Vec<UiElement> =
            (1..=8).map(|i| el(&format!("item {i}"), i * 100)).collect();
        let mut wifi = el("Wi-Fi", 1000);
        wifi.cls = "Switch".into();
        wifi.flags = vec!["unchecked".into()];
        old_els.push(wifi);
        let old = frame(
            "app",
            old_els,
            vec!["e1", "e2", "e3", "e4", "e5", "e6", "e7", "e8", "e9"],
        );
        let mut new_els: Vec<UiElement> =
            (2..=8).map(|i| el(&format!("item {i}"), i * 100)).collect();
        let mut wifi2 = el("Wi-Fi", 1000);
        wifi2.cls = "Switch".into();
        wifi2.flags = vec!["checked".into()];
        new_els.push(wifi2);
        new_els.push(el("Saved", 1100));
        let new = frame(
            "app",
            new_els,
            vec!["e2", "e3", "e4", "e5", "e6", "e7", "e8", "e9", "e10"],
        );
        let d = ScreenDiff::of(&old, &new);
        assert!(!d.page_changed);
        assert_eq!(d.added, vec![8]);
        assert_eq!(d.removed, vec![0]);
        assert_eq!(d.changed, vec![7]);
        assert!(!d.empty());
    }

    #[test]
    fn mostly_new_elements_is_a_page_change() {
        let old = frame(
            "app",
            (1..=6).map(|i| el(&format!("a{i}"), i * 100)).collect(),
            vec!["e1", "e2", "e3", "e4", "e5", "e6"],
        );
        let new = frame(
            "app",
            (1..=6).map(|i| el(&format!("b{i}"), i * 100)).collect(),
            vec!["e7", "e8", "e9", "e10", "e11", "e12"],
        );
        assert!(ScreenDiff::of(&old, &new).page_changed);
        let other = Frame {
            package_name: Some("other".into()),
            ..new.clone()
        };
        assert!(ScreenDiff::of(&old, &other).page_changed);
    }

    #[test]
    fn diff_ignores_system_ui_and_drift() {
        let mut clock = el("12:00", 0);
        clock.system = true;
        let old = frame("app", vec![el("OK", 100), clock], vec!["e1", "e2"]);
        let mut clock2 = el("12:01", 0);
        clock2.system = true;
        let new = frame("app", vec![el("OK", 104), clock2], vec!["e1", "e2"]);
        let d = ScreenDiff::of(&old, &new);
        assert!(d.empty());
        assert!(!d.page_changed);
    }

    #[test]
    fn limit_notice_only_when_new_and_short() {
        let before = frame("app", vec![el("Send", 100)], vec!["e1"]);
        let after = |text: &str| {
            frame(
                "app",
                vec![el("Send", 100), el(text, 200)],
                vec!["e1", "e2"],
            )
        };
        assert_eq!(
            LimitNotice::find(Some(&before), &after("操作过于频繁，请稍后再试")).as_deref(),
            Some("操作过于频繁，请稍后再试")
        );
        assert_eq!(
            LimitNotice::find(Some(&before), &after("今日已达到沟通上限")).as_deref(),
            Some("今日已达到沟通上限")
        );
        assert_eq!(
            LimitNotice::find(Some(&before), &after("Too many requests")).as_deref(),
            Some("Too many requests")
        );
        let help = frame("app", vec![el("Limit reached", 100)], vec!["e1"]);
        assert_eq!(LimitNotice::find(Some(&help), &help), None);
        let long = format!("{}稍后再试", "x".repeat(130));
        assert_eq!(LimitNotice::find(Some(&before), &after(&long)), None);
        // Editable and system elements never count.
        let mut edit = el("操作过于频繁", 200);
        edit.editable = true;
        let f = frame("app", vec![edit], vec!["e1"]);
        assert_eq!(LimitNotice::find(None, &f), None);
    }

    #[test]
    fn outward_actions() {
        for label in [
            "发送",
            "立即投递",
            "发表评论",
            "Send",
            "post",
            "关注",
            "回复",
        ] {
            assert!(OutwardAction::matches(Some(label)), "{label}");
        }
        for label in [
            None,
            Some(""),
            Some("设置"),
            Some("Posts"),
            Some("Sender info"),
        ] {
            assert!(!OutwardAction::matches(label), "{label:?}");
        }
        assert!(!OutwardAction::matches(Some(
            "这是一段很长的说明文字里提到了发送"
        )));
        for label in [
            "已关注",
            "取消关注",
            "查看3条回复",
            "查看全部评论",
            "发送验证码",
            "获取验证码",
        ] {
            assert!(!OutwardAction::matches(Some(label)), "{label}");
        }
    }

    #[test]
    fn line_and_content_match_kotlin_format() {
        let mut e = el("OK", 900);
        e.cls = "Button".into();
        e.desc = Some("confirm".into());
        e.res_id = Some("btn_ok".into());
        e.flags = vec!["clickable".into()];
        assert_eq!(
            e.line("e3"),
            "[e3] Button \"OK\" desc=\"confirm\" #btn_ok {clickable} @100,900"
        );
        assert_eq!(
            e.content(),
            "[] Button \"OK\" desc=\"confirm\" #btn_ok {clickable}"
        );
    }

    #[test]
    fn batch_parts_match_frame_forms() {
        let old = frame(
            "app",
            vec![el("Send", 100), el("OK", 200)],
            vec!["e1", "e2"],
        );
        let new = frame(
            "app",
            vec![el("Send", 100), el("操作过于频繁", 200), el("Saved", 300)],
            vec!["e1", "e2", "e3"],
        );
        let contents = |f: &Frame| f.elements.iter().map(|e| e.content()).collect::<Vec<_>>();
        let systems = |f: &Frame| f.elements.iter().map(|e| e.system).collect::<Vec<_>>();
        assert_eq!(
            ScreenDiff::of(&old, &new),
            ScreenDiff::of_parts(
                Some("app"),
                &old.ids,
                &contents(&old),
                &systems(&old),
                Some("app"),
                &new.ids,
                &contents(&new),
                &systems(&new),
            )
        );
        let labels = |f: &Frame| {
            f.elements
                .iter()
                .map(|e| e.label().map(str::to_string))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            LimitNotice::find(Some(&old), &new),
            LimitNotice::find_labels(
                &labels(&old),
                &labels(&new),
                &new.elements.iter().map(|e| e.editable).collect::<Vec<_>>(),
                &systems(&new),
            )
        );
    }
}
