use crate::config::VoiceCommandRule;

/// High-level application category used to inject concise formatting hints
/// into the LLM cleanup prompt during dictation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppCategory {
    CodeTerminal,
    Chat,
    EmailPro,
    General,
}

impl AppCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CodeTerminal => "code_terminal",
            Self::Chat => "chat",
            Self::EmailPro => "email_pro",
            Self::General => "general",
        }
    }

    pub fn from_str_lossy(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "code_terminal" | "code" => Self::CodeTerminal,
            "chat" => Self::Chat,
            "email_pro" | "formal" | "email" => Self::EmailPro,
            _ => Self::General,
        }
    }
}

/// Maps a foreground executable basename (e.g., `Code.exe`, `Discord.exe`) to an `AppCategory`.
/// Matching is case-insensitive and never inspects window titles.
pub fn classify_process_name(process_name: &str) -> AppCategory {
    let normalized = process_name
        .trim()
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    match normalized.as_str() {
        "code.exe"
        | "cursor.exe"
        | "antigravity.exe"
        | "windowsterminal.exe"
        | "powershell.exe"
        | "pwsh.exe"
        | "cmd.exe"
        | "wt.exe"
        | "alacritty.exe"
        | "wezterm-gui.exe" => AppCategory::CodeTerminal,
        "discord.exe"
        | "slack.exe"
        | "whatsapp.exe"
        | "telegram.exe"
        | "teams.exe"
        | "ms-teams.exe" => AppCategory::Chat,
        "outlook.exe"
        | "olk.exe"
        | "thunderbird.exe"
        | "winword.exe"
        | "notion.exe" => AppCategory::EmailPro,
        _ => AppCategory::General,
    }
}

/// Classifies the active window with user-defined `custom_rules` taking precedence
/// over built-in executable and window-title heuristics.
pub fn classify_window_context_with_rules(
    process_name: &str,
    window_title: Option<&str>,
    custom_rules: &[crate::config::CustomAppRule],
) -> AppCategory {
    let normalized = process_name
        .trim()
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    if !normalized.is_empty() {
        for rule in custom_rules {
            let rule_proc = rule
                .process_name
                .trim()
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if !rule_proc.is_empty() && rule_proc == normalized {
                return AppCategory::from_str_lossy(&rule.category);
            }
        }
    }

    classify_window_context(process_name, window_title)
}

/// Classifies the active window using process basename first, then falling back
/// to RAM-only window-title heuristics for browser-hosted apps (Gmail, Google Docs,
/// LinkedIn, Notion, Slack, Discord, WhatsApp, etc.).
pub fn classify_window_context(process_name: &str, window_title: Option<&str>) -> AppCategory {
    let by_process = classify_process_name(process_name);
    if by_process != AppCategory::General {
        return by_process;
    }

    let Some(title) = window_title else {
        return AppCategory::General;
    };
    let lower = title.to_ascii_lowercase();
    if lower.contains("gmail")
        || lower.contains("google docs")
        || lower.contains("linkedin")
        || lower.contains("notion")
        || lower.contains("outlook")
    {
        AppCategory::EmailPro
    } else if lower.contains("slack")
        || lower.contains("discord")
        || lower.contains("whatsapp")
        || lower.contains("telegram")
    {
        AppCategory::Chat
    } else if lower.contains("visual studio code")
        || lower.contains("vs code")
        || lower.contains("antigravity")
    {
        AppCategory::CodeTerminal
    } else {
        AppCategory::General
    }
}

/// Returns a clean lowercase `.exe` basename when `app_name` is non-empty,
/// falling back to the trimmed `window_title` otherwise.
pub fn format_app_filter_hint(app_name: &str, window_title: &str) -> String {
    let trimmed_app = app_name.trim();
    if !trimmed_app.is_empty() {
        let base = trimmed_app
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(trimmed_app)
            .trim();
        if !base.is_empty() {
            return base.to_ascii_lowercase();
        }
    }
    window_title.trim().to_string()
}

/// Returns true when `app_name` (basename, case-insensitive) or `window_title` (substring,
/// case-insensitive) matches any non-empty entry in `preserve_raw_apps`.
pub fn should_preserve_raw(
    app_name: Option<&str>,
    window_title: Option<&str>,
    preserve_raw_apps: &[String],
) -> bool {
    if preserve_raw_apps.is_empty() {
        return false;
    }
    let norm_exe = app_name
        .map(|s| {
            s.trim()
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
        })
        .unwrap_or_default();
    let norm_title = window_title
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();

    preserve_raw_apps.iter().any(|entry| {
        let trimmed = entry.trim();
        if trimmed.is_empty() {
            return false;
        }
        let needle_exe = trimmed
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let needle_title = trimmed.to_ascii_lowercase();
        (!norm_exe.is_empty() && !needle_exe.is_empty() && norm_exe == needle_exe)
            || (!norm_title.is_empty() && norm_title.contains(&needle_title))
    })
}

