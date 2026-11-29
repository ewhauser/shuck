use super::*;

impl<'a, 'idx, 'observer> SemanticModelBuilder<'a, 'idx, 'observer> {
    pub(super) fn visit_conditional_expr(
        &mut self,
        command_span: Span,
        expression: &'a ConditionalExpr,
        flow: FlowState,
    ) -> Vec<IsolatedRegion> {
        let mut nested_regions = Vec::new();
        self.visit_conditional_expr_into(command_span, expression, flow, &mut nested_regions);
        nested_regions
    }

    pub(super) fn visit_conditional_expr_into(
        &mut self,
        command_span: Span,
        expression: &'a ConditionalExpr,
        flow: FlowState,
        nested_regions: &mut Vec<IsolatedRegion>,
    ) {
        self.visit_conditional_expr_with_context(
            command_span,
            expression,
            flow,
            nested_regions,
            false,
            false,
        );
    }

    fn visit_conditional_expr_with_context(
        &mut self,
        command_span: Span,
        expression: &'a ConditionalExpr,
        flow: FlowState,
        nested_regions: &mut Vec<IsolatedRegion>,
        parent_in_same_logical_group: bool,
        arithmetic_operand: bool,
    ) {
        let expression = strip_parenthesized_conditional(expression);
        self.observer.conditional_expression(
            command_span,
            expression,
            parent_in_same_logical_group,
        );

        if arithmetic_operand
            && let Some((name, span)) = conditional_arithmetic_operand_name(expression, self.source)
        {
            self.add_reference(&name, ReferenceKind::ArithmeticRead, span);
            return;
        }

        match expression {
            ConditionalExpr::Binary(expr) => {
                if conditional_binary_op_uses_arithmetic_operands(expr.op) {
                    self.visit_conditional_expr_with_context(
                        command_span,
                        &expr.left,
                        flow,
                        nested_regions,
                        false,
                        true,
                    );
                    self.visit_conditional_expr_with_context(
                        command_span,
                        &expr.right,
                        flow,
                        nested_regions,
                        false,
                        true,
                    );
                } else if matches!(expr.op, ConditionalBinaryOp::And | ConditionalBinaryOp::Or) {
                    let left_continues_group = conditional_expr_is_logical_binary(&expr.left);
                    let right_continues_group = conditional_expr_is_logical_binary(&expr.right);
                    self.visit_conditional_expr_with_context(
                        command_span,
                        &expr.left,
                        flow,
                        nested_regions,
                        left_continues_group,
                        false,
                    );
                    self.short_circuit_condition_depth += 1;
                    self.visit_conditional_expr_with_context(
                        command_span,
                        &expr.right,
                        flow,
                        nested_regions,
                        right_continues_group,
                        false,
                    );
                    self.short_circuit_condition_depth -= 1;
                } else {
                    self.visit_conditional_expr_with_context(
                        command_span,
                        &expr.left,
                        flow,
                        nested_regions,
                        false,
                        false,
                    );
                    self.visit_conditional_expr_with_context(
                        command_span,
                        &expr.right,
                        flow,
                        nested_regions,
                        false,
                        false,
                    );
                }
            }
            ConditionalExpr::Unary(expr) => {
                if expr.op == ConditionalUnaryOp::VariableSet
                    && let Some((name, span)) =
                        variable_set_test_operand_name(&expr.expr, self.source)
                {
                    self.add_reference_if_bound(&name, ReferenceKind::ConditionalOperand, span);
                }
                self.visit_conditional_expr_with_context(
                    command_span,
                    &expr.expr,
                    flow,
                    nested_regions,
                    false,
                    false,
                );
            }
            ConditionalExpr::Word(word) | ConditionalExpr::Regex(word) => {
                self.visit_word_into(word, WordVisitKind::Conditional, flow, nested_regions);
            }
            ConditionalExpr::Pattern(pattern) => {
                self.visit_pattern_into(pattern, WordVisitKind::Conditional, flow, nested_regions);
            }
            ConditionalExpr::VarRef(var_ref) => {
                self.visit_var_ref_reference(
                    var_ref,
                    ReferenceKind::ConditionalOperand,
                    flow,
                    nested_regions,
                    var_ref.name_span,
                );
            }
            ConditionalExpr::Parenthesized(_) => unreachable!("parentheses should be stripped"),
        }
    }

