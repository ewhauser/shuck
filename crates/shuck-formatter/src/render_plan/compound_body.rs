use shuck_ast::{Span, StmtSeq};

use crate::context::RenderContext;

use super::body_site::{CompoundBodyOpen, CompoundBodySite};
use super::shape::{
    body_starts_with_inline_do_brace_group, body_starts_with_inline_do_if,
    can_inline_body_with_upper_bound, inline_do_brace_group_done_separator,
};

#[derive(Debug, Clone, Copy)]
pub(crate) struct CompoundBodyPlan<'a> {
    site: CompoundBodySite<'a>,
    layout: CompoundBodyLayout,
    open_suffix_span: Option<Span>,
    preserve_open_blank: bool,
    preserve_close_blank: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CompoundBodyLayout {
    DoDone(DoDoneBodyLayout),
    /// The body shares the header line, as in zsh `repeat 3 print hi`.
    /// `separator` goes between the header and the body.
    DirectInline {
        separator: &'static str,
    },
    BraceGroup {
        prefix: &'static str,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DoDoneBodyLayout {
    Inline,
    LegacyInline { close_separator: &'static str },
    Multiline { open: &'static str },
}

impl<'a> CompoundBodyPlan<'a> {
    pub(crate) fn loop_body(
        site: CompoundBodySite<'a>,
        brace_prefix: &'static str,
        direct_separator: &'static str,
        context: RenderContext<'_, '_>,
    ) -> Self {
        match site.open() {
            CompoundBodyOpen::Keyword("do") => Self::do_done(site, context),
            CompoundBodyOpen::Direct => Self::from_layout(
                site,
                CompoundBodyLayout::DirectInline {
                    separator: direct_separator,
                },
                context,
            ),
            CompoundBodyOpen::Group('{') => Self::brace_group(site, brace_prefix, context),
            _ => unreachable!("compound body uses do, direct, or brace syntax"),
        }
    }

    pub(crate) fn do_done(site: CompoundBodySite<'a>, context: RenderContext<'_, '_>) -> Self {
        let body = site.body();
        let body_upper_bound = site.bounds().render_end();
        let open_suffix_span = context
            .facts
            .sequence(body, Some(body_upper_bound))
            .group_open_suffix_span();
        let layout = if open_suffix_span.is_none() {
            if can_inline_body_with_upper_bound(
                context,
                body,
                site.enclosing_span(),
                Some(body_upper_bound),
            ) {
                DoDoneBodyLayout::Inline
            } else if body_starts_with_inline_do_brace_group(context, body) {
                DoDoneBodyLayout::LegacyInline {
                    close_separator: inline_do_brace_group_done_separator(
                        context,
                        body,
                        site.enclosing_span(),
                    ),
                }
            } else if body_starts_with_inline_do_if(context, body) {
                DoDoneBodyLayout::LegacyInline {
                    close_separator: "; ",
                }
            } else {
                DoDoneBodyLayout::Multiline { open: "; do" }
            }
        } else {
            DoDoneBodyLayout::Multiline { open: "; do" }
        };
        Self::from_layout(site, CompoundBodyLayout::DoDone(layout), context)
    }

    pub(crate) fn split_do_done(
        site: CompoundBodySite<'a>,
        context: RenderContext<'_, '_>,
    ) -> Self {
        Self::from_layout(
            site,
            CompoundBodyLayout::DoDone(DoDoneBodyLayout::Multiline { open: "do" }),
            context,
        )
    }

    pub(crate) fn brace_group(
        site: CompoundBodySite<'a>,
        prefix: &'static str,
        context: RenderContext<'_, '_>,
    ) -> Self {
        Self::from_layout(site, CompoundBodyLayout::BraceGroup { prefix }, context)
    }

    fn from_layout(
        site: CompoundBodySite<'a>,
        layout: CompoundBodyLayout,
        context: RenderContext<'_, '_>,
    ) -> Self {
        let body = site.body();
        let upper_bound = site.bounds().render_limit();
        let sequence = context.facts.sequence(body, upper_bound);
        Self {
            site,
            layout,
            open_suffix_span: sequence.group_open_suffix_span(),
            preserve_open_blank: sequence.has_blank_line_after_open(),
            preserve_close_blank: sequence.has_blank_line_before_close(),
        }
    }

    /// Forces a `do`/`done` body onto its own lines, e.g. when a comment sits
    /// between the loop header and `do` and must be emitted after `; do`.
    pub(crate) fn with_multiline_do(mut self) -> Self {
        if let CompoundBodyLayout::DoDone(
            DoDoneBodyLayout::Inline | DoDoneBodyLayout::LegacyInline { .. },
        ) = self.layout
        {
            self.layout = CompoundBodyLayout::DoDone(DoDoneBodyLayout::Multiline { open: "; do" });
        }
        self
    }

    pub(crate) fn site(self) -> CompoundBodySite<'a> {
        self.site
    }

    pub(crate) fn body(self) -> &'a StmtSeq {
        self.site.body()
    }

    pub(crate) fn body_upper_bound(self) -> usize {
        self.site.bounds().render_end()
    }

    pub(crate) fn upper_bound(self) -> Option<usize> {
        self.site.bounds().render_limit()
    }

    pub(crate) fn close_span(self) -> Option<Span> {
        self.site.close_span()
    }

    pub(crate) fn layout(self) -> CompoundBodyLayout {
        self.layout
    }

    pub(crate) fn open_suffix_span(self) -> Option<Span> {
        self.open_suffix_span
    }

    pub(crate) fn preserve_open_blank(self) -> bool {
        self.preserve_open_blank
    }

    pub(crate) fn preserve_close_blank(self) -> bool {
        self.preserve_close_blank
    }
}
