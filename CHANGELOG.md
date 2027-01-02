# Changelog

## Flowing Pen v3.61.0

Empty-state & input guidance accessibility release (M206.1): **Accessible Empty-State & Zero-Match Status Regions**, **Add-Rule `aria-describedby` Wiring**, and **No-Match Filter Recovery Button**.

### What's New
- **Accessible Empty-State & Zero-Match Status Regions:** Added `role="status"` and `aria-live="polite"` to both the zero-rules prompt and zero-filter-match container.
- **Add-Rule `aria-describedby` Wiring:** Added `#custom-rule-add-hint` (`Enter to add · Ctrl+Shift+F to filter · Ctrl+Shift+P to test pipeline · Escape to clear draft`) and wired it to `cmdPhraseInputRef` and the replacement input via `aria-describedby`.
- **No-Match Filter Recovery Button:** Aligned **`Reset filter`** with contextual `aria-label`, `title` noting `Ctrl+Shift+Backspace`, and consistent `focus-visible:ring-1 focus-visible:ring-sky-400/80` focus ring styling.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.60.0

Row action ergonomics & focus accessibility release (M204.1): **Row Action `aria-label`s & Tooltips**, **Keyboard `focus-visible` Clarity**, and **Inline Edit Input Labels**.

### What's New
- **Row Action `aria-label`s & Tooltips:** Contextual labels referencing `rule.phrase` and hover hints preserved across **`Copy`**, **`Copy pair`**, **`Clone`**, and **`Remove`**.
- **Keyboard `focus-visible` Clarity:** Added consistent `focus-visible:ring-1 focus-visible:ring-sky-400/80` focus rings across all 8 non-editing rule row action buttons (`↑`, `↓`, `Test`, `Copy`, `Copy pair`, `Clone`, `Edit`, `Remove`).
- **Inline Edit Input Labels:** Updated inline edit phrase and replacement inputs with contextual `aria-label`s referencing `rule.phrase` and `title` hints (`Enter` to save · `Esc` to cancel).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.59.0

Rule row accessibility & conflict readability release (M202.1): **Rule Row Action `aria-label`s & Tooltips**, **Shadowed / Conflict Status Region**, and **Rule Count Badge Tooltip**.

### What's New
- **Rule Row Action `aria-label`s & Tooltips:** Added contextual `aria-label`s referencing `rule.phrase` and concise `title` tooltips on **`Copy`**, **`Copy pair`**, and **`Clone`**, and updated **`Remove`**'s tooltip (`"Remove rule (undo available)"`) while keeping its `aria-label` aligned with the visible button label.
- **Shadowed / Conflict Status Region:** Added `role="status"` and `aria-live="polite"` to the custom rules count/overlap summary badge.
- **Rule Count Badge Tooltip:** Added dynamic `title` summarizing total custom rules and overlapping built-in count when greater than `0`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.58.0

Accessibility & documentation sync release (M200.1): **Add-Rule Replacement Input Accessibility**, **Pipeline Output Live Region**, and **README Keyboard Shortcuts Sync**.

### What's New
- **Add-Rule Replacement Input Accessibility:** Updated `aria-label` to `"Spoken replacement text"` and added `aria-keyshortcuts="Control+Shift+F Control+Shift+P Escape"`.
- **Pipeline Output Live Region:** Added `aria-live="polite"` to the Test Rule Pipeline transformed output preview (`<pre>`).
- **README Keyboard Shortcuts Sync:** Added `### Custom Voice Rules Keyboard Shortcuts` documenting `Ctrl+Shift+A/F/P/I/S/X/Backspace` and `Escape` (plus `Cmd` equivalents and exact scopes).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.57.0

Validation & output accessibility release (M198.1): **Add-Rule Validation Alert Region**, **Clear-Filter Button `aria-label` & Tooltip**, and **Pipeline Output Readout Labels**.

### What's New
- **Add-Rule Validation Alert Region:** Added `aria-live="polite"` alongside `role="alert"` on the add-rule validation error (`cmdDupError`) element.
- **Clear-Filter Button `aria-label` & Tooltip:** Set `aria-label="Clear rule filter and show all rules"` and `title="Clear filter and reset shadowed toggle (Ctrl+Shift+Backspace)"` on both **`× Reset`** and empty-filter **`Reset filter`**.
- **Pipeline Output Readout Labels:** Added `aria-label="Pipeline transformed output preview"` and `title="Live output after applying custom voice rules (Ctrl+Shift+S to swap with input)"` on the Test Rule Pipeline `<pre>` output preview.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.56.0

Live-region & filter accessibility release (M196.1): **Shadowed-Only Filter Toggle `aria-label` & Tooltip**, **Pipeline Action Live Region**, and **Filter Match Count Announcer**.

### What's New
- **Shadowed-Only Filter Toggle `aria-label` & Tooltip:** Added a state-aware `aria-label` (`overlapping built-in commands`) alongside the hover tooltip on the `showShadowedOnly` toggle.
- **Pipeline Action Live Region:** Added an `sr-only` `role="status"` / `aria-live="polite"` announcer (`announcePipelineStatus`) for `Copy`, `Swap`, and `Clear`, plus `aria-live="polite"` on existing `role="status"` pills (`Saved ✓`, unsaved banner, `Rules applied` / `No change`).
- **Filter Match Count Announcer:** Added `role="status"` and `aria-live="polite"` to the filtered rule count readout (`visibleCmds.length` of `allCmds.length`).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.55.0

Test Rule Pipeline accessibility & discoverability release (M194.1): **Pipeline Button `aria-label`s**, **Pipeline Shortcut Tooltips**, and **`polishPreviewInputRef` Hint**.

### What's New
- **Pipeline Button `aria-label`s:** Added contextual `aria-label` attributes on **`Copy input`** (`Copy pipeline test input`), **`⇅ Swap`** (`Swap pipeline test input and output`), and **`Clear`** (`Clear pipeline test input`).
- **Pipeline Shortcut Tooltips:** Aligned concise `title` hints on **`Copy input`** (`Ctrl+Shift+I`), **`⇅ Swap`** (`Ctrl+Shift+S`), and **`Clear`** (`Ctrl+Shift+X`).
- **`polishPreviewInputRef` Hint:** Added a concise `title` hint explaining the test-and-jump loop (`Ctrl+Shift+F`, `Ctrl+Shift+A`, `Ctrl+Shift+X`).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.54.0

Custom voice rule accessibility & discoverability polish release (M192.1): **`aria-keyshortcuts` Metadata**, **Contextual Inline Edit `aria-label`s**, and **Empty-State Prompt**.

### What's New
- **`aria-keyshortcuts` Metadata:** Added standard `aria-keyshortcuts` hints to `cmdPhraseInputRef`, `cmdFilterInputRef`, and `polishPreviewInputRef`.
- **Contextual Inline Edit `aria-label`s:** Added `aria-label`s referencing `rule.phrase` on **`Revert`**, **`Test`**, **`Save`**, and **`Cancel`**.
- **Empty-State Prompt:** Added `No custom rules yet — add a spoken phrase above and press Enter.` with tooltip when `allCmds.length === 0`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.53.0

Custom voice rule keyboard loop parity release (M190.1): **`cmdPhraseInputRef` Shortcut Parity**, **Inline Edit `Ctrl+Shift+A` / `Cmd+Shift+A`**, and **Add-Form `Escape` Clear**.

### What's New
- **`cmdPhraseInputRef` Shortcut Parity:** Wired `Ctrl+Shift+F` / `Cmd+Shift+F` → `focusRuleFilter()` (when rules exist) and `Ctrl+Shift+P` / `Cmd+Shift+P` → `focusPipelineInput()` directly on the add-rule inputs to match the `v3.52.0` tooltip.
- **Inline Edit `Ctrl+Shift+A` / `Cmd+Shift+A`:** Wired `focusNewRuleInput()` on both **`Edit spoken phrase`** and **`Edit spoken replacement`** inputs.
- **Add-Form `Escape` Clear:** Plain `Escape` clears draft phrase/replacement and add-rule errors via `clearAddCustomVoiceCommandInputs()` while keeping focus on `cmdPhraseInputRef`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.52.0

Custom voice rule add-form & accessibility polish release (M188.1): **Extracted `focusNewRuleInput()` + `Ctrl+Shift+A` / `Cmd+Shift+A` Shortcut**, **Add-Rule Shortcut Tooltips**, and **Contextual Rule Row `aria-label`s**.

### What's New
- **Extracted `focusNewRuleInput()` + `Ctrl+Shift+A` / `Cmd+Shift+A` Shortcut:** Smooth-scrolls, focuses, and selects `cmdPhraseInputRef` (guarding `!input || input.disabled`) from `cmdFilterInputRef` and `polishPreviewInputRef`.
- **Add-Rule Shortcut Tooltips:** Concise `title` hints on `cmdPhraseInputRef`, the add-rule replacement input, and the **`Add`** button.
- **Contextual Rule Row `aria-label`s:** Screen-reader-friendly `aria-label`s referencing `rule.phrase` on each visible row's **`Test`**, **`Edit`**, and **`Remove`** buttons.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.51.0

Custom voice rule filter & row polish release (M186.1): **Extracted `resetRuleFilters()` + `Ctrl+Shift+Backspace` / `Cmd+Shift+Backspace` Shortcut**, **Rule Row Action Tooltips**, and **Empty-Filter Recovery**.

### What's New
- **Extracted `resetRuleFilters()` + `Ctrl+Shift+Backspace` / `Cmd+Shift+Backspace` Shortcut:** Clears `cmdFilter`, resets `showShadowedOnly`, and refocuses `cmdFilterInputRef` via `window.requestAnimationFrame` (reused on **`× Reset`** and bound to `(e.ctrlKey || e.metaKey) && e.shiftKey && e.key === "Backspace"` when `isFiltered`).
- **Rule Row Action Tooltips:** Concise `title` hints on each visible rule row's **`Test`** (`Test phrase in pipeline`), **`Edit`** (`Edit rule inline`), and **`Remove`** (`Remove rule`) buttons.
- **Empty-Filter Recovery:** Wired the empty-filter **`Reset filter`** button (`allCmds.length > 0 && visibleCmds.length === 0`) directly to `resetRuleFilters()`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.50.0

Custom voice rule filter & pipeline loop release (M184.1): **Filter `Enter` Jump**, **Extracted `focusPipelineInput()` + `Ctrl+Shift+P` / `Cmd+Shift+P`**, and **Filter Shortcut Tooltips**.

### What's New
- **Filter `Enter` Jump:** Pressing plain `Enter` in `cmdFilterInputRef` (no modifiers, `visibleCmds.length > 0`) focuses the first visible rule's **`Edit`** button (`button[data-rule-edit-btn="true"]`, skipping any row currently in inline edit mode).
- **Extracted `focusPipelineInput()` + `Ctrl+Shift+P` / `Cmd+Shift+P`:** Smooth-scrolls, focuses, and selects `polishPreviewInputRef` from `cmdFilterInputRef` and both inline edit inputs (`Edit spoken phrase` and `Edit spoken replacement`).
- **Filter Shortcut Tooltips:** Concise `title` hints on `cmdFilterInputRef` (`Enter to edit first match · Esc to clear · Ctrl+Shift+P / Cmd+Shift+P to test pipeline`) and **`× Reset`** (`Clear filter and show all rules`).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.49.0

Custom voice rule filter & inline edit polish release (M182.1): **Filtered-Count Pill (`X of Y rule(s)`)**, **Extracted `focusRuleFilter()` + `Ctrl+Shift+F` / `Cmd+Shift+F` Shortcut**, and **Inline Edit Shortcut Tooltips**.

### What's New
- **Filtered-Count Pill (`X of Y rule(s)`):** Upgraded the filtered-count readout beside **`× Reset`** (when `isFiltered` is active) to a muted monospace pill showing `X of Y rule(s)`.
- **Extracted `focusRuleFilter()` + `Ctrl+Shift+F` / `Cmd+Shift+F` Shortcut:** Smooth-scrolls, focuses, and selects `cmdFilterInputRef` from `polishPreviewInputRef` and both inline edit inputs (`Edit spoken phrase` and `Edit spoken replacement`) when rules exist.
- **Inline Edit Shortcut Tooltips:** Concise `title` hints on **`Save`** (`Save rule (Enter)`), **`Cancel`** (`Cancel editing (Esc)`), **`Revert`** (`Revert changes (Ctrl+Shift+R / Cmd+Shift+R)`), and **`Test`** (`Test phrase in pipeline (Ctrl+Shift+T / Cmd+Shift+T)`).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.48.0

