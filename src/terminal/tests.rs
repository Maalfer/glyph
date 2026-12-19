use super::theme::ansi_color;
use super::*;
    #[test]
    fn decawm_off_overwrites_last_column() {
        let mut t = Terminal::new(5, 2);
        t.advance_bytes(b"\x1b[?7l"); // DECAWM off
        t.advance_bytes(b"ABCDEFG");
        let lines = t.visible_lines();
        let s: String = lines[0].0.iter().take(5).map(|c| c.c).collect();
        assert_eq!(s, "ABCDG");
    }

    #[test]
    fn cr_and_el_do_not_leave_garbled_tail() {
        let mut t = Terminal::new(20, 2);
        t.advance_bytes(b"Eliminando viejo...\r\x1b[KListo");
        let lines = t.visible_lines();
        let s: String = lines[0].0.iter().take(20).map(|c| c.c).collect();
        assert_eq!(&s[..5], "Listo");
        assert!(s[5..].trim().is_empty());
    }

    #[test]
    fn prints_basic_text() {
        let mut t = Terminal::new(10, 3);
        t.advance_bytes(b"hello");
        let lines = t.visible_lines();
        let s: String = lines[0].0.iter().map(|c| c.c).collect();
        assert!(s.starts_with("hello"));
        assert_eq!(t.cursor.col, 5);
        assert_eq!(t.cursor.row, 0);
    }

    #[test]
    fn osc9_9_sets_cwd() {
        let mut t = Terminal::new(10, 3);
        t.advance_bytes(b"\x1b]9;9;\"C:\\Users\\mario\\proyectos\"\x07");
        assert_eq!(t.cwd().as_deref(), Some("C:\\Users\\mario\\proyectos"));
        // Updating on cd: a new sequence replaces the previous one
        t.advance_bytes(b"\x1b]9;9;C:\\Windows\x1b\\");
        assert_eq!(t.cwd().as_deref(), Some("C:\\Windows"));
        assert_eq!(t.title, "Glyph Terminal");
    }

    #[test]
    fn osc7_file_uri_sets_cwd() {
        let mut t = Terminal::new(10, 3);
        #[cfg(windows)]
        {
            t.advance_bytes(b"\x1b]7;file:///C:/Users/mario%20t%C3%BA\x07");
            assert_eq!(t.cwd().as_deref(), Some("C:\\Users\\mario tú"));
            // UNC: file://server/share/x
            t.advance_bytes(b"\x1b]7;file://server/share/x\x1b\\");
            assert_eq!(t.cwd().as_deref(), Some("\\\\server\\share\\x"));
        }
        #[cfg(not(windows))]
        {
            // POSIX separators are preserved (they were being mangled to
            // backslashes, which broke cwd inheritance on macOS/Linux).
            t.advance_bytes(b"\x1b]7;file:///Users/mario%20t%C3%BA\x07");
            assert_eq!(t.cwd().as_deref(), Some("/Users/mario tú"));
            // localhost authority is treated as local
            t.advance_bytes(b"\x1b]7;file://localhost/tmp/x\x1b\\");
            assert_eq!(t.cwd().as_deref(), Some("/tmp/x"));
            // Remote authority: not a local directory, cwd is kept as-is
            t.advance_bytes(b"\x1b]7;file://server/share/x\x07");
            assert_eq!(t.cwd().as_deref(), Some("/tmp/x"));
        }
    }

    #[test]
    fn osc9_4_progress_is_not_cwd() {
        let mut t = Terminal::new(10, 3);
        t.advance_bytes(b"\x1b]9;4;1\x07");
        assert_eq!(t.cwd(), None);
    }

    #[test]
    fn newline_and_carriage_return() {
        let mut t = Terminal::new(10, 3);
        t.advance_bytes(b"hi\r\nthere");
        let l0: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        let l1: String = t.visible_lines()[1].0.iter().map(|c| c.c).collect();
        assert!(l0.starts_with("hi"));
        assert!(l1.starts_with("there"));
        assert_eq!(t.cursor.row, 1);
    }

    #[test]
    fn clear_resets_screen_and_cursor() {
        let mut t = Terminal::new(10, 3);
        t.advance_bytes(b"hello");
        t.scroll_view_up(0);
        t.clear();
        let l0: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        assert_eq!(l0, "          ");
        assert_eq!(t.cursor.row, 0);
        assert_eq!(t.cursor.col, 0);
        assert_eq!(t.scroll_offset, 0);
    }

    #[test]
    fn resize_keeps_content() {
        let mut t = Terminal::new(5, 2);
        t.advance_bytes(b"abc");
        t.resize(8, 3);
        let l0: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        assert!(l0.starts_with("abc"));
        assert_eq!(t.cols, 8);
        assert_eq!(t.rows, 3);
    }

    #[test]
    fn sgr_sets_truecolor_and_reset() {
        let mut t = Terminal::new(10, 2);
        t.advance_bytes(b"\x1b[38;2;1;2;3mA\x1b[0mB");
        let lines = t.visible_lines();
        let a = lines[0].0[0];
        let b = lines[0].0[1];
        assert_eq!(a.c, 'A');
        assert_eq!(a.fg, Color::rgb(1, 2, 3));
        assert_eq!(b.c, 'B');
        assert_eq!(b.fg, t.default_fg);
    }

    #[test]
    fn cursor_movement_csi() {
        let mut t = Terminal::new(10, 4);
        t.advance_bytes(b"\x1b[2;3H"); // row 2, col 3 (1-based)
        assert_eq!(t.cursor.row, 1);
        assert_eq!(t.cursor.col, 2);
    }

    #[test]
    fn sgr_colon_subparams_and_underline_off() {
        let mut t = Terminal::new(10, 2);
        // 38:2::10:20:30m + 4:3m (curly underline) + 4:0m (underline off without full reset)
        t.advance_bytes(b"\x1b[38:2::10:20:30;4:3mA\x1b[4:0mB");
        let row = &t.visible_lines()[0].0;
        assert_eq!(row[0].fg, Color::rgb(10, 20, 30));
        assert!(row[0].underline);
        assert!(!row[0].italic);
        assert_eq!(row[1].fg, Color::rgb(10, 20, 30));
        assert!(!row[1].underline);
    }

    #[test]
    fn modify_other_keys_and_kitty_do_not_corrupt_sgr_or_cursor() {
        let mut t = Terminal::new(20, 5);
        t.advance_bytes(b"\x1b[3;5H");
        t.advance_bytes(b"\x1b[>4;2m\x1b[?u\x1b[>5uA");
        assert_eq!(t.modify_other_keys, 2);
        assert_eq!(t.kitty_flags(), 5);
        // Cursor must stay at row 2, col 4 -> now col 5 after 'A'
        assert_eq!(t.cursor.row, 2);
        assert_eq!(t.cursor.col, 5);
        // A must not be underlined or dimmed by >4;2m
        let a = t.visible_lines()[2].0[4];
        assert_eq!(a.c, 'A');
        assert!(!a.underline);
        assert!(!a.dim);
        assert_eq!(t.responses, vec![b"\x1b[?0u".to_vec()]);
        t.advance_bytes(b"\x1b[<u");
        assert_eq!(t.kitty_flags(), 0);
    }

    #[test]
    fn osc_10_11_and_decrqm_and_osc52() {
        let mut t = Terminal::new(20, 4);
        t.apply_theme(&Theme::dracula());
        t.advance_bytes(b"\x1b]11;?\x07\x1b[?2026$p");
        assert!(t.responses.iter().any(|r| r.starts_with(b"\x1b]11;rgb:")));
        assert!(t.responses.iter().any(|r| r == b"\x1b[?2026;2$y"));

        // "hello" in base64 = "aGVsbG8="
        t.advance_bytes(b"\x1b]52;c;aGVsbG8=\x07");
        assert_eq!(t.clipboard_writes, vec!["hello".to_string()]);
    }

    #[test]
    fn synchronized_output_holds_snapshot_until_end() {
        let mut t = Terminal::new(10, 2);
        t.advance_bytes(b"first");
        t.advance_bytes(b"\x1b[?2026h\x1b[1;1Hsecond");
        let mid: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        assert!(mid.starts_with("first"));
        t.advance_bytes(b"\x1b[?2026l");
        let after: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        assert!(after.starts_with("second"));
    }

    // While a ?2026 snapshot is displayed, the painted cursor must come from
    // the snapshot: a TUI over SSH keeps repositioning the live parser cursor
    // across the screen mid-redraw, and painting it put the bar in the middle
    // of the text being rewritten.
    #[test]
    fn display_cursor_follows_sync_snapshot_then_live() {
        let mut t = Terminal::new(20, 4);
        t.advance_bytes(b"first");
        let live = (t.cursor.row, t.cursor.col);
        assert_eq!(live, (0, 5));

        // Sync starts and the app repositions the parser cursor elsewhere
        // (a TUI redrawing its screen): the displayed cursor must stay put.
        t.advance_bytes(b"\x1b[?2026h\x1b[3;5HXX");
        let d = t.display_cursor();
        assert_eq!((d.row, d.col), (0, 5));
        // The visible lines still show the snapshot; the cursor row reported
        // through visible_lines_ref must match it too.
        assert_eq!(
            t.visible_lines_ref()
                .iter()
                .position(|(_, is_cursor)| *is_cursor),
            Some(0)
        );

        // Sync ends: the live cursor is the truth again — 0-based row 2,
        // col 6 (cursor parked after "XX" written at 1-based row 3, col 5).
        t.advance_bytes(b"\x1b[?2026l");
        let d = t.display_cursor();
        assert_eq!((d.row, d.col), (2, 6));
    }

    #[test]
    fn wide_chars_and_variation_selectors_keep_alignment() {
        let mut t = Terminal::new(10, 2);
        // Rocket emoji (width 2) + variation selector (width 0) + '|'
        t.advance_bytes("🚀\u{fe0f}|".as_bytes());
        let row = &t.visible_lines()[0].0;
        assert_eq!(row[0].c, '🚀');
        assert_eq!(row[0].width, 2);
        assert_eq!(row[1].width, 0);
        assert_eq!(row[2].c, '|');
        assert_eq!(t.cursor.col, 3);
    }

    #[test]
    fn rep_and_ech_and_erase_clear_attributes() {
        let mut t = Terminal::new(10, 2);
        t.advance_bytes(b"\x1b[4;7m-\x1b[3b\x1b[0m\x1b[1;2H\x1b[2X");
        let row = &t.visible_lines()[0].0;
        assert_eq!(row[0].c, '-');
        assert_eq!(row[1].c, ' ');
        assert!(!row[1].underline);
        assert!(!row[1].inverse);
        assert_eq!(row[2].c, ' ');
        assert_eq!(row[3].c, '-');
    }

    // Regression: apt's fancy progress (PackageManagerFancy) reserves the last
    // screen row via a DECSTBM scroll region (ESC[0;<rows-1>r) that excludes it,
    // then redraws the bar on that row with ESC[<rows>;0f while relayed dpkg
    // lines ("Removing x...\n") scroll only the region above. The parser used to
    // scroll the whole screen whenever scroll_top == 0, dragging the pinned bar
    // up into the region and leaving a "staircase" of old bars behind.
    #[test]
    fn apt_fancy_progress_stays_pinned_with_partial_scroll_region() {
        let (cols, rows) = (40, 6);
        let mut t = Terminal::new(cols, rows);
        let green = ansi_color(2);

        // apt SetupTerminalScrollArea(rows): "\n" ESC7 ESC[0;<rows-1>r ESC8 ESC[1A
        t.advance_bytes(b"\n\x1b7\x1b[0;5r\x1b8\x1b[1A");
        assert_eq!((t.scroll_top, t.scroll_bottom), (0, 4));

        // Normal output; the last CRLF hits scroll_bottom and must scroll the
        // region only, leaving the reserved bottom row blank.
        t.advance_bytes(b"Reading package lists... Done\r\nThe following will be REMOVED:\r\n  liba libb libc\r\n(Reading database ...)\r\n");
        assert_eq!(t.scrollback.len(), 0); // partial region: no scrollback archive
        let last: String = t.visible_lines()[5].0.iter().map(|c| c.c).collect();
        assert!(last.trim().is_empty());

        // Repeated DrawStatusLine() + interleaved dpkg relay line per package
        // (relayed lines arrive as \r\n via the tty's ONLCR):
        // ESC7 ESC[6;0f ESC[42m "Progress: [ NN%]" ESC[49m " " bar "]" ESC8
        for (i, pct) in [10u8, 37, 53].iter().enumerate() {
            let nfill = (*pct as usize) * 20 / 100;
            let mut feed = String::from("\x1b7\x1b[6;0f\x1b[42m");
            feed.push_str(&format!("Progress: [{pct:>3}%]"));
            feed.push_str("\x1b[49m ");
            feed.push_str(&"\u{2588}".repeat(nfill));
            feed.push_str(&" ".repeat(20 - nfill));
            feed.push_str("]\x1b8");
            feed.push_str(&format!("rm pkg{i}\r\n"));
            t.advance_bytes(feed.as_bytes());
        }

        // The pinned bar survives the scrolling output and shows only the last
        // draw, starting at column 0.
        let l5: String = t.visible_lines()[5].0.iter().map(|c| c.c).collect();
        assert!(l5.starts_with("Progress: [ 53%]"), "got: {l5:?}");
        let green_cells: Vec<usize> = t.visible_lines()[5]
            .0
            .iter()
            .enumerate()
            .filter(|(_, c)| c.bg == green)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(green_cells.len(), "Progress: [ 53%]".len());
        assert_eq!(green_cells[0], 0);
        assert_eq!(green_cells[green_cells.len() - 1], green_cells.len() - 1);

        // No staircase: green progress cells appear on the pinned row only.
        for (i, (line, _)) in t.visible_lines().iter().enumerate() {
            if i == 5 {
                continue;
            }
            let greens = line.iter().filter(|c| c.bg == green).count();
            assert_eq!(greens, 0, "row {i} holds {greens} stale progress cells");
            let blocks = line.iter().filter(|c| c.c == '\u{2588}').count();
            assert_eq!(blocks, 0, "row {i} holds {blocks} stale bar blocks");
        }
    }

    #[test]
    fn partial_scroll_region_leaves_rows_below_untouched() {
        let mut t = Terminal::new(10, 5);
        t.advance_bytes(b"\x1b[4;1HAAA\x1b[5;1HBBB"); // markers below the region
        t.advance_bytes(b"\x1b[0;2r"); // region rows 0..=1, cursor homed
        t.advance_bytes(b"top\r\nmid\r\n"); // CRLF at scroll_bottom -> one region scroll
        assert_eq!(t.scrollback.len(), 0);
        let l0: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        let l1: String = t.visible_lines()[1].0.iter().map(|c| c.c).collect();
        let l3: String = t.visible_lines()[3].0.iter().map(|c| c.c).collect();
        let l4: String = t.visible_lines()[4].0.iter().map(|c| c.c).collect();
        assert!(l0.starts_with("mid"));
        assert!(l1.trim().is_empty());
        assert!(l3.starts_with("AAA"), "row below region was disturbed: {l3:?}");
        assert!(l4.starts_with("BBB"), "row below region was disturbed: {l4:?}");
    }

    #[test]
    fn el_after_cr_erases_line_including_colored_cells() {
        let mut t = Terminal::new(10, 2);
        t.advance_bytes(b"abcdef\x1b[42mGH\x1b[0m\r\x1b[K");
        let row = &t.visible_lines()[0].0;
        assert!(row.iter().all(|c| c.c == ' '));
        // EL must not leave stale background-colored cells behind
        assert!(row.iter().all(|c| c.bg == t.default_bg));
    }

    // xterm semantics: CR only moves the cursor, it never erases. A shorter
    // rewrite over a longer line keeps the old tail unless EL clears it.
    #[test]
    fn cr_shorter_rewrite_without_el_keeps_tail() {
        let mut t = Terminal::new(10, 2);
        t.advance_bytes(b"abcdefgh\rXY");
        let l0: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        assert!(l0.starts_with("XYcdefgh"), "got: {l0:?}");
    }

    #[test]
    fn cr_shorter_rewrite_with_el_erases_tail() {
        let mut t = Terminal::new(10, 2);
        t.advance_bytes(b"abcdefgh\rXY\x1b[K");
        let l0: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        assert!(l0.starts_with("XY"), "got: {l0:?}");
        assert!(l0[2..].chars().all(|c| c == ' '), "got: {l0:?}");
    }

    #[test]
    fn ed0_from_cursor_clears_rest_of_screen() {
        let mut t = Terminal::new(10, 5);
        t.advance_bytes(b"aaa\r\nbbb\r\nccc\r\nddd\r\neee");
        t.advance_bytes(b"\x1b[2;4H\x1b[J"); // row 2, col 4 (1-based)
        let lines = t.visible_lines();
        let l1: String = lines[1].0.iter().map(|c| c.c).collect();
        assert!(l1.starts_with("bbb"));
        assert!(l1[3..].chars().all(|c| c == ' '));
        for r in 2..5 {
            let l: String = lines[r].0.iter().map(|c| c.c).collect();
            assert!(l.trim().is_empty(), "row {r} not erased: {l:?}");
        }
    }

    // xterm semantics: a bare LF is an index (down one row, same column);
    // only CR (or CRLF via the tty's ONLCR) returns to column 0.
    #[test]
    fn bare_lf_keeps_column() {
        let mut t = Terminal::new(10, 3);
        t.advance_bytes(b"ab\ncd");
        let l0: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        let l1: String = t.visible_lines()[1].0.iter().map(|c| c.c).collect();
        assert!(l0.starts_with("ab"));
        assert_eq!(l1[2..4].to_string(), "cd");
        assert_eq!(t.cursor.col, 4);
    }

    // EL/ED must not leave orphan wide-char spacer cells ("invisible ghosts").
    #[test]
    fn el_clears_wide_char_without_ghost_spacer() {
        let mut t = Terminal::new(10, 2);
        t.advance_bytes("好".as_bytes()); // wide char at cols 0-1
        t.advance_bytes(b"\r\x1b[K");
        let row = &t.visible_lines()[0].0;
        assert!(row.iter().all(|c| c.c == ' '));
        assert!(row.iter().all(|c| c.width == 1), "orphan spacer left behind");
        let mut t2 = Terminal::new(10, 2);
        t2.advance_bytes("好".as_bytes());
        t2.advance_bytes(b"\r\x1b[2X");
        let row2 = &t2.visible_lines()[0].0;
        assert!(row2.iter().all(|c| c.width == 1));
    }

    // Reproduces apt's fancy progress (Dpkg::Progress-Fancy) byte stream:
    // DECSTBM reserves the last row for the bar, dpkg "Setting up" lines scroll
    // above it, and the bar is redrawn in place via CUP + DECSC/DECRC.
    #[test]
    fn apt_fancy_progress_keeps_bar_on_last_row() {
        let cols = 80usize;
        let rows = 10usize;
        let mut t = Terminal::new(cols, rows);

        let progress_str_len = "Progress: [ XX%]".len();
        let bar_total = cols - 4 - progress_str_len; // apt: columns - padding(4) - len(progress)
        let bar_size = bar_total - 2; // without "[" and "]"

        // SetupTerminalScrollArea: "\n", DECSC, DECSTBM 0;rows-1, DECRC, CUU 1
        let mut buf = format!("\n\x1b7\x1b[0;{}r\x1b8\x1b[1A", rows - 1).into_bytes();

        for i in 0..25u32 {
            // dpkg status line relayed by apt (ONLCR turns LF into CRLF)
            buf.extend_from_slice(format!("Setting up pkg{} (1.0-1)...\r\n", i).as_bytes());
            // apt DrawStatusLine
            let pct = i * 4;
            let done = ((pct as f32 / 100.0) * bar_size as f32).floor() as usize;
            let bar = format!(
                "[{}{}]",
                "█".repeat(done),
                "░".repeat(bar_size - done)
            );
            buf.extend_from_slice(
                format!(
                    "\x1b7\x1b[{};0f\x1b[42m\x1b[30mProgress: [{:3}%]\x1b[49m\x1b[39m {} \x1b8",
                    rows, pct, bar
                )
                .as_bytes(),
            );
        }
        t.advance_bytes(&buf);

        let lines = t.visible_lines();
        for (r, (cells, _)) in lines.iter().enumerate() {
            let s: String = cells.iter().map(|c| c.c).collect();
            println!("row {:2}: {}", r, s.trim_end());
            if r < rows - 1 {
                assert!(
                    !s.contains('█') && !s.contains("Progress"),
                    "row {r} leaked progress bar content: {s:?}"
                );
            }
        }
        let last: String = lines[rows - 1].0.iter().map(|c| c.c).collect();
        assert!(
            last.starts_with("Progress: [ 96%]"),
            "last row must hold the live bar, got: {last:?}"
        );
        // The very last dpkg line scrolled up into the region
        let row7: String = lines[rows - 3].0.iter().map(|c| c.c).collect();
        assert!(
            row7.starts_with("Setting up pkg24"),
            "latest Setting up line should sit right above the bar, got: {row7:?}"
        );
    }

    #[test]
    fn combining_mark_attaches_to_previous_cell() {
        // Decomposed sequence "e + combining acute + x": the mark must
        // ride along on the 'e' cell instead of being dropped, and the
        // following character must stay in the next cell.
        let mut t = Terminal::new(10, 3);
        t.advance_bytes("e\u{301}x".as_bytes());
        let lines = t.visible_lines();
        let row = &lines[0].0;
        assert_eq!(row[0].c, 'e');
        assert_eq!(row[0].combining, Some('\u{301}'));
        assert_eq!(row[1].c, 'x');
        assert_eq!(row[1].combining, None);
        let mut text = String::new();
        row[0].push_text(&mut text);
        assert_eq!(text, "e\u{301}");

        // A mark with nothing before it (line start) is dropped, not
        // attached to a blank or panicking on column 0.
        let mut t2 = Terminal::new(10, 3);
        t2.advance_bytes("\u{301}z".as_bytes());
        let lines2 = t2.visible_lines();
        let row2 = &lines2[0].0;
        assert_eq!(row2[0].c, 'z');
        assert_eq!(row2[0].combining, None);

        // Variation selector after an emoji symbol is kept on its cell.
        let mut t3 = Terminal::new(10, 3);
        t3.advance_bytes("\u{2764}\u{FE0F}!".as_bytes());
        let lines3 = t3.visible_lines();
        let row3 = &lines3[0].0;
        assert_eq!(row3[0].c, '\u{2764}');
        assert_eq!(row3[0].combining, Some('\u{FE0F}'));
    }

    #[test]
    fn osc133_marks_prompt_cells() {
        // A .. B zone: prompt chars are flagged, typed command is not.
        let mut t = Terminal::new(40, 3);
        t.advance_bytes("\x1b]133;A\x07mario@host $ \x1b]133;B\x07ls -la".as_bytes());
        let lines = t.visible_lines();
        let row = &lines[0].0;
        let text: String = row.iter().take(13).map(|c| c.c).collect();
        assert_eq!(text, "mario@host $ ");
        assert!(row[..13].iter().all(|c| c.prompt), "prompt cells flagged");
        assert_eq!(row[13].c, 'l');
        assert!(!row[13].prompt, "command cells not flagged");
        // C (output start) also leaves the prompt zone.
        t.advance_bytes(b"\x1b]133;C\x07out");
        let lines = t.visible_lines();
        assert!(!lines[0].0[14].prompt);
    }

    #[test]
    fn ed3_clears_scrollback_and_returns_to_live_view() {
        let mut t = Terminal::new(10, 3);
        for i in 0..20 {
            let line = format!("line{i}\r\n");
            t.advance_bytes(line.as_bytes());
        }
        // Scroll up into the history, then let an app send ED 3 ("clear"
        // with scrollback erase): the cleared screen is the live view, so
        // the scroll offset must reset or the viewport renders blanks.
        t.scroll_view_up(2);
        assert!(t.scroll_offset > 0);
        t.advance_bytes(b"\x1b[3J");
        assert!(t.scrollback.is_empty());
        assert_eq!(t.scroll_offset, 0);
    }

    #[test]
    fn decstbm_accepts_one_row_region() {
        let mut t = Terminal::new(10, 5);
        t.advance_bytes(b"\x1b[3;3r");
        assert_eq!(t.scroll_top, 2);
        assert_eq!(t.scroll_bottom, 2);
        // LF at the bottom of a 1-line region scrolls just that row; with
        // the region rejected the LF scrolled the whole screen instead.
        t.advance_bytes(b"\x1b[3;3Hx\r\ny");
        assert!(t.screen[0].iter().all(|c| c.c == ' '));
        assert!(t.screen[3].iter().all(|c| c.c == ' '));
        assert_eq!(t.screen[2][0].c, 'y');
        assert_eq!(t.cursor.row, 2);
    }
