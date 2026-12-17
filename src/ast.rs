#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Type {
    Int,
    String,
    Void,
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Int => write!(f, "int"),
            Self::String => write!(f, "string"),
            Self::Void => write!(f, "void"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
}

impl Operator {
    pub fn priority(&self) -> u8 {
        match self {
            Self::Add | Self::Subtract => 2,
            Self::Multiply | Self::Divide | Self::Modulo => 3,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum UnaryOperator {
    Negate,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Expr {
    Number(i64),
    String(String),
    Identifier(String),

    Binary {
        left: Box<Expr>,
        operator: Operator,
        right: Box<Expr>,
    },

    Unary {
        operator: UnaryOperator,
        operand: Box<Expr>,
    },

    Call {
        name: String,
        arguments: Vec<Expr>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Statement {
    Let {
        name: String,
        var_type: Type,
        value: Expr,
    },

    Assign {
        name: String,
        value: Expr,
    },

    Call(Expr),

    Function {
        name: String,
        return_type: Type,
        parameters: Vec<(Type, String)>,
        body: Vec<Statement>,
    },

    Return(Option<Expr>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_addition() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Number(10)),
            operator: Operator::Add,
            right: Box::new(Expr::Number(20)),
        };

        assert_eq!(
            format!("{expr:?}"),
            "Binary { left: Number(10), operator: Add, right: Number(20) }"
        );
    }

    #[test]
    fn builds_string() {
        let expr = Expr::String("Hello world".into());

        assert_eq!(expr, Expr::String("Hello world".into()));
    }
}
