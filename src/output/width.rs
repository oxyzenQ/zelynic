// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Terminal display-width measurement and budgeting (NIGHT-lts-1)
//! — the one canonical place a label's RENDERED width is decided.
//!
//! The residual untrusted-input class of the cybersecurity-1
//! family: the sanitizer closed escape-byte injection (a comm can
//! no longer smuggle control sequences), but CJK and fullwidth
//! glyphs render TWO terminal columns per char, and every width
//! decision in the crate counted CHARS. A prctl-set comm like a
//! five-ideograph name — or an honest one: CJK app names are real
//! on real desktops — sat inside every char budget while painting
//! twice it, denting the eagle-eyes right rail and shifting the
//! report tables' columns. The measurement below is the pragmatic
//! wcwidth subset the label column needs, not a typography engine:
//! wide East Asian ranges count 2, combining marks and
//! zero-width joiners count 0, everything else counts 1 (the
//! ellipsis included).
//!
//! Routing discipline (the "one acquisition path per resource"
//! invariant): border.rs's `fit` — the last defense before the
//! rails — measures here; render.rs's `truncate_label` and
//! `title_bar` budget here; the eagle row's label cell and the
//! list-apps comm column pad through [`pad_to_width`] here. A
//! future surface that renders untrusted text measures the same
//! way, not its own.

// NON_LATIN_FIXTURE: the CJK rows in the tests below are runtime
// width-measurement coverage, not prose (scripts/gates/
// check-language.sh exemption — the same marker sanitize.rs carries).

/// The display width of one character: the pragmatic wcwidth.
///
/// Wide (2 columns): Hangul (Jamo, syllables, Ext-A), Hiragana,
/// Katakana, CJK radicals/punctuation/symbols, CJK Unified
/// Ideographs and Extension A, Yi, CJK Compatibility Ideographs,
/// vertical and compatibility forms, fullwidth punctuation,
/// fullwidth forms, fullwidth signs — the ranges a process name
/// or an endpoint label can realistically carry.
///
/// Zero (0 columns): combining diacriticals, zero-width
/// space/joiner/non-joiner, BOM/dirmarks, the bidi
/// embedding/override/isolate family, variation selectors — they
/// stack onto the preceding cell or carry no glyph of their own.
/// night-hunt-40 (white-hat extension): the bidi family
/// U+202A..=U+202E (LRE, RLE, PDF, LRO, RLO) and
/// U+2066..=U+2069 (LRI, RLI, FSI, PDI) and the BOM-as-ZWNBSP
/// U+FEFF were missing from the zero-width list — they fell
/// through to the default 1-column arm, so a comm carrying an RLO
/// measured one extra column per bidi char and the label column
/// padding over-painted. The fix mirrors the wcwidth spec (all
/// Cf-format characters that claim no terminal cell). The
/// sanitize_comm choke point strips these from any label that
/// reaches a width call, so this is defense-in-depth — but a
/// caller that bypasses sanitize and measures raw /proc bytes
/// would otherwise still miscount.
///
/// Everything else measures 1, including `…` (the truncation
/// ellipsis) and every ASCII printable — the dominant case, kept
/// on the fast path.
#[inline]
#[must_use]
pub fn char_width(c: char) -> usize {
    let cp = c as u32;
    // The hot-path fast return: everything below the first
    // zero-width class (combining diacritics, U+0300) is width 1 —
    // ASCII and all the Latin/Greek/Cyrillic tables the monitor's
    // own furniture (digits, SI units, box drawing) lives in. One
    // compare for the glyphs that dominate every frame (the fit()
    // loop calls this per visible char per row; the bench showed the
    // per-call range checks as a measurable render-throughput cost).
    if cp < 0x0300 {
        return 1;
    }
    if matches!(cp,
        0x0300..=0x036F       // combining diacriticals
        | 0x200B..=0x200F     // zero-width space, joiners, marks
        | 0x202A..=0x202E     // bidi embedding/override (LRE, RLE, PDF, LRO, RLO)
        | 0x2060..=0x2064     // word joiner, invisible ops
        | 0x2066..=0x2069     // bidi isolate (LRI, RLI, FSI, PDI)
        | 0xFE00..=0xFE0F     // variation selectors
        | 0xFEFF             // BOM / zero-width no-break space
    ) {
        return 0;
    }
    if matches!(cp,
        0x1100..=0x115F       // Hangul Jamo
        | 0x2E80..=0x303E     // CJK radicals, Kangxi, symbols, punctuation
        | 0x3041..=0x33FF     // Hiragana, Katakana, CJK compatibility
        | 0x3400..=0x4DBF     // CJK Unified Ideographs Extension A
        | 0x4E00..=0x9FFF     // CJK Unified Ideographs
        | 0xA000..=0xA4CF     // Yi syllables and radicals
        | 0xA960..=0xA97F     // Hangul Jamo Extension A
        | 0xAC00..=0xD7A3     // Hangul syllables
        | 0xF900..=0xFAFF     // CJK Compatibility Ideographs
        | 0xFE10..=0xFE19     // vertical forms
        | 0xFE30..=0xFE6F     // CJK compatibility forms
        | 0xFF01..=0xFF60     // fullwidth punctuation and letters
        | 0xFFE0..=0xFFE6     // fullwidth signs
    ) {
        return 2;
    }
    1
}

