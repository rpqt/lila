use std::fs;
use std::path::Path;

use expr::BinaryExpression;
use pest::iterators::Pair;
use pest::pratt_parser::PrattParser;
use pest::Parser as PestParser;
use ReturnStatement;

use crate::ast::*;
use crate::typing::Type;

#[derive(pest_derive::Parser)]
#[grammar = "parsing/backend/pest/grammar.pest"]
struct LilaParser;

use lazy_static;
lazy_static::lazy_static! {
    static ref PRATT_PARSER: PrattParser<Rule> = {
        use pest::pratt_parser::{Assoc::*, Op};
        use Rule::*;

        // Precedence is defined lowest to highest
        PrattParser::new()
            .op(Op::infix(and, Left))
            .op(Op::infix(or, Left))
            .op(Op::prefix(not))
            .op(Op::infix(equal, Left) | Op::infix(not_equal, Left))
            .op(Op::infix(add, Left) | Op::infix(subtract, Left))
            .op(Op::infix(modulo, Left))
            .op(Op::infix(multiply, Left) | Op::infix(divide, Left))
    };
}

#[derive(Default)]
pub struct Parser {
    source: SourceId,
}

impl crate::parsing::Parser for Parser {
    fn parse_file(&mut self, path: &Path, id: SourceId) -> anyhow::Result<Module> {
        let source = fs::read_to_string(path)?;
        let module_path = ModulePath::from(path);
        let mut module = self.parse_as_module(&source, module_path, id)?;
        module.file = Some(path.to_owned());
        Ok(module)
    }

    fn parse_as_module(
        &mut self,
        source: &str,
        path: ModulePath,
        id: SourceId,
    ) -> anyhow::Result<Module> {
        self.source = id;
        let mut pairs = LilaParser::parse(Rule::source_file, source)?;

        assert!(pairs.len() == 1);
        let module = self.parse_module(pairs.next().unwrap().into_inner().next().unwrap(), path);

        Ok(module)
    }
}

impl Parser {
    fn parse_module(&self, pair: Pair<Rule>, path: ModulePath) -> Module {
        assert!(pair.as_rule() == Rule::module_items);

        let mut module = Module::new(path);

        let pairs = pair.into_inner();
        for pair in pairs {
            match pair.as_rule() {
                Rule::definition => {
                    let def = self.parse_definition(pair.into_inner().next().unwrap());
                    match def {
                        Definition::FunctionDefinition(func) => module.functions.push(func),
                    }
                }
                Rule::use_statement => {
                    let path = self.parse_import(pair.into_inner().next().unwrap());
                    module.imports.push(path);
                }
                _ => panic!("unexpected rule in source_file: {:?}", pair.as_rule()),
            }
        }

        module
    }

    fn parse_block(&self, pair: Pair<Rule>) -> Block {
        let mut statements = vec![];
        let mut value = None;
        let span = self.make_span(&pair);

        for pair in pair.into_inner() {
            match pair.as_rule() {
                Rule::statement => statements.push(self.parse_statement(pair)),
                Rule::expr => value = Some(self.parse_expression(pair)),
                _ => panic!("unexpected rule {:?} in block", pair.as_rule()),
            }
        }

        Block {
            statements,
            value,
            typ: Type::Undefined,
            span: Some(span),
        }
    }