`Test Rule Pipeline` & inline edit polish release (M180.1): **Extracted `clearPreview()` + `Ctrl+Shift+X` / `Cmd+Shift+X` Shortcut**, **Inline Edit `Cancel` / `Escape` Focus Recovery**, and **Shortcut Tooltips**.

### What's New
- **Extracted `clearPreview()` + `Ctrl+Shift+X` / `Cmd+Shift+X` Shortcut:** Clears `polishPreviewInput`, `polishPreviewOutput`, and `copiedPreview` and refocuses `polishPreviewInputRef` (reused on `Escape` and **`Clear`**, which is now enabled whenever input or output is non-empty).
- **Inline Edit `Cancel` / `Escape` Focus Recovery:** Returns focus to the rule row's **`Edit`** button (`data-rule-edit-btn="true"`) via `window.requestAnimationFrame` when cancelling via **`Cancel`** or `Escape`, without affecting unrelated callers (`revertVoiceCommandChanges`, `sortCustomVoiceCommandsAZ`, or **`Remove`**).
- **Shortcut Tooltips:** Concise `title` hints on **`Use as rule`** (`Ctrl+Enter / Cmd+Enter`), **`⇅ Swap`** (`Ctrl+Shift+S / Cmd+Shift+S`), **`Copy input`** (`Ctrl+Shift+I / Cmd+Shift+I`), **`Copy output`** (`Ctrl+Shift+C / Cmd+Shift+C`), and **`Clear`** (`Esc or Ctrl+Shift+X / Cmd+Shift+X`).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.47.0

`Test Rule Pipeline` & inline edit ergonomics release (M178.1): **Extracted `swapPreviewInputOutput()` + `Ctrl+Shift+S` / `Cmd+Shift+S` Shortcut**, **Inline Edit `Ctrl+Shift+R` / `Cmd+Shift+R` Shortcut**, and **Diff Delta Indicator**.

### What's New
- **Extracted `swapPreviewInputOutput()` + `Ctrl+Shift+S` / `Cmd+Shift+S` Shortcut:** Swaps `Test Rule Pipeline` input and output straight from `polishPreviewInputRef` (guarded by non-empty trimmed input, non-empty output, and `trimmedIn !== polishPreviewOutput`).
- **Inline Edit `Ctrl+Shift+R` / `Cmd+Shift+R` Shortcut:** Reuses `revertEditCustomVoiceCommandInputs()` on both `Edit spoken phrase` and `Edit spoken replacement` inputs when edited values differ from the saved rule, clearing `editCmdError` without exiting edit mode.
- **Diff Delta Indicator:** Output counter now shows `N word(s) · M char(s) · <delta>` (`unchanged`, signed word delta when non-zero, or signed char delta otherwise).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.46.0

`Test Rule Pipeline` & inline edit keyboard release (M176.1): **Extracted `copyPreviewInput()` + `Ctrl+Shift+I` / `Cmd+Shift+I` Shortcut**, **Pipeline Word + Char Counts**, and **Extracted `testEditingCustomVoiceCommand()` + `Ctrl+Shift+T` / `Cmd+Shift+T`**.

### What's New
- **Extracted `copyPreviewInput()` + `Ctrl+Shift+I` / `Cmd+Shift+I` Shortcut:** Copies `Test Rule Pipeline` input straight from `polishPreviewInputRef` (guarded by `polishPreviewInput.length > 0 && tauriAvailable`, triggering the 1600ms `Copied ✓` state).
- **Pipeline Word + Char Counts:** Both muted monospace input and output counters now show `N word(s) · M char(s)` (whitespace-separated non-empty tokens).
- **Extracted `testEditingCustomVoiceCommand()` + `Ctrl+Shift+T` / `Cmd+Shift+T`:** Triggers inline edit **`Test`** straight from both `Edit spoken phrase` and `Edit spoken replacement` inputs (guarded by `editCmdPhrase.trim().length > 0`).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.45.0

`Test Rule Pipeline` & keyboard focus release (M174.1): **Extracted `copyPreviewOutput()` + `Ctrl+Shift+C` / `Cmd+Shift+C` Shortcut**, **Output Character Count**, and **Delete Focus Recovery**.

### What's New
- **Extracted `copyPreviewOutput()` + `Ctrl+Shift+C` / `Cmd+Shift+C` Shortcut:** Copies `Test Rule Pipeline` output straight from `polishPreviewInputRef` (guarded by `polishPreviewOutput.length > 0 && tauriAvailable`, triggering the 1600ms `Copied ✓` state).
- **Output Character Count:** Quiet muted monospace `1 char` / `N chars` counter beside **`Copy output`** whenever `polishPreviewOutput.length > 0`, mirroring the input character counter.
- **Delete Focus Recovery:** Keeps keyboard focus alive on `cmdFilterInputRef` (if filtered matches remain) or `cmdPhraseInputRef` (if empty or unfiltered) via `window.requestAnimationFrame` after removing a rule.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.44.0

`Test Rule Pipeline` & filter recovery release (M172.1): **Extracted `usePreviewAsCustomVoiceCommand()` + `Ctrl+Enter` / `Cmd+Enter` Shortcut**, **Preview Character Count**, and **Verified `Reset filter` Recovery**.

### What's New
- **Extracted `usePreviewAsCustomVoiceCommand()` + `Ctrl+Enter` / `Cmd+Enter` Shortcut:** Moves the duplicate-aware **`Use as rule`** logic into a shared helper (guarding non-empty `phrase`, non-empty `polishPreviewOutput`, and `phrase !== polishPreviewOutput`) and triggers it via `(e.ctrlKey || e.metaKey) && e.key === "Enter"` straight from `polishPreviewInputRef`.
- **Preview Character Count:** Quiet muted monospace `1 char` / `N chars` counter beside the `Test Rule Pipeline` rule-count pill whenever `polishPreviewInput.length > 0`.
- **Confirmed `Reset filter` Recovery:** Already wired in the empty filtered state (`allCmds.length > 0 && visibleCmds.length === 0`) to clear `cmdFilter` and `showShadowedOnly` and refocus `cmdFilterInputRef`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.43.0

`Test Rule Pipeline` ergonomics release (M170.1): **`⇅ Swap`**, **Active-Rules Count Badge**, and **Complete Scoped `Escape` Clear**.

### What's New
- **`⇅ Swap` in `Test Rule Pipeline`:** Added beside **`Use as rule`** / **`Copy output`** (visible when `polishPreviewInput.trim().length > 0 && polishPreviewOutput.length > 0 && polishPreviewInput.trim() !== polishPreviewOutput`). Moves `polishPreviewOutput` into `polishPreviewInput`, clears `copiedPreview`, and refocuses `polishPreviewInputRef` for one-click chained/round-trip rule testing.
- **Active-Rules Count Badge:** Subtle muted monospace pill beside the `Test Rule Pipeline` label showing `draft.custom_voice_commands?.length ?? 0` (`0 rules` / `1 rule` / `N rules`).
- **Complete Scoped `Escape` Clear:** Added `setPolishPreviewOutput("")` alongside `setPolishPreviewInput("")` and `setCopiedPreview(false)` on `polishPreviewInputRef` (`e.preventDefault()`, `e.stopPropagation()`), leaving outer `Escape` handlers untouched.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.42.0

Custom rule testing & conflict-prevention release (M168.1): **Duplicate-Aware `Use as rule`**, **Inline Edit `Test` Button**, and **Verified Shadowed-Count Toggle Badge**.

### What's New
- **Duplicate-Aware `Use as rule`:** Checks `draft.custom_voice_commands` (trimmed, case-insensitive) and jumps straight to editing the matching rule (clearing `cmdFilter` and `showShadowedOnly` and smooth-scrolling `id="custom-voice-rule-<idx>"`) instead of triggering the duplicate guard.
- **Inline Edit `Test` Button:** Compact **`Test`** button right before **`Save`** (`disabled={!editCmdPhrase.trim()}`) loads `editCmdPhrase.trim()` into `Test Rule Pipeline`, clears `copiedPreview`, and smooth-scrolls/focuses `polishPreviewInputRef`.
- **Confirmed Shadowed-Count Toggle Badge:** Live `N overlaps/overlap built-in` badge on the shadow-filter toggle (`aria-pressed={shadowActive}`), echoed in the rule health pill (`N rules · X overlap built-in`).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.41.0

Custom rule navigation & pipeline release (M166.1): **Inline Edit `Jump to match`**, **`Use as rule` in `Test Rule Pipeline`**, and **Verified Scoped `Escape` on Filter Input**.

### What's New
- **Inline Edit `Jump to match`:** Resolves `editDuplicateIndex` (trimmed, case-insensitive match excluding `editingCmdIdx`), clears active `cmdFilter` and `showShadowedOnly`, opens inline edit on the conflicting rule, and smooth-scrolls it into view (`id="custom-voice-rule-<idx>"`).
- **`Use as rule` in `Test Rule Pipeline`:** Loads tested input (`polishPreviewInput.trim()`) and output (`polishPreviewOutput`) straight into the add-rule form (`cmdPhrase` / `cmdReplacement`), clears `cmdDupError`, and smooth-scrolls/focuses `cmdPhraseInputRef` (rendered when both are non-empty and differ).
- **Confirmed Scoped `Escape` on Filter Input:** Already wired on `cmdFilterInputRef` (`e.preventDefault()`, `e.stopPropagation()`) to clear `cmdFilter` and `showShadowedOnly` cleanly without triggering outer `Escape` handlers.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.40.0

Custom rule discoverability & pipeline release (M164.1): **`Jump to match` on Live Duplicate Warning**, **Inline Edit Keycap Hint Strip**, and **Verified `Clear` in `Test Rule Pipeline`**.

### What's New
- **`Jump to match` on Live Duplicate Warning:** Resolves `addDuplicateIndex` (trimmed, case-insensitive match), clears active `cmdFilter` and `showShadowedOnly`, opens inline edit on the conflicting rule, and smooth-scrolls it into view (`id="custom-voice-rule-<idx>"`).
- **Inline Edit Keycap Hint Strip:** Muted `<kbd>` legend (`Enter` / `Ctrl+Enter` Save · `Esc` Cancel · `⇄` Swap) inside the active inline rule edit row.
- **Confirmed `Clear` in `Test Rule Pipeline`:** Already wired beside **`Copy input`** to clear input/output/copied state and refocus `polishPreviewInputRef`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.39.0

Custom rule keyboard & export parity release (M162.1): **Add-Form `Ctrl+Enter` / `Cmd+Enter` Submit**, **In-Place Inline Edit `Revert` Button**, and **Verified `Copy pairs (N)` Count Parity**.

### What's New
- **Add-Form `Ctrl+Enter` / `Cmd+Enter` Submit:** Explicit shortcut on both `Custom spoken phrase` and `Custom spoken replacement` inputs (`e.preventDefault()`, `e.stopPropagation()`, `addCustomVoiceCommand()`), preserving plain `Enter` submit and validation guards.
- **In-Place Inline Edit `Revert` Button (`revertEditCustomVoiceCommandInputs`):** Restores the saved rule's phrase/replacement in place, clears `editCmdError`, and refocuses `editCmdPhraseInputRef` without exiting edit mode (visible whenever edited inputs differ from the saved rule).
- **Confirmed `Copy pairs (N)` Count Parity:** `Copy pairs (N)` / `Copy visible pairs (N)` matches `Copy rules (N)` (omitting the suffix when `0`, keeping `Copied ✓` for 1600ms).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.38.0

Custom rule speed & clarity release (M160.1): **Extracted Add-Form `Clear` Helper**, **Filter-Aware `Copy rules (N)` Label**, and **Verified Scoped `Escape` Cancel**.

### What's New
- **Extracted Add-Form `Clear` Helper (`clearAddCustomVoiceCommandInputs`):** Clears `cmdPhrase`, `cmdReplacement`, and `cmdDupError`, and returns focus to `cmdPhraseInputRef` (wired to the add-form **`Clear`** button).
- **Filter-Aware `Copy rules (N)` Label:** Shows `Copy visible rules (N)` when filtered or `Copy rules (N)` when unfiltered (omitting the suffix when `0`), keeping `Copied ✓` (1600ms) confirmation.
- **Confirmed Scoped `Escape` Cancel:** Already wired on both inline edit inputs (`e.preventDefault()`, `e.stopPropagation()`, `cancelEditCustomVoiceCommand()`) without triggering outer `Escape` handlers.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.37.0

