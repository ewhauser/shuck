use super::*;

#[cfg_attr(shuck_profiling, inline(never))]
pub(crate) fn build_heredoc_fact_summary(
    commands: &[CommandFact<'_>],
    locator: Locator<'_>,
    file_end: usize,
    shell: ShellDialect,
) -> HeredocFactSummary {
    let source = locator.source();
    let mut summary = HeredocFactSummary::default();

    for command in commands {
        let unused_heredoc_command = command.literal_name() == Some("")
            && command.body_span().start.offset() == command.body_span().end.offset();
        let echo_here_doc_command = command.effective_name_is("echo")
            && command
                .redirects()
                .iter()
                .any(|redirect| is_heredoc_redirect_kind(redirect.kind));

        if echo_here_doc_command {
            summary
                .echo_here_doc_spans
                .push(command.span_in_source(source));
        }

        for redirect in command.redirects() {
            if !is_heredoc_redirect_kind(redirect.kind) {
                continue;
            }

            if unused_heredoc_command {
                summary.unused_heredoc_spans.push(redirect.span);
            }

            let Some(heredoc) = redirect.heredoc() else {
                continue;
            };
            let reaches_file_end = heredoc.body.span.end.offset() == file_end;
            if reaches_file_end
                || (matches!(shell, ShellDialect::Sh | ShellDialect::Dash)
                    && !heredoc.delimiter.quoted
                    && missing_physical_closer(heredoc, source))
            {
                summary.heredoc_missing_end_spans.push(redirect.span);
            }

            let delimiter = heredoc.delimiter.cooked.as_str();
            if delimiter.is_empty() {
                continue;
            }

            if let Some(fact) = heredoc_end_space_fact(
                heredoc.body.span,
                delimiter,
                heredoc.delimiter.strip_tabs,
                locator,
            ) {
                summary.heredoc_end_space_facts.push(fact);
            }

            if redirect.kind == RedirectKind::HereDocStrip {
                summary
                    .spaced_tabstrip_close_spans
                    .extend(spaced_tabstrip_close_spans(
                        heredoc.body.span,
                        delimiter,
                        locator,
                    ));
            }

            if !reaches_file_end {
                continue;
            }

            if let Some(span) = heredoc_closer_not_alone_span(
                heredoc.body.span,
                delimiter,
                heredoc.delimiter.strip_tabs,
                locator,
            ) {
                summary.heredoc_closer_not_alone_spans.push(span);
            }

            if has_misquoted_heredoc_close(
                heredoc.body.span,
                delimiter,
                heredoc.delimiter.strip_tabs,
                source,
            ) {
                summary.misquoted_heredoc_close_spans.push(redirect.span);
            }
        }
    }

    summary
}

// The linter uses the Bash grammar for sh and dash. If Bash closed on
// a split marker, look for a later physical marker before reporting C138.
fn missing_physical_closer(doc: &shuck_ast::Heredoc, source: &str) -> bool {
    let Some(rest) = source.get(doc.body.span.end.offset()..) else {
        return false;
    };
    let rest = rest.trim_start_matches("\\\n");
    if !rest
        .split_once('\n')
        .is_some_and(|(line, _)| line.ends_with('\\'))
    {
        return false;
    }
    let mut continued = false;
    for line in rest.split_terminator('\n') {
        if !continued
            && normalized_heredoc_line(line, doc.delimiter.strip_tabs).0
                == doc.delimiter.cooked.as_str()
        {
            return false;
        }
        if line != "\\" {
            continued = line.bytes().rev().take_while(|&b| b == b'\\').count() % 2 == 1;
        }
    }
    true
}

pub(crate) fn is_heredoc_redirect_kind(kind: RedirectKind) -> bool {
    matches!(kind, RedirectKind::HereDoc | RedirectKind::HereDocStrip)
}

fn redirect_uses_tab_stripping_heredoc(redirect: &Redirect) -> bool {
    redirect.kind == RedirectKind::HereDocStrip
}

pub(crate) fn build_indented_heredoc_close_facts(
    commands: &[CommandFact<'_>],
    locator: Locator<'_>,
    file_end: usize,
) -> Vec<HeredocCloserLineFact> {
    let mut facts = Vec::new();

    for command in commands {
        for redirect in command.redirects() {
            if !is_heredoc_redirect_kind(redirect.kind) {
                continue;
            }
            let Some(heredoc) = redirect.heredoc() else {
                continue;
            };
            let delimiter = heredoc.delimiter.cooked.as_str();
            if delimiter.is_empty() || redirect_uses_tab_stripping_heredoc(redirect) {
                continue;
            }
            // A body that stops before the end of the file was closed by an
            // exact terminator, so indented look-alikes are body text. In an
            // unterminated body only the first look-alike can become the
            // terminator; later ones would turn into commands.
            let closed = heredoc.body.span.end.offset() != file_end;
            let start = facts.len();
            facts.extend(indented_heredoc_close_facts(
                heredoc.body.span,
                delimiter,
                locator,
            ));
            for (index, fact) in facts[start..].iter_mut().enumerate() {
                if closed || index > 0 {
                    fact.edit_span = None;
                }
            }
        }
    }

    facts
}

pub(crate) fn heredoc_closer_not_alone_span(
    body_span: Span,
    delimiter: &str,
    strip_tabs: bool,
    locator: Locator<'_>,
) -> Option<Span> {
    let source = locator.source();
    let mut line_start_offset = body_span.start.offset();
    for raw_line in body_span.slice(source).split_inclusive('\n') {
        let (candidate_line, tab_prefix_len) = normalized_heredoc_line(raw_line, strip_tabs);
        if !candidate_line.ends_with(delimiter)
            || is_quoted_delimiter_variant(candidate_line, delimiter)
        {
            line_start_offset += raw_line.len();
            continue;
        }

        let prefix = &candidate_line[..candidate_line.len() - delimiter.len()];
        if !prefix.chars().any(|ch| !ch.is_whitespace()) {
            line_start_offset += raw_line.len();
            continue;
        }

        let delimiter_start_offset = line_start_offset + tab_prefix_len + prefix.len();
        let delimiter_end_offset = delimiter_start_offset + delimiter.len();
        let start = locator.position_at_offset(delimiter_start_offset)?;
        let end = locator.position_at_offset(delimiter_end_offset)?;
        return Some(Span::from_positions(start, end));
    }

    None
}

pub(crate) fn has_misquoted_heredoc_close(
    body_span: Span,
    delimiter: &str,
    strip_tabs: bool,
    source: &str,
) -> bool {
    body_span
        .slice(source)
        .split_inclusive('\n')
        .map(|raw_line| normalized_heredoc_line(raw_line, strip_tabs).0)
        .filter(|candidate_line| *candidate_line != delimiter)
        .any(|candidate_line| is_quoted_delimiter_variant(candidate_line, delimiter))
}

/// A here-document line that looks like a terminator but needs an edit to
/// become one, such as `EOF ` or `  EOF`.
#[derive(Debug, Clone, Copy)]
pub struct HeredocCloserLineFact {
    span: Span,
    edit_span: Option<Span>,
}

impl HeredocCloserLineFact {
    /// Diagnostic anchor for the look-alike line.
    pub fn span(&self) -> Span {
        self.span
    }

    /// Text to delete so the line becomes the terminator. `None` when the
    /// shell already closes the here-document at a later exact terminator
    /// line, because the look-alike is then ordinary body text and editing it
    /// would truncate the here-document.
    pub fn edit_span(&self) -> Option<Span> {
        self.edit_span
    }
}

pub(crate) fn heredoc_end_space_fact(
    body_span: Span,
    delimiter: &str,
    strip_tabs: bool,
    locator: Locator<'_>,
) -> Option<HeredocCloserLineFact> {
    let source = locator.source();
    let line_start_offset = body_span.end.offset();
    let remainder = source.get(line_start_offset..)?;
    let raw_line = remainder.split_inclusive('\n').next().unwrap_or(remainder);
    let (candidate_line, tab_prefix_len) = normalized_heredoc_line(raw_line, strip_tabs);
    let trailing = candidate_line.strip_prefix(delimiter)?;
    if trailing.is_empty() || !trailing.chars().all(|ch| matches!(ch, ' ' | '\t')) {
        return None;
    }

    let trailing_start_offset = line_start_offset + tab_prefix_len + delimiter.len();
    let start = locator.position_at_offset(trailing_start_offset)?;
    let next_line_offset = line_start_offset + raw_line.len();
    let edit_span = if has_exact_closer_line_from(source, next_line_offset, delimiter, strip_tabs) {
        None
    } else {
        let end = locator.position_at_offset(trailing_start_offset + trailing.len())?;
        Some(Span::from_positions(start, end))
    };
    Some(HeredocCloserLineFact {
        span: Span::from_positions(start, start),
        edit_span,
    })
}

/// Whether any line at or after `offset` exactly matches the terminator, which
/// is where the shell would really end the here-document.
fn has_exact_closer_line_from(
    source: &str,
    offset: usize,
    delimiter: &str,
    strip_tabs: bool,
) -> bool {
    source
        .get(offset..)
        .unwrap_or_default()
        .split_inclusive('\n')
        .any(|raw_line| normalized_heredoc_line(raw_line, strip_tabs).0 == delimiter)
}

pub(crate) fn spaced_tabstrip_close_spans(
    body_span: Span,
    delimiter: &str,
    locator: Locator<'_>,
) -> Vec<Span> {
    let source = locator.source();
    let mut spans = Vec::new();
    let mut line_start_offset = body_span.start.offset();
    for raw_line in body_span.slice(source).split_inclusive('\n') {
        let line_without_newline = raw_line.trim_end_matches('\n').trim_end_matches('\r');
        if is_spaced_tabstrip_close_line(line_without_newline, delimiter)
            && let Some(position) = locator.position_at_offset(line_start_offset)
        {
            spans.push(Span::from_positions(position, position));
        }
        line_start_offset += raw_line.len();
    }

    spans
}

fn indented_heredoc_close_facts(
    body_span: Span,
    delimiter: &str,
    locator: Locator<'_>,
) -> Vec<HeredocCloserLineFact> {
    let source = locator.source();
    let mut facts = Vec::new();
    let mut line_start_offset = body_span.start.offset();
    for raw_line in body_span.slice(source).split_inclusive('\n') {
        let line_without_newline = raw_line.trim_end_matches('\n').trim_end_matches('\r');
        let trimmed = line_without_newline.trim_start_matches([' ', '\t']);
        let indent_len = line_without_newline.len() - trimmed.len();
        if indent_len > 0
            && trimmed == delimiter
            && let Some(start) = locator.position_at_offset(line_start_offset)
            && let Some(indent_end) = locator.position_at_offset(line_start_offset + indent_len)
        {
            facts.push(HeredocCloserLineFact {
                span: Span::from_positions(start, start),
                edit_span: Some(Span::from_positions(start, indent_end)),
            });
        }
        line_start_offset += raw_line.len();
    }

    facts
}

pub(crate) fn normalized_heredoc_line(raw_line: &str, strip_tabs: bool) -> (&str, usize) {
    let line_without_newline = raw_line.trim_end_matches('\n').trim_end_matches('\r');
    if strip_tabs {
        let trimmed = line_without_newline.trim_start_matches('\t');
        (trimmed, line_without_newline.len() - trimmed.len())
    } else {
        (line_without_newline, 0)
    }
}

pub(crate) fn is_quoted_delimiter_variant(candidate_line: &str, delimiter: &str) -> bool {
    candidate_line != delimiter && trim_quote_like_wrappers(candidate_line) == delimiter
}

pub(crate) fn trim_quote_like_wrappers(text: &str) -> &str {
    text.trim_matches(|ch| matches!(ch, '\'' | '"' | '\\'))
}

pub(crate) fn is_spaced_tabstrip_close_line(line: &str, delimiter: &str) -> bool {
    if line.trim_start_matches('\t') == delimiter {
        return false;
    }

    let line_without_trailing_ws = line.trim_end_matches([' ', '\t']);
    let leading_len = line_without_trailing_ws.len()
        - line_without_trailing_ws
            .trim_start_matches([' ', '\t'])
            .len();
    if leading_len == 0 {
        return false;
    }

    let leading = &line_without_trailing_ws[..leading_len];
    let rest = &line_without_trailing_ws[leading_len..];
    leading.contains(' ') && rest == delimiter
}
