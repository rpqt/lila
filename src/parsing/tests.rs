#[cfg(test)]
use pretty_assertions::assert_eq;

#[test]
fn test_addition_function() {
    use crate::ast::*;
    use crate::parsing::*;
    use crate::typing::*;

    let source = "fn add(a: int, b: int) int { a + b }";
    let path = ModulePath::from("test");
    let module = DefaultParser::default()
        .parse_as_module(source, path.clone(), 0)
        .expect("parsing error");

    let expected_module = Module {
        file: None,
        imports: vec![],
        functions: vec![FunctionDefinition {
            name: Identifier::from("add"),
            parameters: vec![
                Parameter {
                    name: Identifier::from("a"),
                    typ: Type::Int,
                },
                Parameter {
                    name: Identifier::from("b"),
                    typ: Type::Int,
                },
            ],
            return_type: Some(Type::Int),
            body: Box::new(Block {
                statements: vec![],
                value: Some(SExpr {
                    expr: Expr::BinaryExpression(BinaryExpression {
                        lhs: Box::new(SExpr {
                            expr: Expr::Identifier {
                                name: Identifier::from("a"),
                                typ: Type::Undefined,
                            },
                            span: Span {
                                source: 0,
                                start: 29,
                                end: 30,
                            },
                        }),
                        op: BinaryOperator::Add,
                        op_span: Span {
                            source: 0,
                            start: 31,
                            end: 32,
                        },
                        rhs: Box::new(SExpr {
                            expr: Expr::Identifier {
                                name: Identifier::from("b"),
                                typ: Type::Undefined,
                            },
                            span: Span {
                                source: 0,
                                start: 33,
                                end: 34,
                            },
                        }),
                        typ: Type::Undefined,
                    }),
                    span: Span {
                        source: 0,
                        start: 29,
                        end: 34,
                    },
                }),
                typ: Type::Undefined,
                span: Some(Span {
                    source: 0,
                    start: 27,
                    end: source.len(),
                }),
            }),
            span: Span {
                source: 0,
                start: 0,
                end: source.len(),
            },
            return_type_span: Some(Span {
                source: 0,
                start: 23,
                end: 26,
            }),
        }],
        path,
    };

    assert_eq!(module, expected_module);
}