    pub(super) fn visit_optional_arithmetic_expr(
        &mut self,
        expr: Option<&'a ArithmeticExprNode>,
        flow: FlowState,
    ) -> Vec<IsolatedRegion> {
        let mut nested_regions = Vec::new();
        self.visit_optional_arithmetic_expr_into(expr, flow, &mut nested_regions);
        nested_regions
    }

    pub(super) fn visit_optional_arithmetic_expr_into(
        &mut self,
        expr: Option<&'a ArithmeticExprNode>,
        flow: FlowState,
        nested_regions: &mut Vec<IsolatedRegion>,
    ) {
        if let Some(expr) = expr {
            self.visit_arithmetic_expr_into(expr, flow, nested_regions);
        }
    }

    pub(super) fn visit_parameter_slice_arithmetic_expr_into(
        &mut self,
        expr: Option<&'a ArithmeticExprNode>,
        flow: FlowState,
        nested_regions: &mut Vec<IsolatedRegion>,
    ) {
        let previous_kind = self.arithmetic_reference_kind;
        self.arithmetic_reference_kind = ReferenceKind::ParameterSliceArithmetic;
        self.visit_optional_arithmetic_expr_into(expr, flow, nested_regions);
        self.arithmetic_reference_kind = previous_kind;
    }

    /// Visits an arithmetic expression tree.
    ///
    /// Operator chains such as `1+1+...+1` parse into trees as deep as they are long, so the walk
    /// keeps its own work stack instead of recursing per operator. Children are pushed in reverse
    /// so they are visited in source order, and assignments finish (binding creation) only after
    /// their whole value subtree has been visited.
    pub(super) fn visit_arithmetic_expr_into(
        &mut self,
        expr: &'a ArithmeticExprNode,
        flow: FlowState,
        nested_regions: &mut Vec<IsolatedRegion>,
    ) {
        let mut work = vec![ArithmeticWork::Expr(expr)];
        while let Some(item) = work.pop() {
            let expr = match item {
                ArithmeticWork::Expr(expr) => expr,
                ArithmeticWork::FinishAssignment(assignment) => {
                    self.finish_arithmetic_assignment(assignment);
                    continue;
                }
            };
            match &expr.kind {
                ArithmeticExpr::Number(_) => {}
                ArithmeticExpr::Variable(name) => {
                    self.add_reference(name, self.arithmetic_reference_kind, expr.span);
                }
                ArithmeticExpr::Indexed { name, index } => {
                    self.add_reference(
                        name,
                        self.arithmetic_reference_kind,
                        arithmetic_name_span(expr.span, name),
                    );
                    self.visit_arithmetic_index_into(name, index, flow, nested_regions);
                }
                ArithmeticExpr::ShellWord(word) => {
                    let previous_kind = if self.arithmetic_reference_kind
                        == ReferenceKind::ParameterSliceArithmetic
                    {
                        self.word_reference_kind_override
                            .replace(ReferenceKind::ParameterSliceArithmetic)
                    } else {
                        None
                    };
                    self.visit_word_into(word, WordVisitKind::Expansion, flow, nested_regions);
                    if self.arithmetic_reference_kind == ReferenceKind::ParameterSliceArithmetic {
                        self.word_reference_kind_override = previous_kind;
                    }
                }
                ArithmeticExpr::Parenthesized { expression } => {
                    work.push(ArithmeticWork::Expr(expression));
                }
                ArithmeticExpr::Unary { op, expr: inner } => {
                    if matches!(
                        op,
                        ArithmeticUnaryOp::PreIncrement | ArithmeticUnaryOp::PreDecrement
                    ) {
                        self.visit_arithmetic_update_into(inner, flow, nested_regions);
                    } else {
                        work.push(ArithmeticWork::Expr(inner));
                    }
                }
                ArithmeticExpr::Postfix { expr: inner, .. } => {
                    self.visit_arithmetic_update_into(inner, flow, nested_regions);
                }
                ArithmeticExpr::Binary { left, right, .. } => {
                    work.push(ArithmeticWork::Expr(right));
                    work.push(ArithmeticWork::Expr(left));
                }
                ArithmeticExpr::Conditional {
                    condition,
                    then_expr,
                    else_expr,
                } => {
                    work.push(ArithmeticWork::Expr(else_expr));
                    work.push(ArithmeticWork::Expr(then_expr));
                    work.push(ArithmeticWork::Expr(condition));
                }
                ArithmeticExpr::Assignment { target, op, value } => {
                    let assignment = self.start_arithmetic_assignment(
                        target,
                        expr.span,
                        *op,
                        flow,
                        nested_regions,
                    );
                    work.push(ArithmeticWork::FinishAssignment(assignment));
                    work.push(ArithmeticWork::Expr(value));
                }
            }
        }
    }