/// Returns true when `app_name` (basename, case-insensitive) or `window_title` (substring,
/// case-insensitive) matches any non-empty entry in `scratchpad_apps`.
pub fn should_auto_scratchpad(
    app_name: Option<&str>,
    window_title: Option<&str>,
    scratchpad_apps: &[String],
) -> bool {
    should_preserve_raw(app_name, window_title, scratchpad_apps)
}

/// Returns true when `app_name` (basename, case-insensitive) or `window_title` (substring,
/// case-insensitive) matches any non-empty entry in `ignored_apps`.
pub fn should_ignore_app(
    app_name: Option<&str>,
    window_title: Option<&str>,
    ignored_apps: &[String],
) -> bool {
    should_preserve_raw(app_name, window_title, ignored_apps)
}

/// Uppercases the first alphabetic character of `text` when `enabled` is true.
/// Leaves empty, whitespace-only, non-alphabetic, already-capitalized, and disabled text unchanged.
pub fn apply_auto_capitalize_first(text: &str, enabled: bool) -> String {
    if !enabled || text.is_empty() {
        return text.to_string();
    }
    let Some((idx, ch)) = text.char_indices().find(|(_, c)| c.is_alphabetic()) else {
        return text.to_string();
    };
    if ch.is_uppercase() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + ch.len_utf8());
    out.push_str(&text[..idx]);
    for upper in ch.to_uppercase() {
        out.push(upper);
    }
    out.push_str(&text[idx + ch.len_utf8()..]);
    out
}

