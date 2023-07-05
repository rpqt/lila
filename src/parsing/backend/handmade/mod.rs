// In progress parser from scratch

use crate::lex::Token;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
pub enum NodeType {
    Document, // This is the root node
    LineComment,
    FunctionDefinition,
    FunctionParam,
    VariableName(String),
    Type(String),
}

use NodeType::*;

pub struct Node {
    kind: NodeType,
    parent: Option<Rc<RefCell<Node>>>,
    children: Vec<Box<Node>>,
}

impl Node {
    fn new() -> Self {
        Node::default()
    }

    fn with_kind(&mut self, kind: NodeType) -> &mut Self {
        self.kind = kind;
        self
    }

    fn with_children(&mut self, children: Vec<Node>) -> &mut Self {
        for child in children {
            self.push_child(child);
        }
        self
    }

    fn push_child(&mut self, mut child: Node) {
        child.parent = Some(Rc::new(RefCell::new(*self)));
        self.children.push(Box::new(child));
    }

    pub fn print_tree(&self) {
        self.print_tree_rec(0);
    }

    fn print_tree_rec(&self, indent: u8) {
        for _ in 1..=indent {
            print!(" ");
        }
        println!("{:?}", self.kind);
        for child in &self.children {
            child.print_tree_rec(indent + 2);
        }
    }
}

impl Default for Node {
    fn default() -> Self {
        Node {
            kind: Document,
            parent: None,
            children: Vec::new(),
        }
    }
}

impl From<NodeType> for Node {
    fn from(value: NodeType) -> Self {
        Node {
            kind: value,
            ..Node::default()
        }
    }
}

#[derive(Debug)]
pub enum SyntaxError {
    FuncExpectedIdentifier,
    FuncExpectedLeftParenthesisAfterIdentifier,
    UnexpectedToken,
}

pub struct Parser {}

impl Parser {
    pub fn new() -> Self {
        Parser {}
    }

    pub fn parse_tokens(&mut self, tokens: Vec<Token>) -> Result<Node, SyntaxError> {
        let mut tokens = tokens.iter().peekable();
        let mut root_node = Node::new();

        while let Some(token) = tokens.next() {
            let node_or_err = match token {
                Token::LineComment => Ok(Node {
                    kind: LineComment,
                    ..Node::default()
                }),

                Token::Func => {
                    let identifier = if let Some(ident) = tokens.next() {
                        match ident {
                            Token::Identifier(id) => Some(id),
                            _ => return Err(SyntaxError::FuncExpectedIdentifier),
                        }
                    } else {
                        None
                    };

                    if let Some(Token::LeftParenthesis) = tokens.next() {
                    } else {
                        return Err(SyntaxError::FuncExpectedLeftParenthesisAfterIdentifier);
                    };

                    let mut params: Vec<Node> = Vec::new();
                    while let Some(Token::Identifier(_)) = tokens.peek() {
                        if let Some(Token::Identifier(param_name)) = tokens.next() {
                            if let Some(Token::Colon) = tokens.next() {
                                if let Some(Token::Identifier(type_name)) = tokens.next() {
                                    let mut node =
                                        Node::new().with_kind(FunctionParam).with_children(vec![
                                            VariableName(param_name.into()).into(),
                                            Type(type_name.into()).into(),
                                        ]);
                                    params.push(*node);
                                }
                            }
                        }
                    }
                    let node = Node::from(NodeType::FunctionDefinition).with_children(params);
                    Ok(*node)
                }

                _ => Err(SyntaxError::UnexpectedToken),
            };
            if let Ok(node) = node_or_err {
                root_node.push_child(node);
            } else {
            };
        }
        Ok(root_node)
    }
}