/// The rendered width of a string in terminal columns — the sum of
/// [`char_width`] over its chars. Escape sequences are NOT this
/// function's business: its callers measure already-composed
/// content (the border's `fit` walks escapes separately, and the
/// sanitizer guarantees no escape reaches a label).
#[inline]
#[must_use]
pub fn display_width(s: &str) -> usize {
    s.chars().map(char_width).sum()
}

/// Fit a string into a display-column budget, truncating with an
/// ellipsis when it does not fit: the budget counts RENDERED
/// columns, so a five-ideograph name (10 columns) fits a 6-column
/// budget as two ideographs plus `…` (5 columns). A string that
/// already fits returns unchanged — the fast path for the ASCII
/// names that dominate every host.
#[must_use]
pub fn fit_to_width(s: &str, w: usize) -> String {
    if display_width(s) <= w {
        return s.to_string();
    }
    if w == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut used = 0usize;
    for c in s.chars() {
        let cw = char_width(c);
        if used + cw > w - 1 {
            break;
        }
        out.push(c);
        used += cw;
    }
    out.push('…');
    out
}

/// Fit AND pad: [`fit_to_width`] plus trailing spaces so the result
/// renders exactly `w` columns — the width-aware replacement for
/// `format!("{:<w$}")` whenever the cell holds untrusted text (a
/// char-padded CJK label pads by the char shortfall while painting
/// the full column width, pushing every following cell of the row
/// out of column). The common already-fits case is ONE measuring
/// scan (the row renderer's per-frame hot path — the bench showed
/// the naive fit-then-measure pair as real render-throughput cost).
#[must_use]
pub fn pad_to_width(s: &str, w: usize) -> String {
    let mut width = 0usize;
    let mut over = false;
    for c in s.chars() {
        // The ASCII fast path inline (the row renderer calls this
        // per label per frame; char_width stays the authority for
        // the ranges above the boundary).
        width += if (c as u32) < 0x0300 {
            1
        } else {
            char_width(c)
        };
        if width > w {
            over = true;
            break;
        }
    }
    if !over {
        let mut out = String::with_capacity(s.len() + (w - width));
        out.push_str(s);
        out.push_str(&" ".repeat(w - width));
        return out;
    }
    let mut out = fit_to_width(s, w);
    let used = display_width(&out);
    if used < w {
        out.push_str(&" ".repeat(w - used));
    }
    out
}

// ── the pooled twins (night-frontier-Z4) ─────────────────────────
// The frame pool's writers: the same walks and the same bytes the
// owned forms return, appended to a caller-owned String instead of
// allocating one. The delegation keeps one measuring law per cell —
// the owned form is the into-form's first consumer, not a second
// implementation to drift.

/// The pooled twin of [`fit_to_width`]: appends the same bytes to
/// `out` (verbatim on the fast path, the boundary walk plus the
/// ellipsis on the truncation path).
// Same ebpf gate as the frame tree — its only callers.
#[cfg(feature = "ebpf")]
pub fn fit_to_width_into(s: &str, w: usize, out: &mut String) {
    if display_width(s) <= w {
        out.push_str(s);
        return;
    }
    if w == 0 {
        return;
    }
    let mut used = 0usize;
    for c in s.chars() {
        let cw = char_width(c);
        // `w >= 1` here (the zero guard above), so `w - 1` cannot
        // underflow — the same boundary the owned form walks.
        if used + cw > w - 1 {
            break;
        }
        out.push(c);
        used += cw;
    }
    out.push('…');
}

// ── the colored-line twins (night-ux-5, Shape B) ────────────────────────────
//
// The status frame's lines arrive ALREADY COLORED — the pure renderers
// (display_lines.rs) wrap each line in its tier's escape before the frame
// assembly sees it. [`display_width`] is not that function's business (its
// doc says so), but the frame law needs the same measurement over a line
// that carries an escape prefix and the layer's bare-ESC reset: these two
// walk the escapes the eagle border's own `fit` walks (render/border.rs —
// escapes copy through whole and claim zero columns, visible glyphs count
// by [`char_width`]), so the frame and the border answer to one width
// family. The same routing discipline holds: a future surface that fits
// colored lines measures here, not its own.