Custom rule keyboard & clipboard release (M158.1): **Preview Input → Output Char Count**, **One-Click `Copy rules` Button**, and **Verified `Ctrl+Enter` / `Cmd+Enter` Inline Edit Save**.

### What's New
- **Preview Input → Output Char Count:** Upgraded the muted monospace readout beside **`Copy output`** to `input → output chars` (alongside word count) so length changes stand out immediately.
- **One-Click `Copy rules` Button:** Copies filtered/draft rules as `phrase → replacement` lines (`Copied ✓`, 1600ms, timer cleared before rescheduling and on unmount) right beside **`Copy pairs`** (`=>`).
- **Confirmed `Ctrl+Enter` / `Cmd+Enter` Inline Edit Save:** Already wired on both inline edit inputs, respecting non-blank and duplicate validation.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.36.0

Inline rule edit parity & polish release (M156.1): **Inline Edit Char Count & Whitespace Note**, **One-Click `Copy pair` in Inline Edit Row**, and **`Reset filter` Empty-State Label**.

### What's New
- **Inline Edit Char Count & Whitespace Note:** Muted monospace `phrase → replacement chars` readout with amber `role="note"` distinguishing phrase trimming on save vs. preserved replacement spaces (alongside the existing `editCmdDuplicate` check).
- **One-Click `Copy pair` in Inline Edit Row:** Copies `phrase → replacement` (`Copied ✓`, 1600ms, timer cleared before rescheduling and on unmount) right from the active edit row when both trimmed phrase and replacement are non-empty.
- **`Reset filter` Empty-State Label:** Relabeled the zero-results action from `Clear filter` to **`Reset filter`**, clearing `cmdFilter` + `showShadowedOnly` and refocusing `cmdFilterInputRef`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.35.0

Custom rule speed & feedback release (M154.1): **Live Duplicate Warning While Typing**, **One-Click `Copy pair` for Draft Inputs**, and **Auto-Focus & Select on Inline Edit**.

### What's New
- **Live Duplicate Warning While Typing:** Amber inline note (`role="note"`) alerts `Already exists (will trigger duplicate guard)` before submitting a duplicate spoken phrase (suppressed when the submit error is already visible).
- **One-Click `Copy pair` for Draft Inputs:** Copies `phrase → replacement` (`Copied ✓`, 1600ms, timer cleared before rescheduling and on unmount) right from the add-rule form when both trimmed phrase and replacement are non-empty.
- **Auto-Focus & Select on Inline Edit:** Focuses `editCmdPhraseInputRef` and selects its text via `requestAnimationFrame` (canceled on cleanup) whenever entering inline edit mode.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.34.0

Custom rule ergonomics & feedback release (M152.1): **Upgraded Inline Edit `⇄` Swap**, **Preview Count Badge on `Test all` / `Test visible`**, and **Verified `Escape` Clears Rule Filter**.

### What's New
- **Upgraded Inline Edit `⇄` Swap (`swapEditCustomVoiceCommandInputs`):** Adds `editCmdPhraseInputRef` focus return, `aria-label="Swap edited phrase and replacement"`, empty-state `disabled` guard, and `editCmdError` clearing.
- **Preview Count Badge on `Test all` / `Test visible`:** Displays the exact count of non-empty phrases loaded (capped at 10, e.g., `Test all (10)`, `Test visible (3)`) and disables when `0`.
- **Confirmed `Escape` Clears Rule Filter:** Clears `cmdFilter` and resets `showShadowedOnly` on `cmdFilterInputRef` with `e.preventDefault()` / `e.stopPropagation()` when active without triggering outer `Escape` handlers.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.33.0

Custom rule discoverability & feedback release (M150.1): **Compact Keyboard Shortcut Legend**, **One-Click `Copy input`**, and **Inline Whitespace Trim Warning**.

### What's New
- **Compact Keyboard Shortcut Legend:** Subtle `<kbd>` hint strip summarizing `/ Filter · Alt+N New · Alt+P Preview · Esc Clear` under the **Custom Spoken Phrase Replacements** header/filter bar.
- **One-Click `Copy input` in `Test Rule Pipeline`:** Added `copiedPreviewInput` (`Copied ✓`, 1600ms, timer cleared before rescheduling and on unmount) button beside `#polish-preview-input` / **`Clear`** (disabled when `!tauriAvailable || !polishPreviewInput`).
- **Inline Whitespace Trim Warning:** Amber note (`role="note"`) beside the char counter accurately distinguishing that `cmdPhrase` is trimmed on add while `cmdReplacement` spaces are preserved.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.32.0

Custom rule keyboard & readability release (M148.1): **`Alt+P` Quick-Focus to `Test Rule Pipeline`**, **Inline Add-Form Character Count**, and **Clearer Post-Clear Feedback on `Clear All`**.

### What's New
- **`Alt+P` Quick-Focus to `Test Rule Pipeline`:** Smoothly scrolls to and focuses `#polish-preview-input` from anywhere in Settings when not recording a hotkey (skips when disabled).
- **Inline Character Count in Add-Rule Form:** Displays `phrase → replacement chars` lengths in muted monospace text whenever either input is non-empty so trailing whitespace or long replacements stand out immediately.
- **Clearer Post-Clear Feedback on `Clear All`:** Captures `removedCount`, resets `showShadowedOnly` alongside `cmdFilter`, and reports `Cleared N custom rule(s) (saved).` (reflecting immediate persistence via `updateConfig`).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.31.0

Custom rule safety & keyboard ergonomics release (M146.1): **3-Second `Confirm?` Guard on `Revert`**, **`Alt+N` New-Rule Shortcut**, and **Clearer `Import JSON` Summary**.

### What's New
- **3-Second `Confirm?` Guard on `Revert`:** Requires a second click within 3000ms inside the amber unsaved-changes banner (timer cleared on unmount, revert, and when unsaved changes clear); cancelable cleanly with `Escape`.
- **`Alt+N` New-Rule Shortcut:** Smoothly scrolls to and focuses `cmdPhraseInputRef` from anywhere in Settings when not recording a hotkey (skips when disabled).
- **Clearer `Import JSON` Summary:** Reports both newly added and skipped duplicate counts with singular/plural wording (e.g., `Imported 4 rules (2 duplicates skipped).` or `No new rules imported (3 duplicates skipped).`).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.30.0

Custom rule ergonomics & feedback release (M144.1): **Add-Form `⇄` Swap**, **Count Badge on `Copy pairs` / `Copy visible pairs`**, and **One-Click `Preview` Jump**.

### What's New
- **In-Place `⇄` Swap in Add-Rule Form (`swapAddCustomVoiceCommandInputs`):** Compact **`⇄`** button (`aria-label="Swap phrase and replacement"`) beside **`Clear`** when either input is non-empty swaps `cmdPhrase` and `cmdReplacement`, clears `cmdDupError`, and refocuses `cmdPhraseInputRef`.
- **Rule Count Badge on `Copy pairs` / `Copy visible pairs`:** Appends ` (N)` when at least 1 rule matches (e.g., `Copy pairs (12)`, `Copy visible pairs (3)`), keeping `Copied ✓` unchanged during the 1600ms confirmation window.
- **One-Click `Preview` Jump in Unsaved Banner:** Compact **`Preview`** button beside **`Revert`** and **`Save now`** smoothly scrolls `#polish-preview-input` into view and focuses `polishPreviewInputRef`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.29.0

Custom rule speed & feedback release (M142.1): **`Ctrl+Enter` / `Meta+Enter` Edit Save**, **Unmount-Safe `Copy Visible` Timer Cleanup**, and **One-Click `× Reset` on `Showing X of Y`**.

### What's New
- **`Ctrl+Enter` / `Meta+Enter` Saves Inline Rule Edit:** Handles `(e.ctrlKey || e.metaKey) && e.key === "Enter"` with `e.preventDefault()` / `e.stopPropagation()` on both inline edit inputs, completing the keyboard-only edit loop alongside `Enter` save and `Escape` cancel.
- **Consistent `Copied ✓` (1600ms) on `Copy Visible` JSON:** Adds `copiedVisibleCmdsTimerRef` cleanup before rescheduling on rapid clicks and on unmount (reusing `copiedVisibleCmds`).
- **One-Click `× Reset` on `Showing X of Y`:** Compact inline **`× Reset`** button beside the filtered count readout clears both `cmdFilter` and `showShadowedOnly` and returns focus to `cmdFilterInputRef`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.28.0

Custom rule ergonomics & polish release (M140.1): **One-Click `Copy output`**, **Descriptive Empty-Filter State**, and **Clean `Escape` Cancel on Inline Rule Edit**.

### What's New
- **One-Click `Copy output` in `Test Rule Pipeline`:** Added `copiedPreviewOutput` (1600ms reset, timer cleared on unmount) and a compact **`Copy output`** (`Copied ✓`) button right beside the `Rules applied` / `No change` stats copying `polishPreviewOutput` (disabled when empty or `!tauriAvailable`).
- **Descriptive Empty-Filter State:** Distinguishes search + overlapping built-in filter (`No rules match “<q>” among overlapping rules.`), overlapping filter only (`No overlapping built-in rules.`), and search query only (`No rules match “<q>”.`) beside **Clear filter**.
- **Clean `Escape` Cancel on Inline Rule Edit:** Added `e.stopPropagation()` to both phrase and replacement edit inputs so pressing `Escape` cancels the inline edit and clears `editCmdError` without triggering outer `Escape` handlers (like `confirmClearCmds`).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.27.0

Custom rule diagnostics & keyboard navigation release (M138.1): **`Test visible` Subset Preview**, **`Rules applied` / `No change` Diff Pill**, and **`/` Filter Shortcut**.

### What's New
- **`Test visible` Subset Preview:** Dynamically switches `Test all` to `Test visible` when a search or shadow filter is active (via shared `getCustomVoiceCommandFilterState()`), loading up to the first 10 visible rule phrases into `#polish-preview-input` (disabled when zero match).
- **`Rules applied` / `No change` Diff Pill:** Inline status pill (`role="status"`) beside the preview output stats — emerald **`Rules applied`** when output differs from input, muted **`No change`** when equal.
- **`/` Keyboard Shortcut for Rule Filter:** Scoped `window` `keydown` listener (guarded against active inputs, modifiers, and hotkey recording) smoothly scrolls to and focuses `cmdFilterInputRef`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.26.0

Custom rule ergonomics & diagnostics release (M136.1): **`Copy visible pairs`**, **Compact Rule Health Status Pill**, and **`Escape` Clears `#polish-preview-input`**.

### What's New
- **`Copy visible pairs`:** Dynamically switches `Copy pairs` to `Copy visible pairs` when a search or shadow filter is active, copying only visible `phrase => replacement` lines joined by `\n` (disabled when empty or `!tauriAvailable`).
- **Compact Rule Health Status Pill:** Subtle inline pill right in the rule filter bar showing `${allCmds.length} rule(s)` (plus amber `· X overlap built-in` when collisions exist) so list size and collision health are readable at a glance.
- **`Escape` Clears `#polish-preview-input`:** Clears `polishPreviewInput` and stale `copiedPreview` in one keystroke (calling `e.preventDefault()` / `e.stopPropagation()` only when non-empty so outer `Escape` handlers continue working normally).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.25.0

Custom rule ergonomics & readability release (M134.1): **`Sort A–Z` / `Sort Z–A` Toggle**, **One-Click `Copy pairs` Plain-Text Action**, and **Inline "Deletes phrase" Hint**.

### What's New
- **`Sort A–Z` / `Sort Z–A` Toggle (`sortCustomVoiceCommandsAZ`):** Flips automatically to Z–A when rules are already alphabetized A–Z (case-insensitive `localeCompare`) with dynamic button labeling (`Sort A–Z` / `Sort Z–A`), clearing `copiedCmdIdx`, `copiedPairIdx`, and canceling inline edit.
- **One-Click `Copy pairs` Plain-Text Action:** Compact **`Copy pairs`** (`Copied ✓`, 1600ms, timer cleared on unmount) button beside **Sort A–Z / Z–A** and **Export JSON** copying all custom rules as `phrase => replacement` lines separated by `\n`.
- **Inline "Deletes phrase" Hint:** Quiet non-blocking note (`Blank replacement will strip the spoken phrase.`, `role="note"`) beneath both add-rule and inline edit inputs when `phrase.trim()` is non-empty and `replacement` is whitespace-only.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.24.0

