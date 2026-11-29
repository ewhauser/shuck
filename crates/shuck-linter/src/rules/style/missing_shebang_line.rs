use crate::{Checker, Rule, Violation};

pub struct MissingShebangLine;

impl Violation for MissingShebangLine {
    fn rule() -> Rule {
        Rule::MissingShebangLine
    }

    fn message(&self) -> String {
        "add a shebang as the first line of the file".to_owned()
    }
}

pub fn missing_shebang_line(checker: &mut Checker) {
    // A user-declared shell or a shell-specific file name settles the target shell
    // even when the script text says nothing about it.
    if checker.shell_declared_by_context() {
        return;
    }

    if let Some(span) = checker.facts().source_facts().missing_shebang_line_span() {
        checker.report(MissingShebangLine, span);
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::test::{test_snippet, test_snippet_at_path};
    use crate::{LinterSettings, Rule, ShellDialect};

    fn settings() -> LinterSettings {
        LinterSettings::for_rule(Rule::MissingShebangLine)
    }

    #[test]
    fn reports_comment_first_line_without_shebang() {
        let source = "# /etc/config/myapp.conf\necho hello\n";
        let diagnostics = test_snippet(source, &settings());

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].span.start.line(), 1);
        assert_eq!(
            diagnostics[0].span.slice(source),
            "# /etc/config/myapp.conf"
        );
    }

    #[test]
    fn reports_command_first_line_without_shebang() {
        let source = "echo \"hi\"\n";
        let diagnostics = test_snippet(source, &settings());

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].span.start.line(), 1);
        assert_eq!(diagnostics[0].span.start.column(), 1);
        assert_eq!(diagnostics[0].span.slice(source), "echo \"hi\"");
    }

    #[test]
    fn reports_blank_first_line_without_shebang() {
        let source = "\n# comment\necho hello\n";
        let diagnostics = test_snippet(source, &settings());

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].span.start.line(), 1);
    }

    #[test]
    fn ignores_real_or_malformed_shebang_headers_and_directives() {
        for source in [
            "#!/bin/sh\necho hello\n",
            " #!/bin/sh\necho hello\n",
            "# !/bin/sh\necho hello\n",
            "# comment\n#!/bin/sh\n",
            "# shellcheck shell=sh\necho hello\n",
            "# header\n# shellcheck shell=bash\necho hello\n",
            "\n# shellcheck shell=bash\necho hello\n",
            "",
            "\n  \n",
        ] {
            let diagnostics = test_snippet(source, &settings());
            assert!(
                diagnostics.is_empty(),
                "unexpected diagnostic for {source:?}"
            );
        }
    }

    #[test]
    fn shell_directive_after_first_command_does_not_declare_shell() {
        let source = "echo hello\n# shellcheck shell=bash\n";
        let diagnostics = test_snippet(source, &settings());

        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn ignores_when_shell_is_declared_by_settings() {
        let source = "# comment\necho hello\n";
        let diagnostics = test_snippet(source, &settings().with_shell(ShellDialect::Bash));

        assert!(diagnostics.is_empty());
    }

    #[test]
    fn reports_when_shell_was_only_inferred_by_host() {
        let source = "echo hello\n";
        let diagnostics = test_snippet(source, &settings().with_inferred_shell(ShellDialect::Sh));

        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn generic_sh_extension_does_not_declare_shell() {
        for path in ["script.sh", "script", "notes.txt"] {
            let diagnostics = test_snippet_at_path(Path::new(path), "echo hello\n", &settings());
            assert_eq!(diagnostics.len(), 1, "expected diagnostic for {path}");
        }
    }

    #[test]
    fn shell_specific_file_names_declare_shell() {
        for path in [
            "script.bash",
            "script.dash",
            "script.ksh",
            "script.mksh",
            "script.zsh",
            ".bashrc",
            "PKGBUILD",
        ] {
            let diagnostics = test_snippet_at_path(Path::new(path), "echo hello\n", &settings());
            assert!(diagnostics.is_empty(), "unexpected diagnostic for {path}");
        }
    }

    #[test]
    fn source_markers_do_not_declare_shell() {
        let source = "[[ -n $x ]] && echo hello\n";
        let diagnostics = test_snippet_at_path(Path::new("script.sh"), source, &settings());

        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn reports_indented_comment_first_line_without_shebang() {
        let source = " # comment\necho hello\n";
        let diagnostics = test_snippet(source, &settings());

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].span.slice(source), " # comment");
    }
}