/// Replaces spoken formatting markers (case-insensitive, word-bounded) with literal
/// punctuation/newlines when `enabled` is true.
pub fn apply_voice_commands(text: &str, enabled: bool) -> String {
    if !enabled || text.is_empty() {
        return text.to_string();
    }
    const MARKERS: &[(&str, &str)] = &[
        ("new paragraph", "\n\n"),
        ("new line", "\n"),
        ("exclamation mark", "!"),
        ("question mark", "?"),
        ("open paren", "("),
        ("close paren", ")"),
        ("period", "."),
        ("colon", ":"),
    ];
    let bytes = text.as_bytes();
    let lower = text.to_ascii_lowercase();
    let lower_bytes = lower.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;

    while i < text.len() {
        let mut matched: Option<(&str, &str)> = None;
        let prev_ok = if i == 0 {
            true
        } else {
            text[..i]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphanumeric())
        };
        if prev_ok && i < lower_bytes.len() && lower_bytes[i].is_ascii_alphabetic() {
            for &(phrase, replacement) in MARKERS {
                let end = i + phrase.len();
                if end <= lower_bytes.len() && &lower_bytes[i..end] == phrase.as_bytes() {
                    let next_ok = if end == bytes.len() {
                        true
                    } else {
                        text[end..]
                            .chars()
                            .next()
                            .is_none_or(|c| !c.is_alphanumeric())
                    };
                    if next_ok {
                        matched = Some((phrase, replacement));
                        break;
                    }
                }
            }
        }
        if let Some((phrase, replacement)) = matched {
            let trims_before = matches!(replacement, "\n" | "\n\n" | "." | "!" | "?" | ":" | ")");
            if trims_before {
                while out.ends_with([' ', '\t']) {
                    out.pop();
                }
            }
            out.push_str(replacement);
            i += phrase.len();
            let trims_after = matches!(replacement, "\n" | "\n\n" | "(");
            if trims_after {
                while i < bytes.len() && matches!(bytes[i], b' ' | b'\t') {
                    i += 1;
                }
            }
        } else if let Some(ch) = text[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn match_phrase_ci(slice: &str, phrase: &str) -> Option<usize> {
    let mut s_chars = slice.char_indices();
    for pc in phrase.chars() {
        let (_, sc) = s_chars.next()?;
        if !sc.to_lowercase().eq(pc.to_lowercase()) {
            return None;
        }
    }
    Some(s_chars.next().map_or(slice.len(), |(idx, _)| idx))
}

/// Applies user-defined spoken phrase replacements (case-insensitive, word-bounded,
/// longest-phrase-first, skipping blank phrases) when `enabled` is true.
pub fn apply_custom_voice_commands(
    text: &str,
    rules: &[VoiceCommandRule],
    enabled: bool,
) -> String {
    if !enabled || text.is_empty() || rules.is_empty() {
        return text.to_string();
    }
    let mut active: Vec<(&str, &str)> = rules
        .iter()
        .map(|r| (r.phrase.trim(), r.replacement.as_str()))
        .filter(|(phrase, _)| !phrase.is_empty())
        .collect();
    if active.is_empty() {
        return text.to_string();
    }
    active.sort_by(|a, b| b.0.chars().count().cmp(&a.0.chars().count()));

    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    while i < text.len() {
        let prev_ok = i == 0
            || text[..i]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphanumeric());
        let mut matched: Option<(usize, &str)> = None;
        if prev_ok {
            let slice = &text[i..];
            for &(phrase, replacement) in &active {
                if let Some(len) = match_phrase_ci(slice, phrase) {
                    let end = i + len;
                    let next_ok = end == text.len()
                        || text[end..]
                            .chars()
                            .next()
                            .is_none_or(|c| !c.is_alphanumeric());
                    if next_ok {
                        matched = Some((len, replacement));
                        break;
                    }
                }
            }
        }
        if let Some((len, replacement)) = matched {
            let trims_before = matches!(
                replacement,
                "\n" | "\n\n" | "." | "!" | "?" | ":" | "," | ";" | ")"
            );
            if trims_before {
                while out.ends_with([' ', '\t']) {
                    out.pop();
                }
            }
            out.push_str(replacement);
            i += len;
            let trims_after = matches!(replacement, "\n" | "\n\n" | "(");
            if trims_after {
                while let Some(ch) = text[i..].chars().next() {
                    if ch == ' ' || ch == '\t' {
                        i += ch.len_utf8();
                    } else {
                        break;
                    }
                }
            }
        } else if let Some(ch) = text[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Appends a trailing `.` when `enabled` is true, `text` is non-empty, and it does not
/// already end with terminal/clause punctuation or a closing quote/paren.
pub fn apply_trailing_period(text: &str, enabled: bool) -> String {
    if !enabled {
        return text.to_string();
    }
    let trimmed = text.trim_end();
    if trimmed.is_empty() {
        return text.to_string();
    }
    if let Some(last) = trimmed.chars().last() {
        if matches!(
            last,
            '.' | '!' | '?' | ':' | ';' | ',' | '"' | '\'' | ')' | ']' | '}' | '”' | '’'
        ) {
            return text.to_string();
        }
    }
    format!("{trimmed}.")
}

/// Returns true when `app_name` matches any entry in `smart_apps` (case-insensitive basename).
pub fn is_app_in_smart_list(app_name: &str, smart_apps: &[String]) -> bool {
    let normalized = app_name
        .trim()
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    !normalized.is_empty()
        && smart_apps.iter().any(|entry| {
            let candidate = entry
                .trim()
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            !candidate.is_empty() && candidate == normalized
        })
}

fn is_code_like_leading_token(text: &str) -> bool {
    let first_token = text.split_whitespace().next().unwrap_or("");
    first_token.contains(':')
        || first_token.contains('/')
        || first_token.contains('\\')
        || first_token.contains('_')
        || first_token.contains('.')
        || first_token.starts_with('-')
        || first_token.starts_with('@')
        || first_token.starts_with('#')
        || first_token.starts_with('$')
        || first_token.chars().skip(1).any(|c| c.is_ascii_uppercase())
}

pub const DEFAULT_FILLER_WORDS: &[&str] = &["um", "uh", "umm", "uhh", "er", "ah"];

/// Strips standalone spoken filler words using the built-in default filler list.
pub fn strip_filler_words(text: &str, enabled: bool) -> String {
    strip_filler_words_with_list(text, enabled, &[])
}

/// Strips standalone spoken filler words (case-insensitive) using `custom_fillers`
/// when non-empty, or falling back to `DEFAULT_FILLER_WORDS` when empty.
/// Preserves legitimate substrings, URLs, CLI flags, and double-quoted strings.
pub fn strip_filler_words_with_list(
    text: &str,
    enabled: bool,
    custom_fillers: &[String],
) -> String {
    if !enabled || text.trim().is_empty() {
        return text.to_string();
    }

    let active_custom: Vec<String> = custom_fillers
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let is_filler_core = |word: &str| {
        let lower = word.to_ascii_lowercase();
        if active_custom.is_empty() {
            DEFAULT_FILLER_WORDS.contains(&lower.as_str())
        } else {
            active_custom.iter().any(|f| f == &lower)
        }
    };

    let mut out_lines: Vec<String> = Vec::new();
    let mut in_quotes = false;

    for line in text.split('\n') {
        let had_cr = line.ends_with('\r');
        let raw_line = line.trim_end_matches('\r');
        let mut kept: Vec<String> = Vec::new();

        for token in raw_line.split_whitespace() {
            let quote_count = token.chars().filter(|&c| c == '"').count();
            let started_in_quotes = in_quotes || token.starts_with('"');
            if quote_count % 2 == 1 {
                in_quotes = !in_quotes;
            }

            if started_in_quotes || token.contains("://") || token.starts_with('-') {
                kept.push(token.to_string());
                continue;
            }

            let lead_end = token
                .find(|c: char| !matches!(c, ',' | '.' | '!' | '?' | ';' | ':' | '(' | ')'))
                .unwrap_or(token.len());
            let rest = &token[lead_end..];
            let trail_start = rest
                .rfind(|c: char| !matches!(c, ',' | '.' | '!' | '?' | ';' | ':' | '(' | ')'))
                .map(|idx| idx + rest[idx..].chars().next().map_or(0, char::len_utf8))
                .unwrap_or(0);
            let core = &rest[..trail_start];
            let trailing = &rest[trail_start..];

            if !core.is_empty() && is_filler_core(core) {
                // Preserve terminal sentence punctuation if attached to a dropped trailing filler.
                let term_punct: String = trailing
                    .chars()
                    .filter(|c| matches!(c, '.' | '!' | '?'))
                    .collect();
                if !term_punct.is_empty() {
                    if let Some(prev) = kept.last_mut() {
                        let prev_trimmed = prev.trim_end_matches([',', ';', ':']);
                        if !prev_trimmed.ends_with(['.', '!', '?']) {
                            *prev = format!("{prev_trimmed}{term_punct}");
                        }
                    }
                }
                continue;
            }

            kept.push(token.to_string());
        }

        let mut joined = kept.join(" ");
        while joined.contains(",,") {
            joined = joined.replace(",,", ",");
        }
        joined = joined
            .replace(" ,", ",")
            .replace(" .", ".")
            .replace(" !", "!")
            .replace(" ?", "?")
            .replace(" ;", ";")
            .replace(" :", ":");
        let cleaned = joined
            .trim_start_matches(|c: char| matches!(c, ',' | ';' | ':' | ' '))
            .trim_end()
            .to_string();
        if had_cr {
            out_lines.push(format!("{cleaned}\r"));
        } else {
            out_lines.push(cleaned);
        }
    }

    out_lines.join("\n")
}

/// Normalizes edge/redundant whitespace and (for prose apps when enabled) capitalizes
/// the leading alphabetic word without mutating URLs, paths, flags, or code identifiers.
pub fn normalize_dictation_spacing(
    text: &str,
    smart_app_formatting: bool,
    is_terminal: bool,
) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let mut collapsed = String::with_capacity(trimmed.len());
    for (idx, line) in trimmed.split('\n').enumerate() {
        if idx > 0 {
            collapsed.push('\n');
        }
        let line_trimmed = line.trim_end_matches('\r').trim();
        let mut prev_space = false;
        for ch in line_trimmed.chars() {
            if ch == ' ' || ch == '\t' {
                if !prev_space {
                    collapsed.push(' ');
                    prev_space = true;
                }
            } else {
                collapsed.push(ch);
                prev_space = false;
            }
        }
    }

    if !smart_app_formatting || is_terminal {
        return collapsed;
    }

    if is_code_like_leading_token(&collapsed) {
        return collapsed;
    }

    let mut chars = collapsed.chars();
    let Some(first) = chars.next() else {
        return collapsed;
    };
    if first.is_lowercase() {
        let mut out = String::with_capacity(collapsed.len());
        out.extend(first.to_uppercase());
        out.push_str(chars.as_str());
        out
    } else {
        collapsed
    }
}

/// Prepends a single space for back-to-back prose dictations and capitalizes
/// the leading word when the previous pasted character ended a sentence (`.`, `!`, `?`).
/// Leaves terminals/code editors and empty/`None`/whitespace predecessors untouched.
pub fn apply_continuation_spacing(
    text: &str,
    prev_char: Option<char>,
    is_terminal: bool,
) -> String {
    if text.is_empty() || is_terminal {
        return text.to_string();
    }
    let Some(prev) = prev_char else {
        return text.to_string();
    };
    if prev.is_whitespace() {
        return text.to_string();
    }
    let body = text.trim_start();
    if body.is_empty() {
        return String::new();
    }
    let should_capitalize = matches!(prev, '.' | '!' | '?');
    let adjusted = if should_capitalize && !is_code_like_leading_token(body) {
        let mut chars = body.chars();
        match chars.next() {
            Some(first) if first.is_lowercase() => {
                let mut out = String::with_capacity(body.len());
                out.extend(first.to_uppercase());
                out.push_str(chars.as_str());
                out
            }
            _ => body.to_string(),
        }
    } else {
        body.to_string()
    };
    format!(" {adjusted}")
}

/// Applies lightweight deterministic formatting for the active foreground app.
/// Strips a single trailing period (preserving `...`) when `app_name` matches
/// any entry in `smart_apps` (case-insensitive executable basename match).
pub fn format_for_app_context_with_list(
    text: &str,
    app_name: &str,
    smart_apps: &[String],
) -> String {
    if is_app_in_smart_list(app_name, smart_apps) {
        let trimmed = text.trim_end();
        if trimmed.ends_with('.') && !trimmed.ends_with("..") {
            return trimmed[..trimmed.len() - 1].to_string();
        }
    }
    text.to_string()
}

/// Applies lightweight deterministic formatting for the active foreground app.
/// Strips a single trailing period (preserving `...`) for terminals and code editors.
pub fn format_for_app_context(text: &str, app_name: &str) -> String {
    if classify_process_name(app_name) == AppCategory::CodeTerminal {
        let trimmed = text.trim_end();
        if trimmed.ends_with('.') && !trimmed.ends_with("..") {
            return trimmed[..trimmed.len() - 1].to_string();
        }
    }
    text.to_string()
}

/// Returns a concise, single-line formatting hint for the given category,
/// or `None` for general/unknown apps so default behavior is unchanged.
pub fn formatting_hint_for_category(category: AppCategory) -> Option<&'static str> {
    match category {
        AppCategory::CodeTerminal => Some(
            "Target app context: code editor or terminal. Preserve technical casing, identifiers, flags, and acronyms; avoid unnecessary trailing periods on short commands.",
        ),
        AppCategory::Chat => Some(
            "Target app context: chat messaging app. Keep tone conversational with concise punctuation.",
        ),
        AppCategory::EmailPro => Some(
            "Target app context: email or formal document app. Use structured, polished sentences and natural paragraph formatting.",
        ),
        AppCategory::General => None,
    }
}

/// Detects the foreground window's executable basename (e.g., `Code.exe`) on Windows.
/// Does NOT read or return window titles.
#[cfg(windows)]
pub fn detect_foreground_process() -> Option<String> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::path::Path;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }

        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }

        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);

        if ok == 0 || len == 0 {
            return None;
        }

        let full_path = OsString::from_wide(&buf[..len as usize]);
        Path::new(&full_path)
            .file_name()
            .and_then(|name| name.to_str())
            .map(|s| s.to_string())
    }
}

