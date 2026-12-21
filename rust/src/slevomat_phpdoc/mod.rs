//! What Slevomat's annotation helpers use of phpstan/phpdoc-parser 2.4.1: its
//! lexer, parsers, node traversal and format-preserving printer. Port of blink's
//! `slevomat_phpdoc.go`.

mod docs;
mod parse;
mod print;

pub use docs::*;
pub use parse::*;
pub use print::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokType {
    Reference,
    Union,
    Intersection,
    Nullable,
    OpenParentheses,
    CloseParentheses,
    OpenAngleBracket,
    CloseAngleBracket,
    OpenSquareBracket,
    CloseSquareBracket,
    Comma,
    Variadic,
    DoubleColon,
    DoubleArrow,
    Equal,
    OpenPhpdoc,
    ClosePhpdoc,
    PhpdocTag,
    DoctrineTag,
    Float,
    Integer,
    SingleQuotedString,
    DoubleQuotedString,
    DoctrineAnnotationString,
    Identifier,
    ThisVariable,
    Variable,
    HorizontalWs,
    PhpdocEol,
    Other,
    End,
    Colon,
    Wildcard,
    OpenCurlyBracket,
    CloseCurlyBracket,
    Negated,
    Arrow,
    Comment,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub v: String,
    pub t: TokType,
    pub line: usize,
}

/// Index of a node in its Tree.
pub type NodeId = usize;

pub const NEGATED: u8 = 1;
pub const OPTIONAL: u8 = 2;
pub const REFERENCE: u8 = 4;
pub const VARIADIC: u8 = 8;
pub const UNSEALED: u8 = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Field {
    Node(Option<NodeId>),
    List(Vec<NodeId>),
}

/// A phpdoc-parser node. kind is its class name, fields its node-valued
/// properties in declaration order, which is the order the traverser and the
/// printer walk them in. start and end are token indexes, None when unknown.
#[derive(Clone, Debug, Default)]
pub struct Node {
    pub kind: &'static str,
    pub start: Option<usize>,
    pub end: Option<usize>,
    pub fields: Vec<Field>,
    /// IdentifierTypeNode::$name, ConstFetchNode::$name, PhpDocTagNode::$name,
    /// TemplateTagValueNode::$name, TypeAliasTagValueNode::$alias and
    /// TypeAliasImportTagValueNode::$importedAlias.
    pub name: String,
    /// ConstFetchNode::$className.
    pub class_name: String,
    /// TypeAliasImportTagValueNode::$importedAs.
    pub imported_as: String,
    /// What a ConstExprNode prints as, ArrayShapeNode::$kind,
    /// CallableTypeParameterNode::$parameterName and
    /// ConditionalTypeForParameterNode::$parameterName.
    pub text: String,
    pub flags: u8,
    /// GenericTypeNode::$variances.
    pub variances: Vec<String>,
    /// The Attribute::ORIGINAL_NODE of a clone.
    pub orig: Option<NodeId>,
}

impl Node {
    pub fn has(&self, flag: u8) -> bool {
        self.flags & flag != 0
    }
}

/// All nodes of one parsed doc comment and its clones. Go compares *pdNode
/// pointers; here the NodeId is the identity.
#[derive(Clone, Debug, Default)]
pub struct Tree {
    pub nodes: Vec<Node>,
}

impl Tree {
    pub fn add(&mut self, kind: &'static str, fields: Vec<Field>) -> NodeId {
        self.nodes.push(Node {
            kind,
            fields,
            ..Node::default()
        });
        self.nodes.len() - 1
    }

    pub fn ident(&mut self, name: &str) -> NodeId {
        let id = self.add("IdentifierTypeNode", Vec::new());
        self.nodes[id].name = name.to_string();
        id
    }

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id]
    }

    pub fn node_mut(&mut self, id: NodeId) -> &mut Node {
        &mut self.nodes[id]
    }

    /// The tag value of a PhpDocTagNode.
    pub fn value(&self, tag: NodeId) -> NodeId {
        match &self.nodes[tag].fields[0] {
            Field::Node(Some(v)) => *v,
            _ => unreachable!("a tag has a value"),
        }
    }

    /// The node in the field, for fields that hold one.
    pub fn child(&self, id: NodeId, field: usize) -> Option<NodeId> {
        match self.nodes[id].fields.get(field) {
            Some(Field::Node(n)) => *n,
            _ => None,
        }
    }

    /// The nodes in the field, for fields that hold a list.
    pub fn list(&self, id: NodeId, field: usize) -> &[NodeId] {
        match self.nodes[id].fields.get(field) {
            Some(Field::List(l)) => l,
            _ => &[],
        }
    }
}