    pub(super) fn visit_arithmetic_index_into(
        &mut self,
        owner_name: &Name,
        index: &'a ArithmeticExprNode,
        flow: FlowState,
        nested_regions: &mut Vec<IsolatedRegion>,
    ) {
        let associative = self.arithmetic_index_uses_associative_word_semantics(
            owner_name,
            index.span.start.offset(),
        );
        self.arithmetic_subscripts.push(ArithmeticSubscript {
            owner: owner_name.clone(),
            index_span: index.span,
            scope: self.current_scope(),
            associative,
        });
        if associative {
            self.visit_associative_arithmetic_key_into(index, flow, nested_regions);
            return;
        }

        self.visit_arithmetic_expr_into(index, flow, nested_regions);
    }

    pub(super) fn arithmetic_index_uses_associative_word_semantics(
        &self,
        owner_name: &Name,
        offset: usize,
    ) -> bool {
        self.name_uses_associative_word_semantics(owner_name, offset)
    }

    pub(super) fn name_uses_associative_word_semantics(&self, name: &Name, offset: usize) -> bool {
        self.visible_binding_is_assoc(name, offset)
            || self.runtime.is_preinitialized_associative_array(name)
    }

    pub(super) fn visible_binding_is_assoc(&self, name: &Name, offset: usize) -> bool {
        self.resolve_reference(name, self.current_scope(), offset)
            .map(|binding_id| {
                self.bindings[binding_id.index()]
                    .attributes
                    .contains(BindingAttributes::ASSOC)
            })
            .unwrap_or(false)
    }

    pub(super) fn arithmetic_binding_attributes(
        &self,
        target: &ArithmeticLvalue,
        target_offset: usize,
    ) -> BindingAttributes {
        let mut attributes = match target {
            ArithmeticLvalue::Variable(_) => BindingAttributes::empty(),
            ArithmeticLvalue::Indexed { .. } => BindingAttributes::ARRAY,
        };

        if let ArithmeticLvalue::Indexed { name, .. } = target
            && self.visible_binding_is_assoc(name, target_offset)
        {
            attributes |= BindingAttributes::ASSOC;
        }

        attributes
    }

    pub(super) fn visit_associative_arithmetic_key_into(
        &mut self,
        expr: &'a ArithmeticExprNode,
        flow: FlowState,
        nested_regions: &mut Vec<IsolatedRegion>,
    ) {
        // Iterative for the same reason as `visit_arithmetic_expr_into`.
        let mut work = vec![expr];
        while let Some(expr) = work.pop() {
            match &expr.kind {
                ArithmeticExpr::Number(_) | ArithmeticExpr::Variable(_) => {}
                ArithmeticExpr::Indexed { index, .. } => work.push(index),
                ArithmeticExpr::ShellWord(word) => {
                    self.visit_word_into(word, WordVisitKind::Expansion, flow, nested_regions);
                }
                ArithmeticExpr::Parenthesized { expression } => work.push(expression),
                ArithmeticExpr::Unary { expr: inner, .. }
                | ArithmeticExpr::Postfix { expr: inner, .. } => work.push(inner),
                ArithmeticExpr::Binary { left, right, .. } => {
                    work.push(right);
                    work.push(left);
                }
                ArithmeticExpr::Conditional {
                    condition,
                    then_expr,
                    else_expr,
                } => {
                    work.push(else_expr);
                    work.push(then_expr);
                    work.push(condition);
                }
                ArithmeticExpr::Assignment { target, value, .. } => {
                    work.push(value);
                    if let ArithmeticLvalue::Indexed { index, .. } = target {
                        work.push(index);
                    }
                }
            }
        }
    }