    fn parse_statement(&self, pair: Pair<Rule>) -> Statement {
        let pair = pair.into_inner().next().unwrap();
        let span = self.make_span(&pair);

        match pair.as_rule() {
            Rule::assign_statement => {
                let mut pairs = pair.into_inner();
                let identifier = pairs.next().unwrap().as_str().to_string();
                let expr = self.parse_expression(pairs.next().unwrap());
                Statement::AssignStatement {
                    lhs: identifier,
                    rhs: Box::new(expr),
                    span,
                }
            }
            Rule::declare_statement => {
                let mut pairs = pair.into_inner();
                let identifier = pairs.next().unwrap().as_str().to_string();
                let expr = self.parse_expression(pairs.next().unwrap());
                Statement::DeclareStatement {
                    lhs: identifier,
                    rhs: Box::new(expr),
                    span,
                }
            }
            Rule::return_statement => {
                let expr = pair
                    .into_inner()
                    .next()
                    .map(|expr| self.parse_expression(expr));
                Statement::ReturnStatement(ReturnStatement { expr, span })
            }
            Rule::call_statement => {
                let call = self.parse_call(pair.into_inner().next().unwrap());
                Statement::CallStatement {
                    call: Box::new(call),
                    span,
                }
            }
            Rule::use_statement => {
                let import = self.parse_import(pair.into_inner().next().unwrap());
                Statement::UseStatement {
                    import: Box::new(import),
                    span,
                }
            }
            Rule::if_statement => {
                let mut pairs = pair.into_inner();
                let condition = self.parse_expression(pairs.next().unwrap());
                let block = self.parse_block(pairs.next().unwrap());
                if pairs.next().is_some() {
                    todo!("implement if-statements with else branch (and else if)")
                }
                Statement::IfStatement {
                    condition: Box::new(condition),
                    then_block: Box::new(block),
                    span,
                }
            }
            Rule::while_statement => {
                let mut pairs = pair.into_inner();
                let condition = self.parse_expression(pairs.next().unwrap());
                let block = self.parse_block(pairs.next().unwrap());
                Statement::WhileStatement {
                    condition: Box::new(condition),
                    loop_block: Box::new(block),
                    span,
                }
            }
            _ => unreachable!("unexpected rule '{:?}' in parse_statement", pair.as_rule()),
        }
    }

    fn parse_import(&self, pair: Pair<Rule>) -> Import {
        Import(pair.as_str().to_string())
    }

    fn parse_call(&self, pair: Pair<Rule>) -> Call {
        let mut pairs = pair.into_inner();
        // TODO: support calls on more than identifiers (needs grammar change)

        let pair = pairs.next().unwrap();
        let callee = SExpr {
            expr: Expr::Identifier {
                name: pair.as_str().to_string(),
                typ: Type::Undefined,
            },
            span: self.make_span(&pair),
        };
        let args: Vec<SExpr> = pairs
            .next()
            .unwrap()
            .into_inner()
            .map(|arg| self.parse_expression(arg))
            .collect();

        Call {
            callee: Box::new(callee),
            args,
            typ: Type::Undefined,
        }
    }