/// The rendered width of an already-colored line: escape sequences
/// ride free (copied, never counted), visible glyphs count by
/// [`char_width`]. The layer spells escapes two ways — a full SGR
/// open (`ESC [ ... m`) and the bare-ESC reset (`color::reset()`) —
/// the walk consumes the open through its terminating `m` and the
/// reset as the one invisible byte it is, so a line's tail after
/// its own reset (the frame's pad spaces) measures again.
#[must_use]
pub fn colored_display_width(s: &str) -> usize {
    let mut width = 0usize;
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\x1b' {
            // The escape class the sanitizer already narrowed to two
            // spellings: the SGR open (through its `m`) and the
            // bare-ESC reset (one byte, nothing to skip). The probe
            // PEEKS — a consumed non-`[` byte after the reset is
            // visible content, never sequence furniture.
            if it.peek() == Some(&'[') {
                it.next();
                for n in it.by_ref() {
                    if n == 'm' {
                        break;
                    }
                }
            }
            continue;
        }
        width += if (c as u32) < 0x0300 {
            1
        } else {
            char_width(c)
        };
    }
    width
}

/// The colored twin of [`fit_to_width`]: fit an already-colored line
/// to `w` rendered columns, truncating with an ellipsis when it does
/// not fit. Escapes copy through whole (never cut mid-sequence); a
/// cut that drops the line's trailing reset re-closes the color with
/// the layer's own bare-ESC spelling, so a truncated line can never
/// bleed its tier into the lines below it.
#[must_use]
pub fn fit_colored_to_width(s: &str, w: usize) -> String {
    if colored_display_width(s) <= w {
        return s.to_string();
    }
    if w == 0 {
        return String::new();
    }
    let mut out = String::with_capacity(s.len());
    let mut visible = 0usize;
    let mut seen_escape = false;
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\x1b' {
            seen_escape = true;
            out.push(c);
            // The SGR open copies through its `m`; the bare-ESC
            // reset copies as the one byte it is (the peek keeps a
            // visible byte after the reset out of the sequence).
            if it.peek() == Some(&'[') {
                it.next();
                out.push('[');
                for n in it.by_ref() {
                    out.push(n);
                    if n == 'm' {
                        break;
                    }
                }
            }
            continue;
        }
        let cw = if (c as u32) < 0x0300 {
            1
        } else {
            char_width(c)
        };
        // One column reserved for the ellipsis — the same budget
        // law [`fit_to_width`] renders by.
        if visible + cw > w - 1 {
            break;
        }
        out.push(c);
        visible += cw;
    }
    out.push('…');
    if seen_escape && !out.ends_with('\x1b') {
        out.push('\x1b');
    }
    out
}