Custom rule diagnostics & keyboard polish release (M132.1): **One-Click `Test all` Sample Builder**, **Live Duplicate Warning Inside Inline Rule Edit**, and **`Escape` Clears Rule Filter Input**.

### What's New
- **One-Click `Test all` Sample Builder (`loadAllRulesIntoPreview`):** Joins up to the first 10 non-empty custom rule phrases with `" — "` into `#polish-preview-input` (clearing stale `copiedPreview` and focusing `polishPreviewInputRef`) so users can check rule interactions and longest-phrase-first precedence in one click.
- **Live Duplicate Warning Inside Inline Rule Edit (`editCmdDuplicate`):** Warns `Matches another existing rule.` (`role="note"`) live directly under the inline edit inputs before clicking **Save** (suppressed when `editCmdError === "Phrase already exists."` is already shown).
- **`Escape` Clears Rule Filter Input:** Pressing `Escape` inside `cmdFilterInputRef` clears `cmdFilter` and resets `showShadowedOnly` to `false`, calling `e.preventDefault()` and `e.stopPropagation()` only when a filter was active so outer `Escape` handlers (such as canceling `confirmClearCmds`) continue working normally.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.23.0

Custom rule organization & recovery release (M129.1–M130.1): **`Sort A–Z`**, **One-Click `Revert`**, **`Add & Test`**, **`Clear` Add-Rule Inputs**, **Per-Row `Copy pair`**, and **`Escape` Cancels `Clear All`**.

### What's New
- **One-Click `Sort A–Z` for Custom Spoken Phrase Rules (`sortCustomVoiceCommandsAZ`):** Case-insensitive `localeCompare` sort beside **Export JSON** / **Import JSON** with already-sorted no-op feedback (disabled when `< 2` rules, editing, or saving).
- **One-Click `Revert` Inside Unsaved Banner (`revertVoiceCommandChanges`):** Restores only `enable_voice_commands` and `custom_voice_commands` from saved config without touching unrelated draft settings (clears edit/undo/confirm/duplicate states).
- **`Add & Test` Quick Flow & `Clear` Add-Rule Inputs:** Adds a rule and immediately loads/scrolls/focuses it in `#polish-preview-input`, or clears both add-rule inputs and refocuses `cmdPhraseInputRef`.
- **Per-Row `Copy pair` (`Copied ✓`, 1600ms) & `Escape` Cancels `Clear All` Confirm Guard:** Copies `${rule.phrase} => ${rule.replacement}` directly, and cancels pending `Clear All` confirmations via `Escape`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.22.0

Custom rule power-user release (M127.1): **Clickable Shadow-Filter Toggle**, **Rule Reorder (`↑`/`↓`)**, and **Batch-Add Focus Flow**.

### What's New
- **Clickable `overlaps built-in` Filter Toggle:** `showShadowedOnly` state (auto-resets when `shadowedVoiceCommandCount === 0` or on **Clear filter**) turning the amber badge into a toggle button (`aria-pressed={shadowActive}`) filtering visible rows to only rules overlapping `BUILTIN_VOICE_COMMAND_PHRASES`, updating `Showing X of Y` and `Copy Visible`.
- **Compact Rule Reorder (`↑` / `↓`):** `moveCustomVoiceCommand(index, delta)` buttons on each rule row (disabled when filtered, editing, saving, or at list boundaries).
- **Batch-Add Focus Flow:** Returns focus to `cmdPhraseInputRef` after successfully adding a rule via **Add** or `Enter`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.21.0

Custom rule ergonomics release (M125.1): **In-Place Swap (`⇄`)**, **`Saved ✓` Confirmation Pill**, and **Import Drawer `Escape` Close**.

### What's New
- **One-Click Swap (`⇄`) Inside Inline Rule Edit:** Compact **`⇄`** button (`Swap phrase and replacement`) between the phrase and replacement inputs swaps `editCmdPhrase` and `editCmdReplacement` in place and clears `editCmdError`.
- **`Saved ✓` Confirmation Pill (1800ms):** Subtle emerald **`Saved ✓`** badge beside **Test Rule Pipeline** triggered when `saveVoiceCommandChangesNow()` succeeds (`savedVoiceCmdsTimerRef` cleaned up on unmount).
- **`Escape` Closes Import JSON Drawer:** Pressing `Escape` inside the inline **Import JSON** textarea closes the drawer and clears `cmdIoError` without touching existing rules.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.20.0

Custom rule UX polish release (M123.1): **Per-Row `Test` Button**, **Collapsible Built-in Marker Chips**, and **Dismissible Undo Bar**.

### What's New
- **Per-Row `Test` Rule Button:** Compact **`Test`** action beside **Copy** / **Clone** / **Edit** / **Remove** drops `rule.phrase` directly into `#polish-preview-input`, clears stale `copiedPreview`, scrolls smoothly to the preview input, and focuses it.
- **Collapsible Built-in Marker Chips:** Compact **`Hide markers` / `Show markers`** toggle (`aria-expanded`, default expanded) controlling the clickable `BUILTIN_VOICE_COMMAND_PHRASES` chip strip below **Spoken Formatting Commands**.
- **Dismissible Undo Bar (`×`):** Compact **`×`** dismiss button beside **`Undo`** inside the `Removed "<phrase>".` bar clearing `lastRemovedCmd` cleanly.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.19.0

Discoverability & filter UX release (M121.1): **Clickable Built-in Marker Chips**, **Shadowed-Rule Summary Badge**, and **Empty-Filter `Clear filter`**.

### What's New
- **Clickable Built-in Spoken Marker Chips:** Reuses `BUILTIN_VOICE_COMMAND_PHRASES` below **Spoken Formatting Commands**; clicking appends the marker to `#polish-preview-input` (with a leading space when non-empty), clears `copiedPreview`, and focuses `#polish-preview-input`.
- **Shadowed-Rule Summary Badge:** Counts `custom_voice_commands` entries matching `BUILTIN_VOICE_COMMAND_PHRASES` and renders an inline amber badge (`1 overlaps built-in` / `N overlap built-in`) beside the heading when `> 0`.
- **Empty-Filter `Clear filter` Button:** Compact **`Clear filter`** button inside the custom rule filter's zero-match state that resets `cmdFilter` and focuses `cmdFilterInputRef`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.18.0

Custom rule power-user release (M119.1): **Built-in Collision Hint**, **`Copy Visible` Rules JSON**, and **`Ctrl+S` Quick Save**.

### What's New
- **Built-in Spoken Marker Collision Warning:** `BUILTIN_VOICE_COMMAND_PHRASES` matches the 8 built-in markers in `apply_voice_commands` (`new paragraph`, `new line`, `exclamation mark`, `question mark`, `open paren`, `close paren`, `period`, `colon`), showing a quiet inline amber note under the add/edit inputs without blocking the user.
- **`Copy Visible` JSON Button:** Compact **`Copy Visible`** (`Copied ✓`, `1600ms`) button in the filter bar when a filter query matches ≥ 1 rule, copying only the visible `VoiceCommandRule[]` as pretty-printed JSON.
- **`Ctrl+S` / `Cmd+S` Quick Save:** Pressing `Ctrl+S` / `Cmd+S` inside the Custom Spoken Phrase Replacements + **Test Rule Pipeline** container prevents Save Page and calls `saveVoiceCommandChangesNow()` when `hasUnsavedVoiceCommandChanges && !savingVoiceCmds`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.17.0

Custom rule safety & speed release (M117.1): **Inline `Save now`** and **RAM-Only `Undo` After Removing a Rule**.

### What's New
- **Inline `Save now` on Unsaved-Changes Banner:** Compact **`Save now`** (`Saving…` while in flight) button inside the amber warning under **Test Rule Pipeline**, saving only `enable_voice_commands` and `custom_voice_commands` via `updateConfig` and refreshing the live preview immediately without touching unrelated draft fields.
- **RAM-Only `Undo` for Removed Rules:** Single-row **Remove** captures `{ rule, index }` in `lastRemovedCmd` and surfaces a slim `Removed "<phrase>".` bar with **`Undo`** (clamped index, case-insensitive duplicate guard; cleared on **Clear All**, **Import JSON**, or `Save now`).
- **Save-In-Flight Guards:** Disables **Remove**, **Undo**, **Clear All**, and **Save now** while `savingVoiceCmds` is true.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.16.0

Custom rule ergonomics release (M115.1): **Unsaved Rule Warning**, **`Clone` Shortcut**, and **Per-Row `Copy` Action**.

### What's New
- **Unsaved-Changes Hint on `Test Rule Pipeline`:** Compares `draft.enable_voice_commands` and `draft.custom_voice_commands` against saved `config` and shows an amber warning (`Unsaved rule changes — save settings to reflect them in live preview and dictation.`) when they differ.
- **`Clone` Shortcut on Custom Rule Rows:** Compact **Clone** button beside **Edit** pre-fills `${rule.phrase} copy` and `rule.replacement`, clears duplicate errors, and focuses the add-rule phrase input.
- **Per-Row `Copy` Action:** Compact **Copy** (`Copied ✓`, `1600ms`) button on each rule row copying `rule.replacement` directly to the clipboard (disabled when unavailable or empty).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.15.0

Preview & keyboard ergonomics release (M113.1): **`Try sample` Chip**, **Preview Output Stats**, and **Focus Return on Clear**.

### What's New
- **`Try sample` Chip on `Test Rule Pipeline`:** One-click button beside **Clear** populating `"hello new line open paren quick test close paren"` plus the first saved/draft custom rule phrase when present.
- **Preview Output Word/Char Stats:** Subtle muted `${wordCount} word(s) · ${charCount} char(s)` readout beneath the preview output box whenever non-empty.
- **Keyboard Focus Return:** Clicking **×** on the custom rule filter returns focus to the filter input; clicking **Clear** beside `#polish-preview-input` returns focus to `#polish-preview-input`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.14.0

Custom rule management release (M111.1): **Inline Edit**, **Compact Live Filter**, and **Preview `Clear`**.

### What's New
- **Inline Edit for Custom Spoken Phrase Rules:** Edit any saved `phrase => replacement` row directly in place (`Edit` → `Save` / `Cancel`, `Enter` saves, `Escape` cancels) with blank-phrase and case-insensitive uniqueness checks excluding the edited row.
- **Compact Live Rule Filter:** Filter input beside **Custom Spoken Phrase Replacements (N)** matching `phrase` or `replacement` case-insensitively with `Showing X of Y`, no-match state, and `Escape` / `×` clear while keeping original rule indices.
- **Quick `Clear` on `Test Rule Pipeline`:** Compact **Clear** button beside `#polish-preview-input` (disabled when empty) clearing input, preview output, and `copiedPreview` state in one click.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.13.0

Voice-command UX polish release (M109.1): **Rule Count & Duplicate Hint**, **Clear All Custom Rules**, and **Copy Preview Output**.

### What's New
- **Rule Count & Duplicate Feedback:** Heading displays `Custom Spoken Phrase Replacements (N)` when rules exist; adding a case-insensitive duplicate surfaces an inline `Phrase already exists.` alert (clears on input edit) instead of overwriting silently.
- **Clear All Custom Phrase Rules:** Compact **Clear All** button beside **Export JSON** / **Import JSON** (disabled when 0 rules exist) with a 3s inline `Confirm?` guard persisting via `update_config` so rolling backups rotate automatically.
- **Copy Preview Output:** Compact **Copy** (`Copied ✓`, `1600ms`) button right beside the debounced **Test Rule Pipeline** output readout (disabled when output is empty).

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.12.0

Voice-command power-user release (M107.1): **Custom Voice Command JSON I/O**, **Live Prose-Polish Preview**, and **`+ Pad` Timing Alignment**.

### What's New
- **Voice Command JSON I/O (`export_voice_commands_json` / `import_voice_commands_json`):** Pure `parse_voice_commands_json` trims fields, skips blank phrases, deduplicates case-insensitively (first wins), rejects empty/invalid JSON, and saves via `update_config` so rolling backups rotate.
- **Live Prose-Polish Preview (`preview_prose_polish`):** Shared `apply_prose_polish_pipeline` (`apply_voice_commands` → `apply_custom_voice_commands` → `apply_auto_capitalize_first` → `apply_trailing_period`) powering a debounced **Test Rule Pipeline** input in Settings (read-only; never mutates history or stats).
- **History `+ Pad` Feedback Alignment:** Aligned the existing **Recent Dictations** `+ Pad` row button (`append_to_scratchpad`) `Added ✓` feedback timer to `1600ms`.