    fn parse_expression(&self, pair: Pair<Rule>) -> SExpr {
        let span = self.make_span(&pair);
        let pairs = pair.into_inner();
        let mut map = PRATT_PARSER
            .map_primary(|primary| {
                let span = self.make_span(&primary);
                match primary.as_rule() {
                    Rule::integer_literal => SExpr {
                        expr: Expr::IntegerLiteral(primary.as_str().parse().unwrap()),
                        span,
                    },

                    Rule::float_literal => SExpr {
                        expr: Expr::FloatLiteral(primary.as_str().parse().unwrap()),
                        span,
                    },

                    Rule::string_literal => SExpr {
                        expr: Expr::StringLiteral(
                            primary
                                .into_inner()
                                .next()
                                .unwrap()
                                .as_str()
                                .parse()
                                .unwrap(),
                        ),
                        span,
                    },

                    Rule::expr => self.parse_expression(primary),

                    Rule::ident => SExpr {
                        expr: Expr::Identifier {
                            name: primary.as_str().to_string(),
                            typ: Type::Undefined,
                        },
                        span,
                    },

                    Rule::call => SExpr {
                        expr: Expr::Call(Box::new(self.parse_call(primary))),
                        span,
                    },

                    Rule::block => SExpr {
                        expr: Expr::Block(Box::new(self.parse_block(primary))),
                        span,
                    },

                    Rule::if_expr => {
                        let mut pairs = primary.into_inner();
                        let condition = self.parse_expression(pairs.next().unwrap());
                        let true_block = self.parse_block(pairs.next().unwrap());
                        let else_value = self.parse_expression(pairs.next().unwrap());
                        SExpr {
                            expr: Expr::IfExpr {
                                cond: Box::new(condition),
                                then_body: Box::new(true_block),
                                else_body: Box::new(else_value),
                                typ: Type::Undefined,
                            },
                            span,
                        }
                    }

                    Rule::boolean_literal => SExpr {
                        expr: Expr::BooleanLiteral(match primary.as_str() {
                            "true" => true,
                            "false" => false,
                            _ => unreachable!(),
                        }),
                        span,
                    },

                    _ => unreachable!(
                        "Unexpected rule '{:?}' in primary expression",
                        primary.as_rule()
                    ),
                }
            })
            .map_infix(|lhs, op, rhs| {
                let operator = match op.as_rule() {
                    Rule::add => BinaryOperator::Add,
                    Rule::subtract => BinaryOperator::Sub,
                    Rule::multiply => BinaryOperator::Mul,
                    Rule::divide => BinaryOperator::Div,
                    Rule::modulo => BinaryOperator::Modulo,
                    Rule::equal => BinaryOperator::Equal,
                    Rule::not_equal => BinaryOperator::NotEqual,
                    Rule::and => BinaryOperator::And,
                    Rule::or => BinaryOperator::Or,
                    _ => unreachable!(),
                };
                let expr = Expr::BinaryExpression(BinaryExpression {
                    lhs: Box::new(lhs),
                    op: operator,
                    op_span: self.make_span(&op),
                    rhs: Box::new(rhs),
                    typ: Type::Undefined,
                });
                SExpr { expr, span }
            })
            .map_prefix(|op, inner| {
                let operator = match op.as_rule() {
                    Rule::not => UnaryOperator::Not,
                    _ => unreachable!(),
                };
                let expr = Expr::UnaryExpression {
                    op: operator,
                    inner: Box::new(inner),
                };
                SExpr { expr, span }
            });
        map.parse(pairs)
    }

    fn parse_parameter(&self, pair: Pair<Rule>) -> Parameter {
        assert!(pair.as_rule() == Rule::parameter);
        let mut pair = pair.into_inner();
        let name = pair.next().unwrap().as_str().to_string();
        let typ = Type::from(pair.next().unwrap().as_str());
        Parameter { name, typ }
    }

    fn parse_definition(&self, pair: Pair<Rule>) -> Definition {
        match pair.as_rule() {
            Rule::func_def => {
                let span = self.make_span(&pair);
                let mut pairs = pair.into_inner();
                let name = pairs.next().unwrap().as_str().to_string();
                let parameters: Vec<Parameter> = pairs
                    .next()
                    .unwrap()
                    .into_inner()
                    .map(|param| self.parse_parameter(param))
                    .collect();
                let pair = pairs.next().unwrap();
                // Before the block there is an optional return type
                let (return_type, return_type_span, pair) = match pair.as_rule() {
                    Rule::ident => (
                        Some(Type::from(pair.as_str())),
                        Some(self.make_span(&pair)),
                        pairs.next().unwrap(),
                    ),
                    Rule::block => (None, None, pair),
                    _ => unreachable!(
                        "Unexpected rule '{:?}' in function definition, expected return type or block",
                        pair.as_rule()
                    ),
                };
                let body = self.parse_block(pair);
                let body = Box::new(body);
                Definition::FunctionDefinition(FunctionDefinition {
                    name,
                    parameters,
                    return_type,
                    return_type_span,
                    span,
                    body,
                })
            }
            _ => panic!("unexpected node for definition: {:?}", pair.as_rule()),
        }
    }

    fn make_span(&self, pair: &Pair<Rule>) -> Span {
        let span = pair.as_span();
        Span {
            source: self.source,
            start: span.start(),
            end: span.end(),
        }
    }
}