#[cfg(not(windows))]
pub fn detect_foreground_process() -> Option<String> {
    None
}

/// Reads the foreground window title in memory on Windows strictly for local
/// `ProjectDictionary.window_title_match` selection. Never log or persist this value.
#[cfg(windows)]
pub fn detect_foreground_window_title() -> Option<String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW,
    };

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return None;
        }
        let mut buf = vec![0u16; (len as usize) + 1];
        let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if copied <= 0 {
            return None;
        }
        let title = String::from_utf16_lossy(&buf[..copied as usize]);
        let trimmed = title.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }
}

#[cfg(not(windows))]
pub fn detect_foreground_window_title() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_process_name_maps_known_and_unknown_apps() {
        assert_eq!(classify_process_name("Code.exe"), AppCategory::CodeTerminal);
        assert_eq!(
            classify_process_name(r"C:\Program Files\Cursor\Cursor.exe"),
            AppCategory::CodeTerminal
        );
        assert_eq!(
            classify_process_name("WindowsTerminal.exe"),
            AppCategory::CodeTerminal
        );
        assert_eq!(classify_process_name("powershell.exe"), AppCategory::CodeTerminal);
        assert_eq!(classify_process_name("cmd.exe"), AppCategory::CodeTerminal);

        assert_eq!(classify_process_name("Discord.exe"), AppCategory::Chat);
        assert_eq!(classify_process_name("Slack.exe"), AppCategory::Chat);
        assert_eq!(classify_process_name("WhatsApp.exe"), AppCategory::Chat);
        assert_eq!(classify_process_name("Telegram.exe"), AppCategory::Chat);

        assert_eq!(classify_process_name("OUTLOOK.EXE"), AppCategory::EmailPro);
        assert_eq!(classify_process_name("olk.exe"), AppCategory::EmailPro);
        assert_eq!(classify_process_name("thunderbird.exe"), AppCategory::EmailPro);

        assert_eq!(classify_process_name("notepad.exe"), AppCategory::General);
        assert_eq!(classify_process_name(""), AppCategory::General);
    }

    #[test]
    fn custom_app_rule_overrides_built_in_heuristics() {
        let rules = vec![
            crate::config::CustomAppRule {
                process_name: "NOTEPAD.EXE".to_string(),
                category: "code_terminal".to_string(),
            },
            crate::config::CustomAppRule {
                process_name: "obsidian.exe".to_string(),
                category: "email_pro".to_string(),
            },
        ];

        assert_eq!(
            classify_window_context_with_rules("notepad.exe", None, &rules),
            AppCategory::CodeTerminal
        );
        assert_eq!(
            classify_window_context_with_rules(r"C:\Apps\Obsidian.exe", None, &rules),
            AppCategory::EmailPro
        );
        // Unmatched process still falls back to built-in heuristics.
        assert_eq!(
            classify_window_context_with_rules("Discord.exe", None, &rules),
            AppCategory::Chat
        );
    }

    #[test]
    fn classify_window_context_handles_native_and_web_apps() {
        assert_eq!(
            classify_window_context("antigravity.exe", None),
            AppCategory::CodeTerminal
        );
        assert_eq!(
            classify_window_context("WINWORD.EXE", None),
            AppCategory::EmailPro
        );
        assert_eq!(
            classify_window_context("Notion.exe", None),
            AppCategory::EmailPro
        );
        assert_eq!(
            classify_window_context("chrome.exe", Some("Inbox - Gmail - Google Chrome")),
            AppCategory::EmailPro
        );
        assert_eq!(
            classify_window_context("msedge.exe", Some("Feed | LinkedIn")),
            AppCategory::EmailPro
        );
        assert_eq!(
            classify_window_context("chrome.exe", Some("Project Plan - Google Docs")),
            AppCategory::EmailPro
        );
        assert_eq!(
            classify_window_context("brave.exe", Some("#general - Slack")),
            AppCategory::Chat
        );
        assert_eq!(
            classify_window_context("chrome.exe", Some("New Tab")),
            AppCategory::General
        );
    }

    #[test]
    fn format_for_app_context_strips_period_in_terminals_only() {
        assert_eq!(
            format_for_app_context("git status -sb.", "WindowsTerminal.exe"),
            "git status -sb"
        );
        assert_eq!(
            format_for_app_context("cargo test.", "powershell.exe"),
            "cargo test"
        );
        assert_eq!(
            format_for_app_context("npm run dev.", "Code.exe"),
            "npm run dev"
        );
        assert_eq!(
            format_for_app_context("Wait...", "WindowsTerminal.exe"),
            "Wait..."
        );
        assert_eq!(
            format_for_app_context("Hello world.", "chrome.exe"),
            "Hello world."
        );
        assert_eq!(
            format_for_app_context("Hello world.", "WINWORD.EXE"),
            "Hello world."
        );
        let custom = vec!["warp.exe".to_string(), "Alacritty.exe".to_string()];
        assert_eq!(
            format_for_app_context_with_list("ls -la.", r"C:\Apps\WARP.EXE", &custom),
            "ls -la"
        );
        assert_eq!(
            format_for_app_context_with_list("Hello.", "Code.exe", &custom),
            "Hello."
        );
    }

    #[test]
    fn formatting_hint_matches_category() {
        assert!(formatting_hint_for_category(AppCategory::CodeTerminal)
            .unwrap()
            .contains("Preserve technical casing"));
        assert!(formatting_hint_for_category(AppCategory::Chat)
            .unwrap()
            .contains("conversational"));
        assert!(formatting_hint_for_category(AppCategory::EmailPro)
            .unwrap()
            .contains("polished sentences"));
        assert!(formatting_hint_for_category(AppCategory::General).is_none());
    }

    #[test]
    fn normalize_dictation_spacing_handles_whitespace_prose_terminal_and_empty() {
        assert_eq!(normalize_dictation_spacing("", true, false), "");
        assert_eq!(normalize_dictation_spacing("   \t  ", true, false), "");
        assert_eq!(
            normalize_dictation_spacing("  hello   world.  ", true, false),
            "Hello world."
        );
        assert_eq!(
            normalize_dictation_spacing("  git   status  ", true, true),
            "git status"
        );
        assert_eq!(
            normalize_dictation_spacing("  hello   world  ", false, false),
            "hello world"
        );
        assert_eq!(
            normalize_dictation_spacing("camelCase value", true, false),
            "camelCase value"
        );
        assert_eq!(
            normalize_dictation_spacing("https://example.com/path", true, false),
            "https://example.com/path"
        );
        assert_eq!(
            normalize_dictation_spacing("foo_bar baz", true, false),
            "foo_bar baz"
        );
        assert_eq!(
            normalize_dictation_spacing("  first   line \n  second  line  ", true, true),
            "first line\nsecond line"
        );
    }

    #[test]
    fn apply_continuation_spacing_handles_sentence_word_terminal_and_none() {
        assert_eq!(apply_continuation_spacing("hello", None, false), "hello");
        assert_eq!(
            apply_continuation_spacing("hello", Some(' '), false),
            "hello"
        );
        assert_eq!(
            apply_continuation_spacing("hello", Some('\n'), false),
            "hello"
        );
        assert_eq!(
            apply_continuation_spacing("next sentence", Some('.'), false),
            " Next sentence"
        );
        assert_eq!(
            apply_continuation_spacing("great news", Some('!'), false),
            " Great news"
        );
        assert_eq!(
            apply_continuation_spacing("yes please", Some('?'), false),
            " Yes please"
        );
        assert_eq!(
            apply_continuation_spacing("and more", Some(','), false),
            " and more"
        );
        assert_eq!(
            apply_continuation_spacing("world", Some('o'), false),
            " world"
        );
        assert_eq!(
            apply_continuation_spacing("camelCase", Some('.'), false),
            " camelCase"
        );
        assert_eq!(
            apply_continuation_spacing("git status", Some('.'), true),
            "git status"
        );
        assert_eq!(apply_continuation_spacing("", Some('.'), false), "");
    }

    #[test]
    fn strip_filler_words_cleans_fillers_and_preserves_legit_tokens() {
        assert_eq!(strip_filler_words("um hello world", false), "um hello world");
        assert_eq!(strip_filler_words("um, hello world", true), "hello world");
        assert_eq!(strip_filler_words("hello, um, world", true), "hello, world");
        assert_eq!(strip_filler_words("hello um world", true), "hello world");
        assert_eq!(strip_filler_words("I agree, uh.", true), "I agree.");
        assert_eq!(strip_filler_words("Well ah!", true), "Well!");
        assert_eq!(strip_filler_words("umm uhh er ah", true), "");
        assert_eq!(strip_filler_words("Uh... I think", true), "I think");
        // Legitimate words containing filler substrings stay untouched.
        assert_eq!(
            strip_filler_words("forum umbrella earth perhaps camera error", true),
            "forum umbrella earth perhaps camera error"
        );
        // URLs, CLI flags, and double-quoted strings stay untouched.
        assert_eq!(
            strip_filler_words("visit https://example.com/um --ah \"um yes\"", true),
            "visit https://example.com/um --ah \"um yes\""
        );
    }

    #[test]
    fn strip_filler_words_with_list_supports_custom_and_fallback() {
        // Empty custom list falls back to built-in defaults.
        assert_eq!(
            strip_filler_words_with_list("um hello uh world", true, &[]),
            "hello world"
        );

        let custom = vec!["Like".to_string(), "  actually ".to_string()];
        // Strips custom fillers case-insensitively with word-boundary safety.
        assert_eq!(
            strip_filler_words_with_list("I, like, actually dislike factually um this", true, &custom),
            "I, dislike factually um this"
        );
        // Disabled mode returns text untouched.
        assert_eq!(
            strip_filler_words_with_list("like actually", false, &custom),
            "like actually"
        );
    }

    #[test]
    fn should_preserve_raw_matches_exe_and_title_case_insensitively() {
        let empty: Vec<String> = Vec::new();
        assert!(!should_preserve_raw(Some("Code.exe"), Some("main.rs"), &empty));

        let rules = vec![
            "  ".to_string(),
            "WindowsTerminal.exe".to_string(),
            "Vim".to_string(),
        ];
        assert!(should_preserve_raw(
            Some(r"C:\Apps\windowsterminal.exe"),
            None,
            &rules
        ));
        assert!(should_preserve_raw(
            Some("alacritty.exe"),
            Some("nvim - config.toml"),
            &rules
        ));
        assert!(!should_preserve_raw(
            Some("Discord.exe"),
            Some("general chat"),
            &rules
        ));
        assert!(!should_preserve_raw(None, None, &rules));
    }

    #[test]
    fn should_auto_scratchpad_matches_exe_and_title_case_insensitively() {
        let empty: Vec<String> = Vec::new();
        assert!(!should_auto_scratchpad(Some("SumatraPDF.exe"), Some("spec.pdf"), &empty));

        let rules = vec!["SumatraPDF.exe".to_string(), "Netflix".to_string(), "  ".to_string()];
        assert!(should_auto_scratchpad(
            Some(r"C:\Tools\sumatrapdf.exe"),
            None,
            &rules
        ));
        assert!(should_auto_scratchpad(
            Some("chrome.exe"),
            Some("Watch Netflix - Episode 1"),
            &rules
        ));
        assert!(!should_auto_scratchpad(
            Some("Notepad.exe"),
            Some("notes.txt"),
            &rules
        ));
        assert!(!should_auto_scratchpad(None, None, &rules));
    }

    #[test]
    fn should_ignore_app_matches_exe_and_title_case_insensitively() {
        let empty: Vec<String> = Vec::new();
        assert!(!should_ignore_app(Some("mstsc.exe"), Some("Remote Desktop"), &empty));

        let rules = vec!["mstsc.exe".to_string(), "VMware".to_string(), " ".to_string()];
        assert!(should_ignore_app(
            Some(r"C:\Windows\System32\MSTSC.EXE"),
            None,
            &rules
        ));
        assert!(should_ignore_app(
            Some("player.exe"),
            Some("Ubuntu - VMware Workstation"),
            &rules
        ));
        assert!(!should_ignore_app(
            Some("Code.exe"),
            Some("Flowing_Pen"),
            &rules
        ));
        assert!(!should_ignore_app(None, None, &rules));
    }

    #[test]
    fn format_app_filter_hint_handles_paths_basenames_and_fallback() {
        assert_eq!(format_app_filter_hint("", ""), "");
        assert_eq!(format_app_filter_hint("   ", "   "), "");
        assert_eq!(
            format_app_filter_hint(r"C:\Program Files\App\Code.EXE", "main.rs"),
            "code.exe"
        );
        assert_eq!(
            format_app_filter_hint("/usr/bin/Alacritty", "shell"),
            "alacritty"
        );
        assert_eq!(
            format_app_filter_hint("WindowsTerminal.exe", "PowerShell"),
            "windowsterminal.exe"
        );
        assert_eq!(
            format_app_filter_hint("", "  Watch Netflix  "),
            "Watch Netflix"
        );
    }

    #[test]
    fn apply_trailing_period_respects_flag_and_punctuation() {
        assert_eq!(apply_trailing_period("hello world", false), "hello world");
        assert_eq!(apply_trailing_period("", true), "");
        assert_eq!(apply_trailing_period("   ", true), "   ");
        assert_eq!(apply_trailing_period("hello world", true), "hello world.");
        assert_eq!(apply_trailing_period("hello world  ", true), "hello world.");
        assert_eq!(apply_trailing_period("Already done.", true), "Already done.");
        assert_eq!(apply_trailing_period("Ready!", true), "Ready!");
        assert_eq!(apply_trailing_period("Really?", true), "Really?");
        assert_eq!(apply_trailing_period("Note:", true), "Note:");
        assert_eq!(apply_trailing_period("Item;", true), "Item;");
        assert_eq!(apply_trailing_period("Wait,", true), "Wait,");
        assert_eq!(apply_trailing_period("(note)", true), "(note)");
        assert_eq!(apply_trailing_period("said \"hi\"", true), "said \"hi\"");
    }

    #[test]
    fn apply_auto_capitalize_first_handles_flag_and_unicode() {
        assert_eq!(apply_auto_capitalize_first("hello", false), "hello");
        assert_eq!(apply_auto_capitalize_first("", true), "");
        assert_eq!(apply_auto_capitalize_first("   ", true), "   ");
        assert_eq!(apply_auto_capitalize_first("1234 !", true), "1234 !");
        assert_eq!(apply_auto_capitalize_first("Already ok", true), "Already ok");
        assert_eq!(apply_auto_capitalize_first("hello world", true), "Hello world");
        assert_eq!(apply_auto_capitalize_first("  leading", true), "  Leading");
        assert_eq!(apply_auto_capitalize_first("éclair time", true), "Éclair time");
        assert_eq!(apply_auto_capitalize_first("über cool", true), "Über cool");
    }

    #[test]
    fn apply_voice_commands_transforms_markers_when_enabled() {
        assert_eq!(
            apply_voice_commands("hello new line world", false),
            "hello new line world"
        );
        assert_eq!(
            apply_voice_commands("hello new line world", true),
            "hello\nworld"
        );
        assert_eq!(
            apply_voice_commands("first new paragraph second", true),
            "first\n\nsecond"
        );
        assert_eq!(
            apply_voice_commands(
                "Note colon check open paren foo close paren Period Ready Question Mark Wait Exclamation Mark",
                true
            ),
            "Note: check (foo). Ready? Wait!"
        );
        // Word boundaries prevent mangling normal prose.
        assert_eq!(
            apply_voice_commands("we check periodically", true),
            "we check periodically"
        );
    }

    #[test]
    fn apply_custom_voice_commands_replaces_user_rules() {
        let rules = vec![
            VoiceCommandRule {
                phrase: "   ".to_string(),
                replacement: "IGNORED".to_string(),
            },
            VoiceCommandRule {
                phrase: "new task".to_string(),
                replacement: "[ ]".to_string(),
            },
            VoiceCommandRule {
                phrase: "new task urgent".to_string(),
                replacement: "[!]".to_string(),
            },
            VoiceCommandRule {
                phrase: "arrow sign".to_string(),
                replacement: "=>".to_string(),
            },
            VoiceCommandRule {
                phrase: "ellipses".to_string(),
                replacement: ".".to_string(),
            },
        ];
        // Disabled leaves text untouched.
        assert_eq!(
            apply_custom_voice_commands("New Task Urgent arrow sign ok", &rules, false),
            "New Task Urgent arrow sign ok"
        );
        // Longest-phrase-first, case-insensitive, skips blank rules.
        assert_eq!(
            apply_custom_voice_commands(
                "New Task Urgent fix bug new task write docs arrow sign done ellipses",
                &rules,
                true
            ),
            "[!] fix bug [ ] write docs => done."
        );
        // Word boundaries prevent partial word replacements.
        assert_eq!(
            apply_custom_voice_commands("renew tasking", &rules, true),
            "renew tasking"
        );
    }
}