### Verification
- 103/103 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.11.0

Ergonomics & extensibility release (M105.1): **Custom Spoken Phrase Replacements**, **Live Pinned Count Badge**, and **Settings Back-to-Top Link**.

### What's New
- **Custom Spoken Phrase Replacements (`custom_voice_commands`):** User-defined Unicode-safe `phrase => replacement` rules applied by `apply_custom_voice_commands` (case-insensitive, word-bounded, longest-phrase-first, skips blank phrases) immediately after `apply_voice_commands` under the `enable_voice_commands && apply_prose_polish` guard (skipped in Edit Mode, Preserve Raw apps, and smart terminal mode).
- **Live Pinned Count Badge:** **Recent Dictations** `Pinned only` chip shows `Pinned only (N)` when at least one entry is pinned.
- **Settings Back-to-Top Link:** Subtle `↑ Back to top` button beside **Save Settings** smoothly scrolls back to `#settings-jump-header`.

### Verification
- 102/102 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.10.0

Voice actions & recovery release (M103.1): **Inline Spoken Formatting Commands**, **Backup Slot Restore**, and **History Entry Copy Feedback**.

### What's New
- **Inline Spoken Formatting Commands (`enable_voice_commands`):** Opt-in conversion for `"new paragraph"`, `"new line"`, `"open paren"`, `"close paren"`, `"period"`, `"question mark"`, `"exclamation mark"`, and `"colon"` with stray-space cleanup (skipped in Edit Mode, Preserve Raw apps, and smart terminal mode).
- **Backup Slot Restore (`restore_config_backup`):** One-click **Restore** with a 3s inline `Confirm?` guard on each `config.bak.1..3.json` slot in **Settings → Backup** (path-traversal safe via `validate_backup_slot_name`, rotates current config into `config.bak.1.json`).
- **History Entry Copy Feedback:** Inline `Copied ✓` (`1600ms`) confirmation on each **Recent Dictations** row's **Copy** button.

### Verification
- 101/101 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.9.0

Ergonomics & reliability release (M101.1): **Config Backup Metadata Readout**, **Copy All Pinned**, and **Expandable History Previews**.

### What's New
- **Config Backup Metadata Readout (`get_config_backups_info`):** Pure `list_config_backups_meta` inspecting `config.bak.1..3.json` and displaying filenames, sizes, modified timestamp tooltips, and **Refresh** inside **Settings → Backup**.
- **Copy All Pinned (`format_pinned_plain_text`):** Compact **Copy Pinned** (`Copied ✓`) button placed beside **Pinned only** in **Recent Dictations** joining pinned entries with blank lines.
- **Expandable History Previews:** Clamped previews for dictations longer than 180 characters with inline **Show more / Show less** toggles (stored text remains untruncated).

### Verification
- 99/99 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.8.0

Everyday clarity & diagnostics release (M099.1): **Pinned-Only History Filter**, **Paused-Hotkeys Banner**, and **Copy Diagnostics Summary**.

### What's New
- **Pinned-Only History Filter:** Compact **Pinned only** toggle chip beside the **Recent Dictations** search input, integrated with `Showing X of Y`, empty-state messages, and **Reset Filters**.
- **Paused-Hotkeys Banner:** Slim amber inline banner at the top of Settings when hotkeys are paused (`Hotkeys are paused — dictation shortcuts won't fire.`) with a one-click **Resume** button.
- **Copy Diagnostics Summary (`get_diagnostics_summary_text`):** Pure `format_diagnostics_summary` helper and **Copy Summary** (`Copied ✓`) button beside **Save Report** generating a secret-free plain-text snapshot.

### Verification
- 97/97 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.7.0

Safety & diagnostics release (M097.1): **Clear Unpinned History (with Undo)**, **Mic Signal Diagnostics**, and **History Search Empty State**.

### What's New
- **Clear Unpinned History with RAM-Only Undo (`clear_unpinned_history` / `undo_clear_history`):** Clears transient entries while preserving every pinned dictation, backed by a RAM-only snapshot with one-click **Undo Clear** recovery.
- **Mic Signal Diagnostics (`classify_mic_peak`):** Actionable inline hints on **Test Mic** (`No signal — check mute/device`, `Signal low`, `Good level`, `Clipping — lower gain`).
- **History Search Empty State:** Crisp `No dictations match "<query>"` empty state with a one-click **Reset Filters** button.

### Verification
- 96/96 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.6.0

Daily-driver polish release (M095.1): **`DockPill` Re-Paste Last Dictation**, **Settings Live Audio Input Level Meter**, and **Export History to Markdown**.

### What's New
- **`DockPill` Re-Paste Last Dictation (`dock-repaste-last`):** Added **Re-Paste Last Dictation** to the native right-click menu reusing `repaste_last_dictation` without mutating history or session stats.
- **Settings Live Audio Input Level Meter:** Compact horizontal input-level meter bar beside `#input-device` reusing the existing 65ms `audio-level` stream.
- **Export History to Markdown (`export_history_markdown`):** Saves timestamped `history-YYYYMMDD-HHMMSS.md` directly to the config folder (with **Open Folder** link alongside the existing **Copy MD** clipboard button).

### Verification
- 94/94 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.5.0

Ergonomics & text polish release (M093.1): **Auto-Capitalize First Letter**, **Copy Config Path**, and **Escape-to-Clear History Search**.

### What's New
- **Auto-Capitalize First Letter (`auto_capitalize_first`):** Added `apply_auto_capitalize_first` uppercasing the first alphabetic character (Unicode-safe, leading-whitespace-safe; skipped in Edit Mode, Preserve Raw apps, and smart terminal mode when `smart_app_formatting` is enabled).
- **Copy Config Path (`get_config_dir_path`):** Added compact **Copy Path** (`Copied ✓`) buttons beside **Open Folder** (Diagnostics `Save Report` feedback) and **Open Config Folder** (Backup bar).
- **Escape-to-Clear History Search:** Pressing `Escape` inside the **Recent Dictations** search input immediately clears the active filter query.

### Verification
- 93/93 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.4.0

Everyday ergonomics release (M091.1): **Optional Trailing Period** and **Reset Filler Defaults**.

### What's New
- **Optional Trailing Period (`ensure_trailing_period`):** Added `apply_trailing_period` appending `.` to unpunctuated standalone sentence dictations when enabled (preserving terminal/clause punctuation and closing quotes/parens; skipped in Edit Mode, Preserve Raw apps, and smart terminal mode).
- **Reset Filler Defaults:** Added one-click **Reset Defaults** button beside **Custom Filler Words** reverting cleanly to built-in fillers (`um, uh, umm, uhh, er, ah`).

### Verification
- 92/92 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.3.0

Everyday speed & polish release (M089.1): **One-Click Last-App Routing**, **Recent Dictations Search Readout**, and **Session Stats Reset**.

### What's New
- **One-Click Last-App Routing:** Compact **`+ Raw`**, **`+ Pad`**, and **`+ Ignore`** buttons beside **Last App:** `Copy` (case-insensitively deduped against `preserve_raw_apps`, `scratchpad_apps`, and `ignored_apps` with `Added ✓` feedback).
- **Recent Dictations Search Readout:** Enhanced search input (`Search recent dictations…`) with clear `×` button and live `Showing X of Y` match count when filtering.
- **Session Stats Reset:** Added `reset_session_stats` (`reset_session_metrics`) and a compact **Reset** button beside **This Session:** zeroing session counters without touching history, persisted stats, or `config.json`.

### Verification
- 91/91 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.2.0

Ergonomics & discoverability release (M087.1): **Last Active App Helper** and **Settings Quick Section Jump**.

### What's New
- **Last Active App Helper:** RAM-only `get_last_app_context` readout with `format_app_filter_hint` (lowercase `.exe` basename or trimmed window title), **Refresh**, and one-click **Copy** (`Copied ✓`) right below **Ignored Apps** in **Settings → General**.
- **Settings Quick Section Jump:** Slim sticky **Jump:** pill bar (`General`, `Audio`, `Scratchpad`, `Snippets`, `History`, `Backup`) smoothly switching between **General** and **Dictionary** tabs and scrolling to `#section-*` anchors.

### Verification
- 90/90 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.1.0

Reliability & ergonomics release (M085.1): **Ignored Apps**, **`DockPill` Microphone Quick-Switch**, and **Config Auto-Recovery**.

### What's New
- **Ignored Apps (`ignored_apps`):** Suppresses dictation and edit-mode hotkeys inside matching `.exe` basenames or window-title substrings even in windowed/borderless mode (without blocking active recording stop), with a compact pill/tag editor in **Settings → General**.
- **`DockPill` Microphone Quick-Switch:** Added a **Microphone** submenu in the `DockPill` native right-click menu listing `System Default` and enumerated input devices with an active checkmark (`apply_dock_mic_selection`, persists `input_device_name` and emits `config-updated`).
- **Config Auto-Recovery:** Startup loading now runs `load_config_with_backup_fallback`, scanning `config.bak.1..3.json` automatically if `config.json` fails to parse (logging a clear warning on recovery before ever falling back to defaults).

### Verification
- 89/89 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v3.0.0

Major Scratchpad & desktop polish release spanning M080.1–M083.1: **Live 4-Bar Reactive Waveform**, **RAM-Only Dictation Scratchpad & Capture Mode**, **8-Way Global Hotkeys & `DockPill` Scratchpad Menu**, and **Auto-Scratchpad Apps with Backup/Diagnostics Status**.

### What's New
- **Live 4-Bar Reactive Waveform on `DockPill`:** Explicit `65ms` throttled and clamped `audio-level` emission driving 4 crisp animated vertical bars while recording (snapping cleanly back to the idle/paused/processing indicator).
- **RAM-Only Dictation Scratchpad & Capture Mode:** Zero-disk `scratchpad` buffer (`get_scratchpad`, `set_scratchpad`, `append_to_scratchpad`, `copy_scratchpad`, `clear_scratchpad`), **Dictate to Scratchpad** toggle (`scratchpad-mode-changed` sky-blue `DockPill` indicator), **+ Pad** buttons on Recent Dictations, atomic **Copy & Clear**, and **Undo Clear** snapshot safety net (`restore_cleared_scratchpad`).
- **8-Way Global Hotkeys & `DockPill` Scratchpad Menu:** Optional `scratchpad_hotkey` with full 8-way collision validation & rollback across `config.rs`, `hotkey.rs`, `lib.rs`, and **Active Shortcuts**, plus native right-click **Dictate to Scratchpad** (`CheckMenuItem`) and **Copy Scratchpad** items on `DockPill`.
- **Auto-Scratchpad Apps & Backup/Diagnostics Status:** Added `scratchpad_apps` pill/tag auto-routing (exe basename or window-title substring), `save_diagnostics_bundle_to_file` (`diagnostics-<unix_secs>.json`) + **Open Folder** link, and `get_config_backup_status` readout beside **Restore Backup**.

### Verification
- 87/87 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v2.9.0

Audio diagnostics & precision release (M078.1): **Live Microphone Signal Test**, **Custom Filler-Word List**, and **Fullscreen Hotkey Quiet Mode**.

### What's New
- **Live Microphone Signal Test:** Added RAM-only `test_microphone_level` (`MicLevelTestResult`, `1400ms` default, clamped `300–5000ms`) with a **Test Mic** button and inline signal meter bar in Settings → **General** (never writes audio to disk).
- **Custom Filler-Word List:** Added `custom_filler_words` in `config.json` and `strip_filler_words_with_list` (falling back cleanly to built-in filler defaults when empty), wired into dictation cleanup alongside a **Custom Filler Words** editor in Settings.
- **Fullscreen Hotkey Quiet Mode:** Added `pause_hotkeys_in_fullscreen` (default `false`) integrated with the fullscreen poller so global hotkeys quiet automatically in fullscreen apps without overriding manual pause or dock visibility state.

### Verification
- 81/81 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v2.8.0

Power-workflow release spanning M074.1–M076.1: **Per-App Voice Snippets**, **Snippets JSON Import/Export**, **7-Way Global Hotkeys**, **DockPill Paused State**, **Open Config Folder**, and **Force-Clear History**.

