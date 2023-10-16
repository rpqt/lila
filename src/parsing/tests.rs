#[test]
fn test_addition_function() {
    use crate::parsing::backend::pest::parse_as_module;
    use crate::{
        ast::untyped::module::Module,
        ast::untyped::*,
        ast::ModulePath,
        typing::Type,
    };

    let source = "fn add(a: int, b: int) int { a + b }";
    let path = ModulePath::from("test");
    let module = parse_as_module(&source, path.clone()).expect("parsing error");

    let expected_module = Module {
        file: None,
        imports: vec![],
        definitions: vec![Definition::FunctionDefinition(FunctionDefinition {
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
                value: Some(Expr::BinaryExpression(
                    Box::new(Expr::Identifier(Identifier::from("a"))),
                    BinaryOperator::Add,
                    Box::new(Expr::Identifier(Identifier::from("b"))),
                )),
            }),
            line_col: (1, 1),
        })],
        path,
    };

    assert_eq!(module, expected_module);
}