    pub(super) fn visit_arithmetic_update_into(
        &mut self,
        expr: &'a ArithmeticExprNode,
        flow: FlowState,
        nested_regions: &mut Vec<IsolatedRegion>,
    ) {
        match &expr.kind {
            ArithmeticExpr::Variable(name) => {
                let reference_id =
                    self.add_reference(name, self.arithmetic_reference_kind, expr.span);
                self.self_referential_assignment_refs.insert(reference_id);
                self.add_binding(
                    name,
                    BindingKind::ArithmeticAssignment,
                    self.current_scope(),
                    expr.span,
                    BindingOrigin::ArithmeticAssignment {
                        definition_span: expr.span,
                        target_span: arithmetic_lvalue_span(
                            &ArithmeticLvalue::Variable(name.clone()),
                            expr.span,
                        ),
                    },
                    BindingAttributes::SELF_REFERENTIAL_READ,
                );
            }
            ArithmeticExpr::Indexed { name, index } => {
                self.visit_arithmetic_index_into(name, index, flow, nested_regions);
                let span = arithmetic_name_span(expr.span, name);
                let reference_id = self.add_reference(name, self.arithmetic_reference_kind, span);
                self.self_referential_assignment_refs.insert(reference_id);
                self.add_binding(
                    name,
                    BindingKind::ArithmeticAssignment,
                    self.current_scope(),
                    span,
                    BindingOrigin::ArithmeticAssignment {
                        definition_span: span,
                        target_span: arithmetic_lvalue_span(
                            &ArithmeticLvalue::Indexed {
                                name: name.clone(),
                                index: index.clone(),
                            },
                            expr.span,
                        ),
                    },
                    self.arithmetic_binding_attributes(
                        &ArithmeticLvalue::Indexed {
                            name: name.clone(),
                            index: index.clone(),
                        },
                        span.start.offset(),
                    ) | BindingAttributes::SELF_REFERENTIAL_READ,
                );
            }
            _ => {}
        }
    }

    /// Runs the part of an arithmetic assignment that precedes visiting its value: target
    /// indices, the compound-operator read, and the binding attributes as seen at the target.
    fn start_arithmetic_assignment(
        &mut self,
        target: &'a ArithmeticLvalue,
        target_span: Span,
        op: ArithmeticAssignOp,
        flow: FlowState,
        nested_regions: &mut Vec<IsolatedRegion>,
    ) -> PendingArithmeticAssignment<'a> {
        let name = match target {
            ArithmeticLvalue::Variable(name) | ArithmeticLvalue::Indexed { name, .. } => name,
        };
        let name_span = arithmetic_name_span(target_span, name);
        let reference_start = self.references.len();
        self.visit_arithmetic_lvalue_indices_into(target, flow, nested_regions);
        let attributes = self.arithmetic_binding_attributes(target, target_span.start.offset());
        if !matches!(op, ArithmeticAssignOp::Assign) {
            self.add_reference(name, self.arithmetic_reference_kind, name_span);
        }
        PendingArithmeticAssignment {
            target,
            target_span,
            name,
            name_span,
            reference_start,
            attributes,
        }
    }

    /// Records the binding for an arithmetic assignment once its value has been visited.
    fn finish_arithmetic_assignment(&mut self, assignment: PendingArithmeticAssignment<'a>) {
        let PendingArithmeticAssignment {
            target,
            target_span,
            name,
            name_span,
            reference_start,
            mut attributes,
        } = assignment;
        let self_referential_refs =
            self.newly_added_reference_ids_reading_name(name, reference_start);
        if !self_referential_refs.is_empty() {
            attributes |= BindingAttributes::SELF_REFERENTIAL_READ;
            self.self_referential_assignment_refs
                .extend(self_referential_refs);
        }
        self.add_binding(
            name,
            BindingKind::ArithmeticAssignment,
            self.current_scope(),
            name_span,
            BindingOrigin::ArithmeticAssignment {
                definition_span: name_span,
                target_span: arithmetic_lvalue_span(target, target_span),
            },
            attributes,
        );
    }

    pub(super) fn visit_arithmetic_lvalue_indices_into(
        &mut self,
        target: &'a ArithmeticLvalue,
        flow: FlowState,
        nested_regions: &mut Vec<IsolatedRegion>,
    ) {
        match target {
            ArithmeticLvalue::Variable(_) => {}
            ArithmeticLvalue::Indexed { name, index } => {
                self.visit_arithmetic_index_into(name, index, flow, nested_regions);
            }
        }
    }
}

enum ArithmeticWork<'a> {
    Expr(&'a ArithmeticExprNode),
    FinishAssignment(PendingArithmeticAssignment<'a>),
}

struct PendingArithmeticAssignment<'a> {
    target: &'a ArithmeticLvalue,
    target_span: Span,
    name: &'a Name,
    name_span: Span,
    reference_start: usize,
    attributes: BindingAttributes,
}

fn conditional_expr_is_logical_binary(expression: &ConditionalExpr) -> bool {
    matches!(
        expression,
        ConditionalExpr::Binary(binary)
            if matches!(binary.op, ConditionalBinaryOp::And | ConditionalBinaryOp::Or)
    )
}