### What's New
- **Per-App Voice Snippets & Duplicate Check:** Added `app_filter` scoping (`apply_voice_snippets_for_app`) preferring app-specific over global matches, plus `find_duplicate_snippets` surfacing inline amber warnings for duplicate `(trigger, app_filter)` pairs.
- **Snippets JSON Import/Export & Copy Preview:** Added `export_snippets_json`, `import_snippets_json` (deduping via `merge_imported_snippets` while preserving app scopes and rotating backups), and a per-row **Copy** button on each snippet.
- **7-Way Global Hotkeys & Active Shortcuts Copy:** Added optional `copy_last_hotkey` and `retranscribe_hotkey` with refactored 7-way collision checks & rollback, plus a **Copy** button on the **Active Shortcuts** card.
- **DockPill Paused State, Open Config Folder & Force-Clear History:** Added amber `Hotkeys paused` indicator/tooltip on `DockPill`, `open_config_folder`, and a two-step **Clear All → Confirm?** button in Recent Dictations (passing `force: true`).

### Verification
- 80/80 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v2.7.0

Power-user & reliability suite spanning M067.1–M072.1: global **Pause/Resume** & **Quick-Undo** hotkeys, **Reset Dock Visuals**, **Smart Filler-Word Cleanup**, **Preserve Raw Apps**, **rolling config backups**, **live Session WPM stats**, **pinned-preserving history clear & export**, **Hotkey Health strip**, **Active Shortcuts card**, **Sound Cue tester**, and a **secret-free diagnostics bundle**.

### What's New
- **Global Pause/Resume & Quick-Undo Hotkeys:** Optional `pause_hotkey` and `undo_hotkey` with full 5-way collision validation and rollback across all global shortcuts, plus **Undo Last Dictation** in the `DockPill` context menu and Recent Dictations.
- **Reset Dock Pill Visuals:** `reset_dock_visuals` restores only `dock_pill_x`, `dock_pill_y`, `dock_idle_opacity` (`65`), `auto_hide_fullscreen` (`true`), and `always_show_dock_pill` (`true`) without touching dictionary, snippets, or hotkeys.
- **Smart Filler-Word Cleanup & Preserve Raw Apps:** Optional `remove_filler_words` strips standalone `um`/`uh`/`umm`/`uhh`/`er`/`ah` safely (preserving substrings, URLs, CLI flags, and double-quoted strings), while `preserve_raw_apps` skips cleanup/auto-punctuation by exe or window title.
- **Rolling Config Backups & Safe Import/Export:** 3-slot `config.bak.1..3.json` rotation on config writes, `restore_previous_config_backup`, plus `export_safe_settings` / `import_safe_settings` (stripping secret-like keys, clamping ranges, validating hotkeys) and Dictionary/Snippets live search.
- **Session WPM Stats, Pinned Clear, Copy Pinned & Export MD:** RAM-only `This Session` pill strip (`dictations`, `words`, `Avg WPM`), `clear_recent_dictations` keeping pinned entries, **Search history…** (`×` clear), **Copy Pinned**, and **Export MD** (`copy_history_export`).
- **Hotkey Health Strip, Active Shortcuts Card, Sound Cue Tester & Diagnostics Bundle:** `check_hotkey_health`, read-only **Active Shortcuts** card, `play_sound_cue_preview` (**Test Cue**), and secret-free `export_diagnostics_summary` JSON bundle.

### Verification
- 76/76 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v2.6.0

Effortless back-to-back dictation release adding **Consecutive Dictation Continuation Spacing** and **Push-to-Talk Hotkey Mode**.

### What's New
- **Consecutive Dictation Continuation Spacing:** Added pure `apply_continuation_spacing` backed by RAM-only `last_paste_context` (`120s` window, cleared with history/recent dictations)—automatically prepends a single space after non-whitespace predecessors in prose apps and capitalizes after `.`, `!`, or `?` while sparing terminals and code-like tokens.
- **Push-to-Talk Hotkey Mode:** Added `hotkey_mode` (`"toggle"` vs. `"push_to_talk"`, validated via `resolve_hotkey_action`) with a compact **Hotkey Mode** segmented toggle at the top of Settings → **General**.

### Verification
- 64/64 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v2.5.0

Finishing-touches release adding **idle pill opacity dimming**, an **optional global Toggle Dock hotkey**, and **smart dictation spacing & capitalization**.

