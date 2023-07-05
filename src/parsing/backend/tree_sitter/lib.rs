use tree_sitter::{self, Language, Parser, TreeCursor};

enum Ast {
    FuncDef(FuncDef),
    Expr(Expr),
    Module(Vec<Ast>),
    Block(Vec<Statement>, Option<Expr>),
    Statement(Statement),
}

enum BinaryOperator {
    Add,
    Sub,
    Mul,
    Div,
}

enum Expr {
    BinaryExpression(Box<Expr>, BinaryOperator, Box<Expr>),
}

enum Statement {
    AssignStatement(Identifier, Expr),
}

type Identifier = String;
type Type = String;

struct Parameter {
    name: Identifier,
    typ: Type,
}

struct FuncDef {
    name: Identifier,
    parameters: Vec<Parameter>,
    return_type: Option<Type>,
    body: Box<Ast>,
}

#[derive(Debug)]
struct AstError {
    message: String,
}

impl AstError {
    fn new(message: &str) -> Self {
        AstError {
            message: message.into(),
        }
    }
}

extern "C" {
    fn tree_sitter_krone() -> Language;
}

struct TreeCursorChildrenIter<'a, A: AsRef<[u8]>> {
    source: A,
    cursor: &'a mut TreeCursor<'a>,
    on_child: bool,
}

impl<'a, A: AsRef<[u8]>> Iterator for TreeCursorChildrenIter<'a, A> {
    type Item = Result<Ast, AstError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.on_child {
            if self.cursor.goto_next_sibling() {
                Some(parse_from_cursor(&self.source, self.cursor))
            } else {
                self.cursor.goto_parent();
                None
            }
        } else {
            if self.cursor.goto_first_child() {
                self.on_child = true;
                Some(parse_from_cursor(&self.source, self.cursor))
            } else {
                None
            }
        }
    }
}

fn iter_children<'a, A: AsRef<[u8]>>(
    source: A,
    cursor: &'a mut TreeCursor<'a>,
) -> TreeCursorChildrenIter<'a, A> {
    TreeCursorChildrenIter {
        source,
        cursor,
        on_child: false,
    }
}

fn parse_from_cursor<'a>(
    source: impl AsRef<[u8]>,
    cursor: &'a mut TreeCursor<'a>,
) -> Result<Ast, AstError> {
    match cursor.node().kind() {
        "block" => {
            let mut statements = Vec::new();
            let mut value = None;

            for child in iter_children(source, cursor) {
                match child.unwrap() {
                    Ast::Statement(statement) => {
                        if value.is_none() {
                            statements.push(statement);
                        } else {
                            return Err(AstError::new(
                                "cannot have a statement after an expression in a block",
                            ));
                            // perhaps there is a missing semicolon ;
                        }
                    }
                    Ast::Expr(expr) => value = Some(expr),
                    _ => return Err(AstError::new("invalid node type")),
                };
            }

            let block = Ast::Block(statements, value);
            Ok(block)
        }

        "function_definition" => {
            // 1: name
            assert!(cursor.goto_first_child());
            assert!(cursor.field_name() == Some("name"));
            let name: String = cursor
                .node()
                .utf8_text(source.as_ref())
                .expect("utf8 error")
                .into();

            // 2: parameters
            assert!(cursor.goto_next_sibling());
            assert!(cursor.field_name() == Some("parameters"));
            let mut parameters = Vec::new();

            if cursor.goto_first_child() {
                loop {
                    let param = cursor.node();

                    assert!(cursor.goto_first_child());
                    let name = cursor
                        .node()
                        .utf8_text(source.as_ref())
                        .expect("utf8 error")
                        .into();

                    assert!(cursor.goto_next_sibling());
                    let typ = cursor
                        .node()
                        .utf8_text(source.as_ref())
                        .expect("utf8 error")
                        .into();

                    cursor.goto_parent();

                    parameters.push(Parameter { name, typ });

                    if !cursor.goto_next_sibling() {
                        break;
                    }
                }

                cursor.goto_parent();
            }

            // 3: return type
            assert!(cursor.goto_next_sibling());
            assert!(cursor.field_name() == Some("return_type"));
            let return_type = Some(
                cursor
                    .node()
                    .utf8_text(source.as_ref())
                    .expect("utf8 error")
                    .into(),
            );

            // 4: body
            assert!(cursor.goto_next_sibling());
            assert!(cursor.field_name() == Some("body"));
            let body = parse_from_cursor(source, cursor).unwrap();
            let body = Box::new(body);

            Ok(Ast::FuncDef(FuncDef {
                name,
                parameters,
                return_type,
                body,
            }))
        }

        _ => panic!("unexpected node kind: {}", cursor.node().kind()),
    }
}

fn parse_with_tree_sitter(source: impl AsRef<[u8]>) -> Result<Ast, AstError> {
    let mut parser = Parser::new();
    let language = unsafe { tree_sitter_krone() };
    parser.set_language(language).unwrap();

    let tree = parser.parse(&source, None).unwrap();

    let mut cursor = tree.walk();
    let node = cursor.node();
    assert!(node.kind() == "source_file");
    let mut top_level_nodes = Vec::new();

    for node in iter_children(source, &mut cursor) {
        let node = node.unwrap();
        match node {
            Ast::FuncDef(_) => top_level_nodes.push(node),
            _ => panic!("unexpected top-level node type"),
        };
    }

    Ok(Ast::Module(top_level_nodes))
}
