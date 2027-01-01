use super::*;

impl<'a> Lexer<'a> {
    #[cfg(test)]
    pub(super) fn read_heredoc(&mut self, delimiter: &str, strip_tabs: bool) -> HeredocRead {
        self.read_heredoc_with_quoting(delimiter, strip_tabs, false)
    }

    /// Read here document content until the delimiter line is found
    pub(in crate::parser) fn read_heredoc_with_quoting(
        &mut self,
        delimiter: &str,
        strip_tabs: bool,
        quoted: bool,
    ) -> HeredocRead {
        if self.reinject_tail_is_plain && self.reinject_buf.back() == Some(&'\n') {
            return self.read_heredoc_keeping_plain_tail(delimiter, strip_tabs, quoted);
        }

        // Save rest of current line (after the delimiter token on the command line).
        // For `cat <<EOF | sort`, this captures ` | sort` so the parser can
        // tokenize the pipe and subsequent command after the heredoc body.
        //
        // Quoted strings may span multiple lines (e.g., `cat <<EOF; echo "two\nthree"`),
        // so we track quoting state and continue across newlines until quotes close.
        let mut rest_of_line = String::with_capacity(32);
        let rest_of_line_start = self.current_position();
        let mut in_double_quote = false;
        let mut in_single_quote = false;
        let mut in_comment = false;
        let mut saw_non_whitespace_tail = false;
        let mut consecutive_backslashes = 0usize;
        let mut previous_tail_char = None;
        while let Some(ch) = self.peek_char() {
            self.advance();
            if in_comment {
                if ch == '\n' {
                    break;
                }
                rest_of_line.push(ch);
                previous_tail_char = Some(ch);
                continue;
            }
            if ch == '#'
                && !in_single_quote
                && !in_double_quote
                && self.comments_enabled()
                && heredoc_tail_hash_starts_comment(previous_tail_char)
            {
                in_comment = true;
                rest_of_line.push(ch);
                previous_tail_char = Some(ch);
                consecutive_backslashes = 0;
                continue;
            }
            let backslash_continues_line = ch == '\\'
                && !in_single_quote
                && self.peek_char() == Some('\n')
                && (saw_non_whitespace_tail || self.heredoc_tail_line_join_stays_in_tail())
                && consecutive_backslashes.is_multiple_of(2);
            if backslash_continues_line {
                // Look ahead only once across a chain of blank continuations.
                saw_non_whitespace_tail = true;
                rest_of_line.push(ch);
                rest_of_line.push('\n');
                self.advance();
                consecutive_backslashes = 0;
                continue;
            }
            if ch == '\n' && !in_double_quote && !in_single_quote {
                break;
            }
            if ch == '"' && !in_single_quote {
                in_double_quote = !in_double_quote;
            } else if ch == '\'' && !in_double_quote {
                in_single_quote = !in_single_quote;
            } else if ch == '\\' && in_double_quote {
                // Escaped char inside double quotes — skip the next char too
                rest_of_line.push(ch);
                if let Some(next) = self.peek_char() {
                    rest_of_line.push(next);
                    self.advance();
                }
                continue;
            }
            rest_of_line.push(ch);
            if !ch.is_whitespace() {
                saw_non_whitespace_tail = true;
            }
            if ch == '\\' && !in_single_quote {
                consecutive_backslashes += 1;
            } else {
                consecutive_backslashes = 0;
            }
            previous_tail_char = Some(ch);
        }

        let (content, content_span) = self.read_heredoc_body(delimiter, strip_tabs, quoted);

        // Re-inject the command-line tail so subsequent same-line tokens (pipes,
        // redirects, command words, additional heredocs) stay visible to the
        // parser. Always replay a terminating newline so parsing stops before
        // tokens that originally lived on later source lines, like `}` or `do`.
        //
        // An earlier heredoc's tail can run past its own line (for example an
        // unbalanced quote swallows the rest of the file), so this body may
        // have been read out of that replay without draining it. The leftover
        // replay text follows this body, so it belongs after this tail, and
        // the pending resume offset still marks where the source cursor is.
        let post_heredoc_offset = self.offset;
        self.offset = rest_of_line_start.offset();
        let leftover_replay = std::mem::take(&mut self.reinject_buf);
        self.reinject_tail_is_plain =
            leftover_replay.is_empty() && !rest_of_line.contains(['"', '\'', '\\', '#']);
        for ch in rest_of_line.chars() {
            self.reinject_buf.push_back(ch);
        }
        self.reinject_buf.push_back('\n');
        if leftover_replay.is_empty() {
            self.reinject_resume_offset = Some(post_heredoc_offset);
        } else {
            self.reinject_buf.extend(leftover_replay);
        }

        HeredocRead {
            content,
            content_span,
        }
    }