### What's New
- **Idle Pill Opacity Dimming:** Added `dock_idle_opacity` (default `65%`, clamped `30–100%`) with an **Idle Pill Opacity** slider in Settings → **General**; smoothly snaps to `100%` opacity on hover, drag, recording, processing, or `copied_fallback`.
- **Global Toggle Dock Hotkey:** Added optional `toggle_dock_hotkey` (with **Record** / **Clear** UI, collision validation, rollback on failure, and `dock_manually_hidden` protection so fullscreen auto-hide won't override a manual hide).
- **Smart Dictation Spacing & Capitalization:** Added `normalize_dictation_spacing` trimming redundant whitespace, preserving newlines, and capitalizing prose while sparing terminals, URLs, paths, flags, and `camelCase`/`snake_case` tokens.

### Verification
- 62/62 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v2.4.0

Floating pill flagship release introducing an **always-on idle Obsidian `DockPill`**, **draggable persisted positioning**, **magnetic edge & center snapping**, **automatic fullscreen hiding**, and a **native right-click context menu**.

### What's New
- **Always-On Idle Obsidian `DockPill`:** Compact `76×32` floating mic pill with rounded Mic button, status/record dot, dynamic `Dictate <active hotkey>` tooltip, click-to-dictate (`toggle_dictation_from_ui`), and auto-show on Windows startup (`always_show_dock_pill`, default `true`).
- **Draggable Persisted Position & Reset:** Zero-disk-I/O `requestAnimationFrame` pointer dragging with saved `(x, y)` coordinates (`dock_pill_x`, `dock_pill_y`), multi-monitor off-screen fallback to bottom-center, and a **Reset Position** button in Settings → **General**.
- **Magnetic Edge & Center Snapping:** Snaps cleanly within `24px` of monitor edges and horizontal center with a `12px` margin on drop.
- **Auto-Hide on Fullscreen Apps:** Native Windows foreground fullscreen detection via `windows-sys` (`auto_hide_fullscreen`, default `true`) hides the pill cleanly over fullscreen games/videos/presentations when idle without interrupting active recording or processing.
- **Native Right-Click Context Menu:** Right-clicking the pill opens quick actions for **Dictate / Stop Recording**, **Pause / Resume Hotkeys**, **Copy Last Dictation**, **Re-Transcribe Last** (copies result to clipboard with emerald `Copied` indicator), and **Open Settings**.

### Verification
- 60/60 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v2.3.0

Smart formatting & iteration release adding **Smart App Formatting**, a **configurable Smart App Executables editor**, **RAM-only Re-Transcribe Last**, and seamless integration with existing **`cpal` Sound Cues** and **Voice Snippets**.

### What's New
- **Smart App Formatting:** Automatically strips a single trailing period in terminals and code editors while preserving `...` ellipses and prose apps.
- **Configurable Smart App Executables Editor:** Added a pill/tag editor (`smart_app_list`) with **Add**, **Remove**, and **Reset Defaults** in Settings → **General**, initialized with `WindowsTerminal.exe`, `cmd.exe`, `powershell.exe`, `pwsh.exe`, `Code.exe`, `Cursor.exe`, and `Antigravity.exe`.
- **RAM-Only Re-Transcribe Last:** Re-run the most recent in-memory audio buffer through updated models, `voice_snippets`, or `custom_replacements`; never written to disk and cleared with history.
- **Reused Sound Cues & Voice Snippets:** Integrated cleanly with existing synthesized `cpal` start/stop/cancel/success cues (`sound_cues_enabled`) and `voice_snippets`.

### Verification
- 56/56 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v2.2.0

Hardening & polish release adding **Pause / Resume Hotkeys**, a **clipboard safety net** on paste failure, a **dismissible Readiness strip**, an **enriched secret-free `DiagnosticsSnapshot`**, and a refreshed `README.md`.

### What's New
- **Global Pause / Resume Hotkeys:** Tray menu toggle (`Pause Hotkeys` / `Resume Hotkeys`) synced with Settings → **General** via `hotkeys-paused-changed` short-circuits global shortcuts cleanly without unregistering bindings.
- **Clipboard Safety Net:** Automatically writes the transcript to clipboard if `paste_with_mode` fails and displays a brief emerald **`Copied`** indicator in `DockPill`.
- **Dismissible Readiness Check Strip:** Shows live **Mic**, **Local Model**, and **Hotkeys** status at the top of Settings → **General**.
- **Enriched Secret-Free `DiagnosticsSnapshot`:** Adds `os`, `input_device`, `hotkey`, `edit_mode_hotkey`, `custom_rule_count`, `replacement_rule_count`, `total_dictations`, and `total_words` (zero API keys, tokens, or transcripts).
- **Refreshed `README.md`:** Updated to showcase the full local-first suite.

### Verification
- 55/55 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v2.1.0

Adds deterministic **Custom Dictionary (Auto-Replace)** rules, a live **5-bar RMS level indicator** in the Obsidian `DockPill`, and **Recent Dictations Export (`.txt`)**.

### What's New
- **Custom Dictionary (Auto-Replace):** Added `ReplacementRule` (`from` → `to`) and `custom_replacements` (`#[serde(default)]`) in `config.json`, `apply_replacements()` in `providers.rs` with ASCII word-boundary safety, applied across both live dictation and `.wav` file transcription, with an inline add/edit/remove editor in Settings → **General**.
- **Live 5-Bar RMS Audio Level Indicator (`DockPill`):** Subscribes to the throttled `audio-level` event to animate a smooth 5-bar Obsidian meter while recording.
- **Tray "Copy Last Dictation" Fallback & Export (`.txt`):** Tray action reads `recent_dictations.front()` first (falling back to `history.latest()`), and Settings → **General** adds **Export (`.txt`)** downloading visible/pinned dictations as `flowing-pen-recent-dictations.txt`.

### Verification
- 54/54 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v2.0.0

Major local-first upgrade adding a **Dictation Stats** dashboard, **drag-and-drop `.wav` file transcription**, and **Recent Dictations search & pinning** while keeping all existing hotkeys, audio ducking, backup, and update check intact.

### What's New
- **Local Productivity Stats (`stats.rs`):** Tracks `total_dictations`, `total_words`, `last_dictation_date`, and `streak_days` atomically in `%APPDATA%\FlowingPen\stats.json` (zero transcripts/secrets), with Minutes Saved (vs. 40 WPM baseline) and a **Reset Stats** button in Settings → **General**.
- **Drag-and-Drop `.wav` File Transcription:** Added `transcribe_audio_file` and `transcribe_audio_bytes` (≤ 50 MiB, `.wav` validated) reusing local `whisper.cpp` (with automatic `ensure_running` recovery) or configured STT endpoint, plus a dropzone/picker card with transcript preview and **Copy** button.
- **Recent Dictations Search & Pinning:** Added `pinned: bool` to RAM-only `RecentDictation` (eviction removes only the oldest unpinned entry), `toggle_pin_recent_dictation`, search filter input, and **Pin / Unpin** toggle button with `pinned` badge.

### Verification
- 53/53 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json` or `stats.json`.

## Flowing Pen v1.11.0

Brings one-click non-secret **Settings Backup (Export / Import JSON)** directly into Settings → **General** alongside expanded semver check test coverage.

### What's New
- **Settings Backup (Non-Secret JSON) in Settings → General:** Added **Export Settings** (downloads `flowing-pen-config-backup.json` without API keys) and **Import Settings** (file picker calling `importNonSecretConfig` with schema validation, state sync, and inline success/error feedback).
- **Semver Check Coverage:** Added explicit assertions for `1.10.0` vs `1.10.0`, `1.10.0` vs `1.11.0`, and `v1.9.0` vs `1.10.0` in `is_newer_version_compares_semver_safely`.

### Verification
- 50/50 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json`.

## Flowing Pen v1.10.0

Adds a live **Hotkey Recorder** UI in Settings → **General** for capturing and rebinding Dictation & Edit Mode shortcuts with atomic rollback, and refreshes `README.md` for `v1.8.0`–`v1.10.0`.

### What's New
- **Live Hotkey Recorder (`Record` / `Press keys…`):** Capture-phase key recorder beside both **Dictation Hotkey** and **Edit Mode Hotkey** supporting `Ctrl`/`Alt`/`Shift`/`Super` + key combos, ignoring lone modifiers, cancelling cleanly on `Esc`, rejecting modifier-only shortcuts in `hotkey.rs`, and preserving atomic unregister → register → rollback on conflict.
- **Updated `README.md`:** Covers `v1.8.0`–`v1.10.0` highlights including the obsidian `DockPill`, First-Run Local Whisper Setup card, Live Test Mic check, Copy Diagnostics, Microphone Refresh, Duck audio while dictating, and direct release links.

### Verification
- 50/50 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json`.

## Flowing Pen v1.9.0

Adds optional media auto-ducking while dictating and a one-click Refresh button for the microphone picker.

### What's New
- **Duck Audio While Dictating:** Added `duck_audio_while_recording` (default `false`, backwards-compatible with legacy `config.json`) using `audio::toggle_system_mute()` via `enigo::Key::VolumeMute` with symmetric `AtomicBool` tracking so background media mutes on start and restores cleanly on stop, finish, or `Esc` cancel.
- **Microphone Refresh Button:** Added a **Refresh** button beside the **Microphone** `<select>` dropdown in Settings → **General** to re-enumerate newly plugged-in headsets/mics live.

### Verification
- 50/50 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json`.

## Flowing Pen v1.8.0

Polishes the idle floating dock pill into a crisp obsidian capsule with a 3-bar waveform motif, and adds a dismissible First-Run Setup card, Live Test Mic check, and one-click Copy Diagnostics.

### What's New
- **Upgraded Floating Dock Pill:** Dark obsidian gradient surface (`backdrop-blur-md`, crisp border & outer shadow), centered 3-bar idle waveform motif that lifts on hover, smooth `150ms` hover expansion, click-to-dictate, and right-click/double-click for Settings.
- **First-Run Quick Local Whisper Setup Card:** Automatically shown when `whisper-server.exe` or a local model is missing (dismissible), with one-click **Install Server**, **Download `base.en`**, **Test Mic**, and live streaming `% / MiB` progress bar.
- **Live Test Mic Check:** Toggle button next to **Live Mic Check** wired to `startRecording()` / `cancelRecording()` so users can verify their mic RMS meter without pasting.
- **Copy Diagnostics:** Added `get_diagnostics_snapshot` (strictly secret-free JSON: version, Whisper status, active model, Smart Modes, autostart, and last metrics) and a **Copy Diagnostics** button on the **Last Dictation** card.

### Verification
- 50/50 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json`.

## Flowing Pen v1.7.0

Adds a **Start with Windows** toggle (`HKCU\...\Run` silent tray launch) and new **System Tray Quick Actions** for one-click re-paste and Smart Modes toggling.

### What's New
- **Start with Windows Toggle (`HKCU Run`):** Added `is_autostart_enabled()`, `set_autostart_enabled()`, `format_autostart_run_value()`, `get_autostart_status`, and `set_autostart_status` managing `FlowingPen` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` with properly quoted executable paths and `--autostart` silent tray launch.
- **System Tray Quick Actions:** Added **Re-paste Last Dictation** (reusing `repaste_last_dictation`) and a synced **Per-App Smart Modes** `CheckMenuItem` directly in the tray right-click menu.

### Verification
- 49/49 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json`.

## Flowing Pen v1.6.2

Adds real-time streaming download progress bars for both `whisper-server.exe` and `.bin` models, plus user-defined custom per-app mode overrides.

### What's New
- **Streaming Download Progress Bars (`% · MiB`):** Added `local-whisper-download-progress` events (`~10 Hz / 1%`) for both `whisper-server.exe` and GGML model downloads, rendered with `% · downloaded / total MiB` (and pulsing indeterminate bar when total size is unknown).
- **Custom Per-App Mode Overrides:** Added `custom_app_rules` (`process_name` → `Code` / `Chat` / `Formal` / `General`) checked before built-in executable and browser window-title heuristics, with an editor in Settings → **Dictionary & Snippets**.

### Verification
- 48/48 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json`.

## Flowing Pen v1.6.1

Adds a RAM-only **Recent Dictations** ring buffer with one-click Re-paste Last, a compact `Esc` hint on the floating pill, and extended latency/routing stats.

### What's New
- **RAM-only Recent Dictations (Last 10):** Stores the last 10 successful dictations strictly in memory (`VecDeque<RecentDictation>`) with `smart_mode` + `engine` badges, per-entry **Copy**, **Re-paste Last**, and **Clear** in Settings → **General**.
- **Floating Pill `Esc` Hint & `cancel_recording` IPC:** Displays a compact `Esc` chip inside the pill while recording and exposes `cancel_recording` as a Tauri command wrapping `cancel_recording_via_esc`.
- **Extended Last Dictation Metrics:** Added `audio_ms`, `engine` (`Local Whisper` / `Local STT` / `Cloud STT`), and `smart_mode` to `LastDictationMetrics` and the Settings **Last Dictation** card.

### Verification
- 46/46 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json`.

## Flowing Pen v1.6.0

Adds **Per-App Smart Modes** control with expanded native app and browser window-title classification alongside Flowing Pen's Personal Dictionary and Voice Snippets.

### What's New
- **Per-App Smart Modes (Native + Browser Titles):** Added `classify_window_context()` supporting `antigravity.exe` (`CodeTerminal`), `winword.exe` and `notion.exe` (`EmailPro`), plus RAM-only window-title detection for browser-hosted apps (`Gmail`, `Google Docs`, `LinkedIn`, `Notion`, `Outlook`, `Slack`, `Discord`, `WhatsApp`, `Telegram`, `VS Code`, `Antigravity`).
- **Settings Toggle:** Added `smart_modes_enabled` (default `true`, backwards-compatible with legacy `config.json`) and a **Per-App Smart Modes** toggle (`Auto-adapt tone for Code, Chat, and Formal apps`) in Settings → **Dictionary & Snippets**.
- **Personal Dictionary & Voice Snippets:** Continues injecting `custom_vocabulary` into Whisper's `prompt` parameter (cloud & Local Whisper) and expanding case-insensitive `voice_snippets` cleanly before pasting.

### Verification
- 45/45 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json`.

## Flowing Pen v1.5.2

Patch release making Local Offline STT (`whisper.cpp`) effortless for daily use with silent auto-start, a multi-model picker with per-model installed badges, and automatic single-restart crash recovery.

### What's New
- **Auto-Start Local Whisper on Launch:** Added `local_whisper_auto_start` (default `true`) to silently start `whisper-server.exe` (`CREATE_NO_WINDOW`) in a non-blocking background thread when Local Whisper is enabled and both binary + model exist.
- **Multi-Model Picker with Installed Badges:** Added `LocalWhisperModelInfo` (`tiny.en`, `base.en`, `small.en`, `base`, `small`) to `LocalWhisperStatus` with `normalize_local_whisper_model()` fallback to `base.en`. Settings displays per-model `✓ Installed` / `Not downloaded` status and a model-switch restart reminder when running.
- **Automatic Crash Recovery:** Before sending a local transcription request, checks `127.0.0.1:<port>` reachability and attempts one clean restart (waiting up to 6s) via `ensure_running()` if unreachable.

### Verification
- 44/44 Rust unit tests passing; `tsc`, `npm run build`, and `npm run tauri build` exit `0`.
- API keys remain exclusively in Windows Credential Manager; zero secrets in `config.json`.

## Flowing Pen v1.5.1

Patch release adding an in-app one-click Windows x64 `whisper-server.exe` installer so users can set up Local Offline STT (`whisper.cpp`) entirely from Settings without opening a terminal.

### What's New
- **One-Click `whisper-server.exe` Installer (Windows x64):** Added `install_local_whisper_server()` in `local_whisper.rs` / `lib.rs` to locate the latest `whisper-bin-x64.zip` from `ggml-org/whisper.cpp/releases` (falling back to rolling build tags like `b5907` when a tagged release has no prebuilt assets), download atomically to `%TEMP%`, extract `whisper-server.exe` and required DLLs into `%LOCALAPPDATA%\FlowingPen\local_whisper\`, verify installation, and clean up temp files automatically.
- **Settings UI Installer Button:** Updated the **Local Offline STT (whisper.cpp)** panel to show `Server Binary: Installed` vs `Not Installed` with an **Install Server (Windows x64)** button, loading state, error reporting, and instant status refresh so **Start Server** is immediately ready.

### Verification
- 43/43 Rust unit tests passing; `tsc` and `npm run build` exit `0`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v1.5.0

Adds an optional, one-click Local Whisper (`whisper.cpp`) offline STT manager on `127.0.0.1` so users can dictate offline without any cloud API key—while preserving Windows Credential Manager hygiene, RAM-only audio/history, and all existing dictation/edit features.

### What's New
- **One-Click Local Whisper (`whisper.cpp`) Offline STT:** Added `local_whisper.rs` managing models and `whisper-server.exe` strictly under `%LOCALAPPDATA%\FlowingPen\local_whisper\`, streaming official Hugging Face GGML models atomically (`.part` → `.bin`) with live `local-whisper-progress` events, loopback-only `127.0.0.1:<port>` execution (`CREATE_NO_WINDOW`), automatic cleanup on tray Quit/Drop, and zero cloud API key required when running.
- **Config & Settings UI:** Added `local_whisper_enabled` (default `false`), `local_whisper_model` (default `"base.en"`), and `local_whisper_port` (default `8178`, clamped `1024..=65535`), plus a **Local Offline STT (whisper.cpp)** card in Settings with status badges, download progress bar, and Start/Stop controls.

### Verification
- 41/41 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v1.4.0

Developer polish release adding terminal-safe paste modes per app, a RAM-only latency mini-panel, and an on-demand GitHub Releases update checker while preserving Credential Manager hygiene, RAM-only audio/history, and all existing dictation/edit features.

### What's New
- **Terminal-Safe Paste Modes per App:** Added `paste_mode` (`"ctrl_v"` default, `"shift_insert"` for terminals/PowerShell, `"copy_only"` for sensitive apps) to `AppRule`, with dynamic `✓ Copied` / `✓ Pasted` feedback in `StatusPill.tsx`.
- **Last-Dictation Latency Mini-Panel (RAM-Only):** Tracks `stt_ms`, `llm_ms`, `total_ms`, `route`, `diff_guard_triggered`, and `paste_mode` in RAM (no transcript text stored/logged), exposed via `get_last_dictation_metrics` and `dictation-metrics`.
- **On-Demand In-App Update Checker:** Queries GitHub Releases (`User-Agent: FlowingPen`, 8s timeout) with `is_newer_version()` semver comparison and shows up-to-date status or a release link in Settings → **General**.

### Verification
- 38/38 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v1.3.0

Adds hands-free Toggle-mode silence auto-stop (VAD) and smoother throttled live pill feedback while preserving Credential Manager hygiene, RAM-only audio/history, `Esc` cancel, Hold-to-Talk, silent `--autostart`, exit guard, hotkey logging, per-app rules, Smart Diff Guard, Multilingual Preserve, Project Dictionaries, Selection-Aware Edit Mode, Voice Macros, Clipboard Context, and non-secret config backups.

### What's New
- **Smart Silence Auto-Stop (VAD, Toggle Mode):** Opt-in `auto_stop_silence_enabled` (default `false`) and `auto_stop_silence_ms` (default `1800`, clamped `800–5000 ms`) using `SilenceTracker` (`VAD_SPEECH_RMS_THRESHOLD = 0.015`) so Toggle mode automatically stops, transcribes, and pastes after a pause once speech has been detected; explicitly disabled in Hold-to-Talk mode.
- **Throttled Live Pill Feedback:** Audio-level emission throttled to `~12.5 Hz` (`80 ms`) to smoothly drive the 7-bar reactive waveform in `StatusPill.tsx`.

### Verification
- 37/37 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v1.2.0

Adds selection-aware Edit Mode control, zero-latency local voice macros, and opt-in secret-filtered clipboard context while preserving Credential Manager hygiene, RAM-only audio/history, `Esc` cancel, Hold-to-Talk, silent `--autostart`, exit guard, hotkey logging, per-app rules, Smart Diff Guard, Multilingual Preserve, Project Dictionaries, and non-secret config backups.

### What's New
- **Selection-Aware Edit Mode Toggle:** Auto-captures highlighted text via `Ctrl+C` (snapshot/restore clipboard in RAM) when `auto_capture_selection` is enabled (default `true`).
- **Instant Local Voice Macros:** Zero-LLM-latency trigger → expansion snippets matched right after STT (`match_voice_macro`), pasting immediately and logging `voice_macro_triggered` without content.
- **Opt-in Clipboard-Aware Dictation:** Optional `clipboard_context_enabled` (default `false`) passes sanitized RAM-only reference text in `<clipboard_context>` during Dictation LLM cleanup, automatically skipping empty, >4,000-char, or secret-like content (`sk-`, `gsk_`, `nvapi-`, `ghp_`, `AIza`, `Bearer`).

### Verification
- 36/36 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v1.1.1

Patch release hardening Windows background daemon persistence and global hotkey lifecycle diagnostics.

### Fixes & Hardening
- **Daemon Exit Guard:** Added `user_requested_quit` guard on `RunEvent::ExitRequested` so unexpected close/exit events call `api.prevent_exit()` unless the user explicitly clicks **Quit** in the tray menu.
- **Single-Instance & Startup Hardening:** Duplicate `--autostart` launches are ignored without popping up Settings, and `main_window_hidden_to_tray` is logged on close-to-tray.
- **Explicit Hotkey Registration Logging:** Logs `hotkey_registered`, `hotkey_registration_failed`, `hotkey_reregistered`, and `hotkey_reregister_failed` (with rollback to previous hotkeys) and surfaces startup registration errors on the status pill.

### Verification
- 34/34 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v1.1.0

Adds multi-project dictionary profiles and generalized multilingual code-switching while preserving Credential Manager hygiene, RAM-only audio/history, `Esc` cancel, Hold-to-Talk, silent `--autostart`, per-app rules, Smart Diff Guard, and non-secret config backups.

### What's New
- **Per-Project Dictionaries:** Named dictionary profiles (`project_dictionaries`) with optional foreground window-title substring auto-matching via RAM-only `detect_foreground_window_title()` (never logged or persisted), a live **Project Dictionary** system tray submenu, and case-insensitive deduplicated merge with global `custom_vocabulary`. Automatically included in non-secret Export/Import backups.
- **Multilingual Code-Switch Mode:** Adds `"multilingual_preserve"` to **Language / Code-Switch Mode** so speakers of Portuguese, Spanish, Hindi, or any mixed language keep their primary language natural while preserving English API names, Git branch names, `camelCase`/`snake_case` identifiers, URLs, and numbers verbatim.

### Verification
- 34/34 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v1.0.0

First stable **v1.0.0** milestone release of Flowing Pen — a private, Windows-native, subscription-free voice dictation and voice-driven text-editing desktop suite.

### Highlights
- **Documentation & Release Polish:** Refreshed `README.md` with complete v1.0.0 feature highlights, download/install links, and build-from-source instructions.
- **Stable Feature Set (v0.1.0 → v1.0.0):**
  - Always-ready system tray daemon (close-to-tray, silent `--autostart`, single-instance guard, optional bottom-center **Floating Edge Dock Pill**).
  - Ergonomic capture (**Hold-to-Talk** / **Toggle**, `Esc` cancel, short-phrase fast path, synthesized `cpal` audio cues, silence warning, reactive waveform pill, selectable mic with fallback).
  - Power-user controls (custom **Per-App Formatting Rules**, **Local Offline STT** preset without API key requirement, **Edit Mode** with soft app-context hints, Personal Dictionary & Voice Snippets).
  - Differentiators (**Smart Diff Guard** + **Copy Raw Transcript** tray action, **Hinglish / Code-Switch Mode**, **Structured Output Templates**).
  - Zero-friction privacy (**3-Step Onboarding Wizard**, Windows Credential Manager storage, RAM-only audio & history, non-secret JSON backup/restore, in-app Diagnostics).

### Verification
- 33/33 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v0.9.0

Differentiating safety, multilingual code-switching, and structured dictation output while preserving Credential Manager hygiene, RAM-only audio capture, `Esc` cancel, Hold-to-Talk, silent `--autostart`, per-app rules, local offline STT, and non-secret config backups.

### What's New
- **Smart Diff Guard:** Detects dropped URLs, numbers, `camelCase`, and `snake_case` identifiers after Dictation LLM cleanup; emits `"AI edited key tokens — raw saved in tray"`, logs count only (no transcript text), and adds **Copy Raw Transcript** to the tray menu.
- **Hinglish / Code-Switch Mode:** Optional `hinglish_mode` (`"off"` | `"preserve"` | `"translate_en"`) in Settings → **General** to preserve English technical terms in Hinglish speech or translate spoken Hindi/Hinglish into crisp English prose.
- **Structured Output Templates:** Optional `output_template` (`"plain"` | `"bullets"` | `"commit_message"` | `"pr_summary"`) applied strictly to Dictation LLM cleanup (never Edit Mode).

### Verification
- 33/33 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v0.8.0

Power-user customization, offline independence, and optional mouse-driven dictation while preserving Credential Manager hygiene, in-memory audio capture, `Esc` cancel, Hold-to-Talk, silent `--autostart`, and non-secret config backups.

### What's New
- **Custom Per-App Formatting Rules:** Match foreground executables case-insensitively (e.g., `Code.exe`, `Discord.exe`) to apply `no_trailing_period`, `force_lowercase`, `skip_llm_cleanup`, and soft `style_hint` overrides; automatically included in non-secret Export/Import backups.
- **Local Offline STT Preset:** Loopback HTTP (`localhost` / `127.0.0.1` / `[::1]`) detection allows offline `whisper.cpp` / Faster-Whisper STT without a Credential Manager API key, plus a one-click **Use Local Whisper (Offline)** preset (`http://127.0.0.1:8080/v1`, `whisper-1`).
- **Optional Floating Edge Dock Pill:** Frameless, transparent, always-on-top, non-focusable bottom-center dock trigger (left-click toggles recording; double-click / right-click opens Settings), toggleable in Settings → **General**.

### Verification
- 31/31 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v0.7.0

Zero-friction first-run onboarding, subtle synthesized audio feedback, and safe non-secret config backup/restore while preserving Credential Manager hygiene, in-memory audio capture, `Esc` cancel, Hold-to-Talk, and silent `--autostart`.

### What's New
- **3-Step First-Run Onboarding Wizard:** Shown automatically when no STT API key is configured (and re-openable anytime from **Diagnostics**). Guides users through (1) **API Keys** saved directly to Windows Credential Manager, (2) **Microphone Test** with mic selector and live RMS level meter, and (3) **Try It Now** scratchpad with **Finish & Minimize to Tray**.
- **Synthesized Audio Cues:** Short (45–80ms) soft sine-wave chirps with smooth fade-in/out envelopes played non-blocking via `cpal` on `Start`, `Stop`, `Cancel`, and `Success` (paste); toggleable via `sound_cues_enabled` in Settings → **General**.
- **Non-Secret Config Export / Import:** One-click JSON backup (clipboard + download) and restore (paste or file picker) of preferences, Personal Dictionary, and Voice Snippets, with strict recursive rejection of secret-like keys.

### Verification
- 29/29 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v0.6.0

Always-ready Windows background daemon upgrade ensuring Flowing Pen stays quietly available in the system tray across window closes, reboots, and duplicate launches.

### What's New
- **Close-to-Tray:** Closing the Settings window hides it to the system tray while keeping global hotkeys active; tray menu features **Open Settings**, **Start/Stop Recording**, **Copy Last Dictation**, and **Quit** (`app.exit(0)`).
- **Silent Autostart (`--autostart`):** Windows Startup shortcut (`Flowing Pen.lnk`) passes `--autostart` so Flowing Pen boots invisibly into the system tray with hotkeys ready.
- **Single-Instance Guard:** `tauri-plugin-single-instance` prevents duplicate tray icons and restores/focuses the existing Settings window on second launch.

### Verification
- 27/27 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- Verified `--autostart` boots hidden in tray (`AUTOSTART_COUNT=1`) and second launch reuses the same PID and focuses the existing Settings window.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v0.5.0

Windows ergonomics and reliability upgrade adding Hold-to-Talk, soft Edit Mode app-context hints, and silence detection while preserving Credential Manager hygiene, in-memory audio capture, `Esc` cancel, and short-phrase fast path.

### What's New
- **Hold-to-Talk Mode:** Selectable `recording_mode: "hold"` alongside `"toggle"` in Settings → **General**. Holds to record and releases to transcribe, ignores auto-repeat `Pressed` events, and treats post-`Esc` `Released` as a safe no-op.
- **Edit Mode App-Context Hints:** Appends the detected foreground app category (`CodeTerminal`, `Chat`, `EmailPro`) as a soft formatting hint in Edit Mode without overriding `<instruction>` or introducing Dictation filler/self-correction rules or voice snippets.
- **Silence / No-Mic-Input Warning:** Tracks in-memory atomic `peak_rms` during capture, skips STT/LLM calls below `0.005`, logs `recording_skipped_silence`, and flashes an amber *"No mic input detected"* status pill for ~1.6s.

### Verification
- 26/26 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v0.4.0

Daily-use ergonomics upgrade adding instant cancel, faster short commands, and selectable microphones while preserving Credential Manager hygiene, in-memory audio capture, and Edit Mode isolation.

### What's New
- **`Esc` to Cancel Recording:** Temporary global `Escape` shortcut registered only while listening; stops capture, drops the in-memory audio buffer cleanly, resets `audio-level` to `0.0`, hides the pill, and skips STT/LLM requests.
- **Short-Phrase Fast Path:** Skips the LLM cleanup call on 1–4 word Dictation phrases while still expanding voice snippets deterministically and preserving `CodeTerminal` casing (never applied in Edit Mode).
- **Microphone Device Picker:** Lists available `cpal` input devices in Settings → **General** with persistent selection in `config.json` and graceful fallback to System Default if unplugged.

### Verification
- 25/25 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v0.3.0

A major UX, organization, and understanding upgrade bringing Flowing Pen closer to a polished desktop dictation app.

### What's New
- **4-Tab Settings UI:** Reorganized Settings into clean **General**, **Dictionary & Snippets**, **History**, and **Diagnostics** tabs.
- **Launch on Windows Startup:** Built-in Windows Startup toggle managing `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\Flowing Pen.lnk`.
- **Live Mic Check Bar:** Real-time RMS level meter inside **General** settings with *Too quiet* / *Good level* guidance.
- **Speech Language Selector:** Choose between English (`en`), Auto-detect (`auto`), and Hindi (`hi`) for Whisper transcription.
- **Smarter Dictation Cleanup:** Strips conversational fillers (*um, uh, er, like, you know*) and resolves inline self-corrections (*"meet at 3 PM—actually no, 4 PM"* → *"Meet at 4 PM."*) strictly in Dictation mode—never overriding Edit Mode instructions.
- **Pill Context Badge & Confirmation:** Floating status pill displays a compact `Code` / `Chat` / `Email` badge while `Listening…` (hidden for `General` / `Idle`) and flashes a brief green `✓ Pasted` confirmation (~700ms) after pasting.
- **In-App Diagnostics Panel:** Read-only status summary, Credential Manager presence check, recent `diagnostics.log` tail, and one-click **Copy Report** button.

### Verification
- 22/22 Rust unit tests passing; 0 warnings across `cargo check` and `tsc`.
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).

