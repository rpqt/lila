use anyhow::{anyhow, bail, ensure};
use tree_sitter::{Node, TreeCursor};

use crate::ast::*;

pub struct Parser(tree_sitter::Parser);

impl Default for Parser {
    fn default() -> Self {
        let mut parser = tree_sitter::Parser::new();
        let language = tree_sitter_lila::language();
        parser.set_language(&language).unwrap();

        Self(parser)
    }
}

struct SourceParsingContext<'a> {
    source: &'a str,
    source_id: SourceId,
    cursor: &'a mut TreeCursor<'a>,
}

impl<'a> SourceParsingContext<'a> {
    fn span(&self) -> Span {
        Span {
            source: self.source_id,
            start: self.cursor.node().start_byte(),
            end: self.cursor.node().end_byte(),
        }
    }

    fn iter_children(&'a mut self) -> NodeIterator<'a> {
        NodeIterator {
            is_child: false,
            cursor: self.cursor,
        }
    }
}

struct NodeIterator<'a> {
    is_child: bool,
    cursor: &'a mut TreeCursor<'a>,
}

impl<'a> Iterator for NodeIterator<'a> {
    type Item = Node<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_child {
            match self.cursor.goto_next_sibling() {
                true => Some(self.cursor.node()),
                false => None,
            }
        } else {
            match self.cursor.goto_first_child() {
                true => Some(self.cursor.node()),
                false => None,
            }
        }
    }
}

impl Parser {
    fn parse_param<'a>(&self, ctx: &mut SourceParsingContext) -> anyhow::Result<Parameter> {
        ensure!(ctx.cursor.goto_first_child());
        let name = ctx
            .cursor
            .node()
            .utf8_text(ctx.source.as_ref())
            .expect("utf8 error")
            .into();

        ensure!(ctx.cursor.goto_next_sibling());
        let typ = ctx
            .cursor
            .node()
            .utf8_text(ctx.source.as_ref())
            .expect("utf8 error")
            .into();

        ctx.cursor.goto_parent();

        Ok(Parameter { name, typ })
    }

    fn parse_function<'a>(
        &self,
        ctx: &mut SourceParsingContext,
    ) -> anyhow::Result<FunctionDefinition> {
        let span = ctx.span();

        // 1: name
        assert!(ctx.cursor.goto_first_child());
        assert!(ctx.cursor.field_name() == Some("name"));
        let name: String = ctx
            .cursor
            .node()
            .utf8_text(ctx.source.as_ref())
            .expect("utf8 error")
            .into();

        // 2: parameters
        assert!(ctx.cursor.goto_next_sibling());
        assert!(ctx.cursor.field_name() == Some("parameters"));
        let mut parameters = Vec::new();

        if ctx.cursor.goto_first_child() {
            loop {
                let param = self.parse_param(ctx)?;

                parameters.push(param);

                if !ctx.cursor.goto_next_sibling() {
                    break;
                }
            }

            ctx.cursor.goto_parent();
        }

        // 3: return type
        assert!(ctx.cursor.goto_next_sibling());
        assert!(ctx.cursor.field_name() == Some("return_type"));
        let return_type = Some(ctx.cursor.node().utf8_text(ctx.source.as_ref())?.into());
        let return_type_span = Some(ctx.span());

        // 4: body
        assert!(ctx.cursor.goto_next_sibling());
        assert!(ctx.cursor.field_name() == Some("body"));
        let body = Box::new(self.parse_block(ctx)?);

        Ok(FunctionDefinition {
            name,
            parameters,
            return_type,
            return_type_span,
            body,
            span,
        })
    }

    fn parse_block(&self, ctx: &mut SourceParsingContext) -> anyhow::Result<Block> {
        let mut statements = Vec::new();
        let mut value = None;

        for child in ctx.iter_children() {
            match child.kind() {
                "statement" => {
                    ensure!(
                        value.is_none(),
                        "cannot have a statement after an expression in a block"
                    );
                    let statement = self.parse_statement(ctx)?;
                    statements.push(statement);
                }
                "expr" => value = Some(self.parse_expr(ctx)),
            };
        }

        let block = Block { statements, value };
        Ok(block)
    }

    fn parse_statement(&self, ctx: &mut SourceParsingContext) -> anyhow::Result<Statement> {
        assert_eq!(ctx.cursor.node().kind(), "statement");

        ctx.cursor.Some(statement)
    }

    fn parse_expr(&self, ctx: &mut SourceParsingContext) -> anyhow::Result<Expr> {
        assert_eq!(ctx.cursor.node().kind(), "expr");

        Some()
    }
}

impl crate::parsing::Parser for Parser {
    fn parse_as_module(
        &mut self,
        source: &str,
        path: ModulePath,
        id: SourceId,
    ) -> anyhow::Result<Module> {
        let tree = self.0.parse(&source, None).unwrap();

        let mut cursor = tree.walk();
        {
            let node = cursor.node();
            assert!(node.kind() == "source_file");
        }

        let ctx = SourceParsingContext {
            source,
            source_id: id,
            cursor: &mut cursor,
        };

        let mut module = Module::new(path);

        Ok(module)
    }
}
