use crate::lexer::{Token, TokenType};

#[derive(Debug, PartialEq, Clone)]
pub enum BinaryOp {
    Add, // +
    Sub, // -
    Mul, // *
    Div, // /
    Mod, // %
    Eq,  // ==
    NotEq, // !=
    Lt, // <
    Gt, // >
    LtEq, // <=
    GtEq, // >=
    And, // &&
    Or // ||
}

#[derive(Debug, PartialEq, Clone)]
pub enum UnaryOp {
    Neg, // -
    Not, // !
    Ref, // &
    Deref // *
}

#[derive(Debug, PartialEq, Clone)]
pub enum ASTFuncEXPR {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Ident(String),
    Unary {
        op: UnaryOp,
        expr: Box<ASTFuncEXPR>,
    },
    Binary {
        op: BinaryOp,
        left: Box<ASTFuncEXPR>,
        right: Box<ASTFuncEXPR>,
    },
    Call {
        callee: String,
        args: Vec<ASTFuncEXPR>,
    },
    CppBlock(String),
    FieldAccess {
        target: Box<ASTFuncEXPR>,
        field: String,
    },
    MethodCall {
        target: Box<ASTFuncEXPR>,
        method: String,
        args: Vec<ASTFuncEXPR>,
    },
}

pub fn parse_expr(tokens: &[Token], i: &mut usize) -> Result<ASTFuncEXPR, String> {
    return parse_logical_or(tokens, i);
}

fn parse_logical_or(tokens: &[Token], i: &mut usize) -> Result<ASTFuncEXPR, String> {
    let mut left = parse_logical_and(tokens, i)?;

    while *i < tokens.len() && tokens[*i].ty == TokenType::Or {
        *i += 1;
        let right = parse_logical_and(tokens, i)?;
        left = ASTFuncEXPR::Binary {
            op: BinaryOp::Or,
            left: Box::new(left),
            right: Box::new(right),
        };
    }
    return Ok(left);
}

fn parse_logical_and(tokens: &[Token], i: &mut usize) -> Result<ASTFuncEXPR, String> {
    let mut left = parse_equality(tokens, i)?;

    while *i < tokens.len() && tokens[*i].ty == TokenType::And {
        *i += 1;
        let right = parse_equality(tokens, i)?;
        left = ASTFuncEXPR::Binary {
            op: BinaryOp::And,
            left: Box::new(left),
            right: Box::new(right),
        };
    }
    return Ok(left);
}

fn parse_equality(tokens: &[Token], i: &mut usize) -> Result<ASTFuncEXPR, String> {
    let mut left = parse_comparison(tokens, i)?;

    while *i < tokens.len() {
        let op = match tokens[*i].ty {
            TokenType::Eql => BinaryOp::Eq,
            TokenType::NEql => BinaryOp::NotEq,
            _ => break,
        };
        *i += 1;
        let right = parse_comparison(tokens, i)?;
        left = ASTFuncEXPR::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        };
    }
    return Ok(left);
}

fn parse_comparison(tokens: &[Token], i: &mut usize) -> Result<ASTFuncEXPR, String> {
    let mut left = parse_additive(tokens, i)?;

    while *i < tokens.len() {
        let op = match tokens[*i].ty {
            TokenType::ArrowOpen => BinaryOp::Lt, // <
            TokenType::ArrowClose => BinaryOp::Gt, // >
            TokenType::LOE => BinaryOp::LtEq, // <=
            TokenType::GOE => BinaryOp::GtEq, // >=
            _ => break,
        };
        *i += 1;
        let right = parse_additive(tokens, i)?;
        left = ASTFuncEXPR::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        };
    }
    return Ok(left);
}

fn parse_additive(tokens: &[Token], i: &mut usize) -> Result<ASTFuncEXPR, String> {
    let mut left = parse_multiplicative(tokens, i)?;

    while *i < tokens.len() {
        let op = match tokens[*i].ty {
            TokenType::Add => BinaryOp::Add,
            TokenType::Sub => BinaryOp::Sub,
            _ => break,
        };
        *i += 1;
        let right = parse_multiplicative(tokens, i)?;
        left = ASTFuncEXPR::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        };
    }
    return Ok(left);
}

fn parse_multiplicative(tokens: &[Token], i: &mut usize) -> Result<ASTFuncEXPR, String> {
    let mut left = parse_unary(tokens, i)?;

    while *i < tokens.len() {
        let op = match tokens[*i].ty {
            TokenType::Mul => BinaryOp::Mul,
            TokenType::Div => BinaryOp::Div,
            TokenType::Modulo => BinaryOp::Mod,
            _ => break,
        };
        *i += 1;
        let right = parse_unary(tokens, i)?;
        left = ASTFuncEXPR::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        };
    }
    Ok(left)
}