/// The colored twin of [`pad_to_width`]: fit ([`fit_colored_to_width`])
/// AND pad so the line renders exactly `w` columns — the frame's one
/// straight right edge. Pad spaces land AFTER the line's own reset
/// (plain, uncolored), the border's fit shape.
#[must_use]
pub fn pad_colored_to_width(s: &str, w: usize) -> String {
    let width = colored_display_width(s);
    if width >= w {
        return fit_colored_to_width(s, w);
    }
    let mut out = String::with_capacity(s.len() + (w - width));
    out.push_str(s);
    out.push_str(&" ".repeat(w - width));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Width classes: ASCII 1, ideographs 2, combining 0 — the
    /// pragmatic wcwidth contract the label column budgets by.
    #[test]
    fn width_classes() {
        assert_eq!(display_width("brave"), 5);
        assert_eq!(
            display_width("谷歌浏览器"),
            10,
            "five ideographs, ten columns"
        );
        assert_eq!(
            display_width("ｂｒａｖｅ"),
            10,
            "fullwidth letters render double"
        );
        assert_eq!(
            display_width("e\u{301}"),
            1,
            "combining mark stacks, claims no cell"
        );
        assert_eq!(display_width("…"), 1);
        assert_eq!(display_width(""), 0);
    }

    /// fit_to_width truncates by RENDERED columns, not chars: the
    /// honest-ASCII fast path is byte-stable, the CJK name degrades
    /// to whole ideographs plus the ellipsis inside the budget.
    #[test]
    fn fit_budgets_rendered_columns() {
        assert_eq!(fit_to_width("firefox", 10), "firefox");
        assert_eq!(fit_to_width("firefox", 3), "fi…");
        // 10-column name into 6: two ideographs (4) + ellipsis (1).
        assert_eq!(fit_to_width("谷歌浏览器", 6), "谷歌…");
        // Degenerate budgets stay total.
        assert_eq!(fit_to_width("anything", 0), "");
        assert_eq!(fit_to_width("", 4), "");
    }

    /// pad_to_width lands exactly on the budget in rendered
    /// columns — the char-padding drift (`{:<w$}` pads the char
    /// shortfall while the glyphs paint full width) is the bug this
    /// replaces, pinned as the regression shape.
    #[test]
    fn pad_lands_on_the_rendered_budget() {
        assert_eq!(pad_to_width("ab", 5), "ab   ");
        assert_eq!(display_width(&pad_to_width("谷歌", 9)), 9);
        // The pre-fix shape: format!("{:<4}", "谷歌") renders 4+2
        // columns (2 glyphs + 2 pad) — pad_to_width renders exactly 4.
        assert_eq!(display_width(&pad_to_width("谷歌", 4)), 4);
        // Over-budget degrades through the ellipsis then pads.
        assert_eq!(display_width(&pad_to_width("谷歌浏览器", 6)), 6);
    }

    /// night-hunt-40 white-hat: the bidi embedding/override/isolate
    /// family and the BOM-as-ZWNBSP carry no glyph of their own —
    /// wcwidth gives them 0, and the label-column budget must agree.
    /// Pre-fix they fell through to the default 1-column arm, so a
    /// comm carrying an RLO measured one extra column per bidi char
    /// and the label column padding over-painted by N columns for N
    /// bidi chars in the label. The sanitize_comm choke point
    /// strips these from any label that reaches a width call, so
    /// this is defense-in-depth — but a caller that bypasses
    /// sanitize and measures raw /proc bytes would otherwise still
    /// miscount. Both the per-char and per-string APIs are pinned.
    #[test]
    fn bidi_format_chars_claim_zero_columns() {
        // The embedding/override family U+202A..=U+202E.
        assert_eq!(char_width('\u{202A}'), 0); // LRE
        assert_eq!(char_width('\u{202B}'), 0); // RLE
        assert_eq!(char_width('\u{202C}'), 0); // PDF
        assert_eq!(char_width('\u{202D}'), 0); // LRO
        assert_eq!(char_width('\u{202E}'), 0); // RLO
        // The isolate family U+2066..=U+2069.
        assert_eq!(char_width('\u{2066}'), 0); // LRI
        assert_eq!(char_width('\u{2067}'), 0); // RLI
        assert_eq!(char_width('\u{2068}'), 0); // FSI
        assert_eq!(char_width('\u{2069}'), 0); // PDI
        // BOM-as-ZWNBSP (not at start of text).
        assert_eq!(char_width('\u{FEFF}'), 0); // ZWNBSP
        // The realistic Trojan-Source comm: four ASCII chars + RLO +
        // three ASCII chars = 7 columns (the RLO claims none).
        assert_eq!(display_width("evil\u{202E}nwp"), 7);
    }

    /// The colored twins (night-ux-5, Shape B): escapes claim zero
    /// columns, the ellipsis cut re-closes an open color with the
    /// layer's bare-ESC reset, and the pad lands past the reset —
    /// the frame's lines measure, cut, and pad by VISIBLE width
    /// whatever tier they wear.
    #[test]
    fn colored_lines_measure_cut_and_pad_by_visible_width() {
        let open = "\x1b[38;2;168;85;247m";
        let esc = "\x1b";
        let line = format!("{open}  allowed / dropped{esc}");
        // The SGR prefix and the bare-ESC reset claim nothing.
        assert_eq!(colored_display_width(&line), 19);
        // Cut inside the visible text: budget 10 -> 9 glyphs + '…',
        // the open SGR copied whole, the color re-closed.
        let cut = fit_colored_to_width(&line, 10);
        assert_eq!(colored_display_width(&cut), 10);
        assert!(cut.starts_with(open));
        assert!(cut.ends_with("…\x1b"));
        // A line that fits passes through byte-identical.
        assert_eq!(fit_colored_to_width(&line, 19), line);
        assert_eq!(fit_colored_to_width(&line, 40), line);
        // Pad lands exactly on the budget, spaces after the reset.
        let padded = pad_colored_to_width(&line, 30);
        assert_eq!(colored_display_width(&padded), 30);
        assert!(padded.starts_with(&line));
        assert!(padded[line.len()..].chars().all(|c| c == ' '));
        // A CJK-visible colored line measures 2 per glyph.
        let cjk = format!("{open}谷歌{esc}");
        assert_eq!(colored_display_width(&cjk), 4);
        assert_eq!(colored_display_width(&pad_colored_to_width(&cjk, 9)), 9);
    }
}
