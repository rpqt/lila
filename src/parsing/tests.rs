#[test]
fn test_addition_function() {
    use crate::ast::{expr::Expr, *};
    use crate::parsing::backend::pest::parse_as_module;
    use crate::typing::Type;

    let source = "fn add(a: int, b: int) int { a + b }";
    let path = ModulePath::from("test");
    let module = parse_as_module(&source, path.clone()).expect("parsing error");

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
                value: Some(Expr::BinaryExpression {
                    lhs: Box::new(Expr::Identifier {
                        name: Identifier::from("a"),
                        typ: Type::Undefined,
                    }),
                    op: BinaryOperator::Add,
                    rhs: Box::new(Expr::Identifier {
                        name: Identifier::from("b"),
                        typ: Type::Undefined,
                    }),
                    typ: Type::Undefined,
                }),
                typ: Type::Undefined,
            }),
            location: Location { line_col: (1, 1) },
        }],
        path,
    };

    assert_eq!(module, expected_module);
}