    /// Read a heredoc whose command-line tail is entirely in a plain replay
    /// buffer, as happens for the second and later heredocs on one line.
    ///
    /// Scanning a plain tail stops at the buffer's final newline, and the
    /// scanned text would be replayed again unchanged, so leave the buffer in
    /// place instead of copying it once per heredoc.
    fn read_heredoc_keeping_plain_tail(
        &mut self,
        delimiter: &str,
        strip_tabs: bool,
        quoted: bool,
    ) -> HeredocRead {
        let rest_of_line_start = self.current_position();
        let tail = std::mem::take(&mut self.reinject_buf);
        // With the replay buffer set aside, continue from the source cursor.
        self.sync_offset_to_cursor();

        let (content, content_span) = self.read_heredoc_body(delimiter, strip_tabs, quoted);

        let post_heredoc_offset = self.offset;
        self.offset = rest_of_line_start.offset();
        self.reinject_buf = tail;
        self.reinject_resume_offset = Some(post_heredoc_offset);

        HeredocRead {
            content,
            content_span,
        }
    }

    fn read_heredoc_body(
        &mut self,
        delimiter: &str,
        strip_tabs: bool,
        quoted: bool,
    ) -> (String, Span) {
        let mut content = String::with_capacity(64);
        let mut current_line = String::with_capacity(64);
        // If we just drained a heredoc replay buffer (for example when multiple
        // heredocs share one command line), resume tracking from the true cursor
        // position before we measure the body span.
        self.sync_offset_to_cursor();
        let content_start = self.current_position();
        let mut matcher = HeredocMatcher::new(self.heredoc_dialect, delimiter, strip_tabs, quoted);
        let mut raw_start = 0;
        let mut current_line_start = content_start;
        let content_end;

        // Read lines until we find the delimiter
        loop {
            if self.reinject_buf.is_empty() {
                // When the body reading drains a reinject buffer (from a
                // previous heredoc on the same command line), the virtual
                // offset drifts away from the cursor. Snap it back before
                // any source-based work so spans and `post_heredoc_offset`
                // stay within bounds.
                self.sync_offset_to_cursor();
                let rest = self.cursor.rest();
                if rest.is_empty() {
                    content_end = self.current_position();
                    break;
                }

                let line_len = self.cursor.find_byte(b'\n').unwrap_or(rest.len());
                let line = &rest[..line_len];
                let has_newline = line_len < rest.len();

                if matcher.matches(line, has_newline) {
                    content.truncate(raw_start);
                    content_end = current_line_start;
                    self.consume_source_bytes(line_len);
                    if has_newline {
                        self.consume_ascii_chars(1);
                    }
                    break;
                }

                content.push_str(line);
                self.consume_source_bytes(line_len);

                if has_newline {
                    self.consume_ascii_chars(1);
                    content.push('\n');
                    if matcher.joined.is_none() {
                        current_line_start = self.current_position();
                        raw_start = content.len();
                    }
                    continue;
                }

                content_end = self.current_position();
                break;
            }

            match self.peek_char() {
                Some('\n') => {
                    self.advance();
                    // Check if current line matches delimiter
                    if matcher.matches(&current_line, true) {
                        content.truncate(raw_start);
                        content_end = current_line_start;
                        break;
                    }
                    content.push_str(&current_line);
                    content.push('\n');
                    current_line.clear();
                    if matcher.joined.is_none() {
                        current_line_start = self.current_position();
                        raw_start = content.len();
                    }
                }
                Some(ch) => {
                    current_line.push(ch);
                    self.advance();
                }
                None => {
                    // End of input - check last line
                    if matcher.matches(&current_line, false) {
                        content.truncate(raw_start);
                        content_end = current_line_start;
                        break;
                    }
                    if !current_line.is_empty() {
                        content.push_str(&current_line);
                    }
                    content_end = self.current_position();
                    break;
                }
            }
        }

        (content, Span::from_positions(content_start, content_end))
    }