## Flowing Pen v0.2.0

A big UX and reliability pass bringing Flowing Pen closer to a seamless, local-first dictation workflow.

### What's New
- **25 Hz Reactive Waveform Pill:** Live RMS amplitude streaming animates the 7-bar status pill while listening (zero raw audio emitted over IPC) and resets cleanly when thinking/idle.
- **App-Aware Formatting:** Detects the active foreground executable via Win32 (`GetForegroundWindow` + process basename—never reads window titles) and tunes Dictation cleanup for `CodeTerminal`, `Chat`, and `EmailPro`.
- **Personal Dictionary & Voice Snippets:** Custom terms are passed directly to Whisper's `prompt` field for better spelling, and case-insensitive voice triggers expand deterministically in Dictation mode.
- **RAM-Only History + Copy Last Dictation:** Keeps the last 15 outputs strictly in memory (never written to disk or logs) with a **Copy Last Dictation** system tray action and a **Recent History (RAM only)** panel in Settings.
- **Dictation LLM Fallback:** If the LLM cleanup call fails during Dictation, Flowing Pen falls back to the raw Whisper transcript (with snippet expansion) so you don't lose what you said. Edit Mode still fails loudly instead of overwriting selected text.

### Fixes
- Forced `language: "en"` on STT requests to prevent random language hallucinations on quiet or short English clips.
- Raised LLM request timeout from 20s to 60s and added sanitized error classification (`timeout` / `connect` / `request` / `network`).

### Security & Hygiene
- API keys remain exclusively in Windows Credential Manager (`SECRET_FIELD_NAMES_FOUND: NONE` in `config.json`).
- 20/20 unit tests passing; 0 warnings across `cargo check` and `tsc`.
