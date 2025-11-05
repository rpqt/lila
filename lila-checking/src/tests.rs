use crate::TypeCheckModule;
use lila_ast::typing::{error::*, Type};
use lila_ast::ModulePath;
use lila_parsing::{DefaultParser, Parser};
use pretty_assertions::assert_eq;

#[test]
fn addition_int_and_float() {
    let source = "fn add(a: int, b: float) int { a + b }";
    let mut ast = DefaultParser::default()
        .parse_as_module(source, ModulePath::default(), 0)
        .unwrap();
    let res = ast.type_check();
    assert!(res.is_err_and(|errors| errors.len() == 1
        && matches!(errors[0].kind, TypeErrorKind::InvalidBinaryOperator { .. })));
}

#[test]
fn return_int_instead_of_float() {
    let source = "fn add(a: int, b: int) float { a + b }";
    let mut ast = DefaultParser::default()
        .parse_as_module(source, ModulePath::default(), 0)
        .unwrap();
    let res = ast.type_check();
    assert_eq!(
        res,
        Err(vec![TypeError {
            file: None,
            module: ModulePath::default(),
            function: Some("add".to_string()),
            kind: TypeErrorKind::BlockTypeDoesNotMatchFunctionType {
                block_type: Type::Int,
            }
        }])
    );
}