    pub(in crate::parser) fn heredoc_tail_line_join_stays_in_tail(&mut self) -> bool {
        let mut chars = self.cursor.rest().chars();
        if chars.next() != Some('\n') {
            return false;
        }

        while let Some(ch) = chars.next() {
            if matches!(ch, ' ' | '\t') || (ch == '\\' && chars.next() == Some('\n')) {
                continue;
            }
            return matches!(ch, '|' | '&' | ';' | '<' | '>')
                || (ch == '#' && self.comments_enabled());
        }

        false
    }
}

/// Keep the logical line only for matching. Callers retain the physical
/// lines, including backslashes and newlines, for source spans and rendering.
pub(super) struct HeredocMatcher<'a> {
    delimiter: &'a str,
    strip_tabs: bool,
    join_lines: bool,
    dialect: ShellDialect,
    joined: Option<String>,
}

impl<'a> HeredocMatcher<'a> {
    pub(super) fn new(
        dialect: ShellDialect,
        delimiter: &'a str,
        strip_tabs: bool,
        quoted: bool,
    ) -> Self {
        Self {
            delimiter,
            strip_tabs,
            join_lines: !quoted,
            dialect,
            joined: None,
        }
    }

    pub(super) fn matches(&mut self, line: &str, newline: bool) -> bool {
        if self.join_lines
            && newline
            && line.bytes().rev().take_while(|&b| b == b'\\').count() % 2 == 1
        {
            // zsh strips tabs before joining, even when the first segment is empty.
            let mut segment = &line[..line.len() - 1];
            if self.dialect == ShellDialect::Zsh && self.joined.is_none() {
                segment = self.strip_indent(segment);
            }
            self.joined.get_or_insert_default().push_str(segment);
            return false;
        }
        if let Some(mut prefix) = self.joined.take() {
            // dash joins body text but only checks a marker at the start
            // of a physical line, before reading its first character.
            if self.dialect == ShellDialect::Posix && !prefix.is_empty() {
                return false;
            }
            if self.dialect == ShellDialect::Zsh {
                return self.delimiter.strip_prefix(&prefix) == Some(line);
            }
            prefix.push_str(line);
            // Only physical markers get the existing trailing whitespace tolerance.
            return self.strip_indent(&prefix) == self.delimiter;
        }
        self.strip_indent(line)
            .strip_prefix(self.delimiter)
            .is_some_and(|tail| tail.bytes().all(|b| matches!(b, b' ' | b'\t')))
    }

    fn strip_indent<'s>(&self, line: &'s str) -> &'s str {
        if self.strip_tabs {
            line.trim_start_matches('\t')
        } else {
            line
        }
    }
}

fn heredoc_tail_hash_starts_comment(previous_tail_char: Option<char>) -> bool {
    previous_tail_char.is_none_or(|prev| {
        prev.is_whitespace() || matches!(prev, ';' | '|' | '&' | '<' | '>' | ')')
    })
}
