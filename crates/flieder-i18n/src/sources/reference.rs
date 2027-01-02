use fluent_syntax::ast::{CallArguments, Expression, InlineExpression, Pattern, PatternElement};

pub(super) struct Reference {
    pub id: String,
    pub attribute: Option<String>,
}

enum Part<'a> {
    Pattern(&'a Pattern<&'a str>),
    Expression(&'a Expression<&'a str>),
    Inline(&'a InlineExpression<&'a str>),
}

fn arguments<'a>(pending: &mut Vec<Part<'a>>, args: &'a CallArguments<&'a str>) {
    pending.extend(args.positional.iter().map(Part::Inline));
    pending.extend(args.named.iter().map(|arg| Part::Inline(&arg.value)));
}

pub(super) fn collect(value: &Pattern<&str>) -> Vec<Reference> {
    let mut result = Vec::new();
    if matches!(
        value.elements.as_slice(),
        [PatternElement::TextElement { .. }]
    ) {
        return result;
    }
    let mut pending = vec![Part::Pattern(value)];
    while let Some(part) = pending.pop() {
        match part {
            Part::Pattern(pattern) => {
                for element in &pattern.elements {
                    if let PatternElement::Placeable { expression } = element {
                        pending.push(Part::Expression(expression));
                    }
                }
            }
            Part::Expression(Expression::Select { selector, variants }) => {
                pending.push(Part::Inline(selector));
                pending.extend(variants.iter().map(|variant| Part::Pattern(&variant.value)));
            }
            Part::Expression(Expression::Inline(inline)) => pending.push(Part::Inline(inline)),
            Part::Inline(inline) => match inline {
                InlineExpression::Placeable { expression } => {
                    pending.push(Part::Expression(expression));
                }
                InlineExpression::FunctionReference {
                    arguments: args, ..
                } => arguments(&mut pending, args),
                InlineExpression::TermReference {
                    id,
                    attribute,
                    arguments: args,
                } => {
                    result.push(Reference {
                        id: format!("-{}", id.name),
                        attribute: attribute.as_ref().map(|a| a.name.to_owned()),
                    });
                    if let Some(args) = args {
                        arguments(&mut pending, args);
                    }
                }
                InlineExpression::MessageReference { id, attribute } => result.push(Reference {
                    id: id.name.to_owned(),
                    attribute: attribute.as_ref().map(|a| a.name.to_owned()),
                }),
                InlineExpression::StringLiteral { .. }
                | InlineExpression::NumberLiteral { .. }
                | InlineExpression::VariableReference { .. } => {}
            },
        }
    }
    result
}