fn parse_unary(tokens: &[Token], i: &mut usize) -> Result<ASTFuncEXPR, String> {
    if *i >= tokens.len() {
        return Err("unexpected EOF in expression".to_string());
    }

    match tokens[*i].ty {
        TokenType::Sub => {
            *i += 1;
            let expr = parse_unary(tokens, i)?;
            return Ok(ASTFuncEXPR::Unary {
                op: UnaryOp::Neg,
                expr: Box::new(expr),
            });
        }
        TokenType::Not => {
            *i += 1;
            let expr = parse_unary(tokens, i)?;
            return Ok(ASTFuncEXPR::Unary {
                op: UnaryOp::Not,
                expr: Box::new(expr),
            });
        }
        TokenType::And => {
            *i += 1;
            let expr = parse_unary(tokens, i)?;
            return Ok(ASTFuncEXPR::Unary {
                op: UnaryOp::Ref,
                expr: Box::new(expr),
            });
        }
        TokenType::Mul => {
            *i += 1;
            let expr = parse_unary(tokens, i)?;
            return Ok(ASTFuncEXPR::Unary {
                op: UnaryOp::Deref,
                expr: Box::new(expr),
            });
        }
        _ => parse_primary(tokens, i),
    }
}

fn parse_primary(tokens: &[Token], i: &mut usize) -> Result<ASTFuncEXPR, String> {
    if *i >= tokens.len() {
        return Err("unexpected EOF in expression".to_string());
    }

    // 1. Parsujemy bazowy element
    let mut expr = match &tokens[*i].ty {
        TokenType::Int(n) => {
            let val = *n;
            *i += 1;
            ASTFuncEXPR::Int(val)
        }
        TokenType::Float(f) => {
            let val = *f;
            *i += 1;
            ASTFuncEXPR::Float(val)
        }
        TokenType::Bool(b) => {
            let val = *b;
            *i += 1;
            ASTFuncEXPR::Bool(val)
        }
        TokenType::String(s) => {
            let val = s.clone();
            *i += 1;
            ASTFuncEXPR::String(val)
        }
        TokenType::CppBlock(code) => {
            let val = code.clone();
            *i += 1;
            ASTFuncEXPR::CppBlock(val)
        }
        TokenType::Name(name) => {
            let callee = name.clone();
            *i += 1;

            if *i < tokens.len() && tokens[*i].ty == TokenType::PrencOpen {
                *i += 1; // skip '('
                let mut args = Vec::new();
                if *i < tokens.len() && tokens[*i].ty != TokenType::PrencClose {
                    loop {
                        args.push(parse_expr(tokens, i)?);
                        if *i >= tokens.len() {
                            return Err("expected ',' or ')' in function arguments".to_string());
                        }
                        match tokens[*i].ty {
                            TokenType::Comma => *i += 1,
                            TokenType::PrencClose => {
                                *i += 1;
                                break;
                            }
                            _ => return Err(format!("unexpected token in args: {:?}", tokens[*i])),
                        }
                    }
                } else if *i < tokens.len() && tokens[*i].ty == TokenType::PrencClose {
                    *i += 1;
                }
                ASTFuncEXPR::Call { callee, args }
            } else {
                ASTFuncEXPR::Ident(callee)
            }
        }
        TokenType::PrencOpen => {
            *i += 1; // skip '('
            let inner = parse_expr(tokens, i)?;
            if *i >= tokens.len() || tokens[*i].ty != TokenType::PrencClose {
                return Err("missing ')' after expression".to_string());
            }
            *i += 1; // skip ')'
            inner
        }
        other => return Err(format!("unexpected token in expression: {:?}", other)),
    };

    // 2. Łańcuch dostępu przez kropkę: .c_str(), .x, itp.
    while *i < tokens.len() && tokens[*i].ty == TokenType::Dot {
        *i += 1; // skip '.'

        let member_name = match &tokens[*i].ty {
            TokenType::Name(n) => n.clone(),
            other => return Err(format!("expected member name after '.', got: {:?}", other)),
        };
        *i += 1;

        // Sprawdzamy czy to wywołanie metody: obj.method(...)
        if *i < tokens.len() && tokens[*i].ty == TokenType::PrencOpen {
            *i += 1; // skip '('
            let mut args = Vec::new();
            if *i < tokens.len() && tokens[*i].ty != TokenType::PrencClose {
                loop {
                    args.push(parse_expr(tokens, i)?);
                    if *i >= tokens.len() {
                        return Err("expected ',' or ')' in method call".to_string());
                    }
                    match tokens[*i].ty {
                        TokenType::Comma => *i += 1,
                        TokenType::PrencClose => {
                            *i += 1;
                            break;
                        }
                        _ => return Err(format!("unexpected token in method args: {:?}", tokens[*i])),
                    }
                }
            } else if *i < tokens.len() && tokens[*i].ty == TokenType::PrencClose {
                *i += 1;
            }

            expr = ASTFuncEXPR::MethodCall {
                target: Box::new(expr),
                method: member_name,
                args,
            };
        } else {
            expr = ASTFuncEXPR::FieldAccess {
                target: Box::new(expr),
                field: member_name,
            };
        }
    }

    return Ok(expr);
}