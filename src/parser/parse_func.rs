use crate::{lexer::{Token, TokenType}, parser::{AST, pre_parse::PreParserFunc, tree::{ASTFuncEXPR, BinaryOp, parse_expr}}, ty::Type};

#[derive(Debug)]
pub enum ASTFuncSTMT {
    Scope(Vec<ASTFuncSTMT>),
    Ret(Option<ASTFuncEXPR>),
    Var((Type, String, Option<ASTFuncEXPR>)),
    Set((String, ASTFuncEXPR)),
    While((ASTFuncEXPR, Box<ASTFuncSTMT>)),
    If((ASTFuncEXPR, Box<ASTFuncSTMT>, Option<Box<ASTFuncSTMT>>)),
    For((Box<ASTFuncSTMT>, Box<ASTFuncSTMT>, Box<ASTFuncSTMT>)),
    Break(),
    Continue(),
    Expr(Box<ASTFuncEXPR>)
}

#[derive(Debug)]
pub struct ASTFunc {
    pub name: String,
    pub ret_ty: Type,
    pub args: Vec<(Type, String)>,
    pub body: ASTFuncSTMT
}

// fn collect_scope<'a>(index: &mut usize, tokens: &'a [Token]) -> &'a[Token] {
//     let mut stack = 0;
//     let start = *index;
//     loop {
//         if tokens[*index].ty == TokenType::FancyOpen {
//             stack += 1;
//         } else if tokens[*index].ty == TokenType::FancyClose {
//             stack -= 1;
//             if stack <= 0 {
//                 break;
//             }
//         } else if tokens[*index].ty == TokenType::Semi {
//             if stack <= 0 {
//                 break;
//             }
//         }

//         *index += 1;
//     }

//     let end = *index;

//     *index += 1;

//     if tokens[start].ty == TokenType::FancyOpen {
//         return &tokens[start + 1..=end - 1];
//     } else {
//         return &tokens[start..=end];
//     }
// }

fn collect_scope<'a>(index: &mut usize, tokens: &'a [Token]) -> &'a [Token] {
    let mut stack = 0;
    let start = *index;
    let starts_with_brace = tokens[start].ty == TokenType::FancyOpen;
    let mut pending_ifs = 0;

    loop {
        let ty = &tokens[*index].ty;

        if stack == 0 {
            if *ty == TokenType::KeyIf {
                pending_ifs += 1;
            } else if *ty == TokenType::KeyElse {
                if pending_ifs > 0 {
                    pending_ifs -= 1;
                }
            }
        }

        if *ty == TokenType::FancyOpen {
            stack += 1;
        } else if *ty == TokenType::FancyClose {
            stack -= 1;
            if stack <= 0 {
                if starts_with_brace {
                    break;
                }
                let next_is_else = *index + 1 < tokens.len() && tokens[*index + 1].ty == TokenType::KeyElse;
                if !next_is_else || pending_ifs == 0 {
                    break;
                }
            }
        } else if *ty == TokenType::Semi {
            if stack <= 0 {
                if starts_with_brace {
                    break;
                }
                let next_is_else = *index + 1 < tokens.len() && tokens[*index + 1].ty == TokenType::KeyElse;
                if !next_is_else || pending_ifs == 0 {
                    break;
                }
            }
        }

        *index += 1;
    }

    let end = *index;
    *index += 1;

    if starts_with_brace {
        return &tokens[start + 1..=end - 1];
    } else {
        return &tokens[start..=end];
    }
}

fn parse_scope(tokens: &[Token]) -> ASTFuncSTMT {
    let mut body = Vec::new();

    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].ty {
            TokenType::FancyOpen => {
                body.push(parse_scope(collect_scope(&mut i, tokens)));
            }
            TokenType::KeyRet => {
                i += 1;
                if tokens[i].ty == TokenType::Semi {
                    body.push(ASTFuncSTMT::Ret(None));
                    i += 1;
                } else {
                    body.push(ASTFuncSTMT::Ret(Some(parse_expr(tokens, &mut i).unwrap())));
                    i += 1;
                }
            }
            TokenType::KeyVar => {
                i += 1;
                let ty = Type::parse_type(&mut i, tokens).unwrap();
                let name = match &tokens[i].ty { TokenType::Name(name) => { name.to_string() } _ => { panic!("pre_parse: unknown func name expected Name got: {:#?}", tokens[i]) }};
                i += 1;

                if tokens[i].ty == TokenType::Semi {
                    body.push(ASTFuncSTMT::Var((ty, name, None)));
                    i += 1;
                } else {
                    i += 1;
                    body.push(ASTFuncSTMT::Var((ty, name.clone(), Some(parse_expr(tokens, &mut i).unwrap()))));
                    i += 1;
                }

            }
            TokenType::KeyWhile => {
                i += 2;
                let expr = parse_expr(tokens, &mut i).unwrap();
                i += 1;
                body.push(ASTFuncSTMT::While((expr, Box::new(parse_scope(collect_scope(&mut i, tokens))))));
            }
            TokenType::KeyIf => {
                i += 2;
                let expr = parse_expr(tokens, &mut i).unwrap();
                i += 1;
                let if_body = Box::new(parse_scope(collect_scope(&mut i, tokens)));
                
                if let Some(tiktok) = tokens.get(i) {
                    if tiktok.ty == TokenType::KeyElse {
                        i += 1;
                        body.push(ASTFuncSTMT::If((expr, if_body, Some(Box::new(parse_scope(collect_scope(&mut i, tokens)))))));
                    } else {
                        body.push(ASTFuncSTMT::If((expr, if_body, None)));
                    }
                } else {
                    body.push(ASTFuncSTMT::If((expr, if_body, None)));
                }
                
            }
            TokenType::KeyFor => {
                todo!("functionality not implemented: for");
            }
            TokenType::KeyBreak => {
                i += 2;
                body.push(ASTFuncSTMT::Break());
            }
            TokenType::KeyContinue => {
                i += 2;
                body.push(ASTFuncSTMT::Continue());
            }
            TokenType::Semi => {
                i += 1;
            }
            _ => {
                let p1s = if let Some(gu) = tokens.get(i + 1) { Some(gu.ty.clone()) } else { None };
                if let Some(p1tok) = p1s {
                    if p1tok == TokenType::Set || p1tok == TokenType::AddSet || p1tok == TokenType::SubSet || p1tok == TokenType::MulSet || p1tok == TokenType::DivSet {
                        let name = match &tokens[i].ty { TokenType::Name(name) => { name.to_string() } _ => { panic!("pre_parse: unknown func name expected Name got: {:#?}", tokens[i]) }};
                        i += 1;

                        if tokens[i].ty == TokenType::Set {
                            i += 1;
                            body.push(ASTFuncSTMT::Set((name, parse_expr(tokens, &mut i).unwrap())));
                            i += 1;
                        } else if tokens[i].ty == TokenType::AddSet {
                            body.push(ASTFuncSTMT::Set((name.clone(), ASTFuncEXPR::Binary { op: BinaryOp::Add, left: Box::new(ASTFuncEXPR::Ident(name)), right: Box::new(parse_expr(tokens, &mut i).unwrap()) })));
                            i += 1;
                        } else if tokens[i].ty == TokenType::SubSet {
                            body.push(ASTFuncSTMT::Set((name.clone(), ASTFuncEXPR::Binary { op: BinaryOp::Sub, left: Box::new(ASTFuncEXPR::Ident(name)), right: Box::new(parse_expr(tokens, &mut i).unwrap()) })));
                            i += 1;
                        } else if tokens[i].ty == TokenType::MulSet {
                            body.push(ASTFuncSTMT::Set((name.clone(), ASTFuncEXPR::Binary { op: BinaryOp::Mul, left: Box::new(ASTFuncEXPR::Ident(name)), right: Box::new(parse_expr(tokens, &mut i).unwrap()) })));
                            i += 1;
                        } else if tokens[i].ty == TokenType::DivSet {
                            body.push(ASTFuncSTMT::Set((name.clone(), ASTFuncEXPR::Binary { op: BinaryOp::Div, left: Box::new(ASTFuncEXPR::Ident(name)), right: Box::new(parse_expr(tokens, &mut i).unwrap()) })));
                            i += 1;
                        }
                    } else {
                        let expr = parse_expr(tokens, &mut i);
                        if let Ok(ex) = expr {
                            body.push(ASTFuncSTMT::Expr(Box::new(ex)));
                        } else {
                            panic!("parse_scope: unexpected token got: {:#?}", tokens[i]);
                        }
                    }
                } else {
                    let expr = parse_expr(tokens, &mut i);
                    if let Ok(ex) = expr {
                        body.push(ASTFuncSTMT::Expr(Box::new(ex)));
                    } else {
                        panic!("parse_scope: unexpected token got: {:#?}", tokens[i]);
                    }
                }                
            }
        }
    }

    return ASTFuncSTMT::Scope(body);
}

pub fn parse_func(func: PreParserFunc) -> AST {    
    return AST::Func(ASTFunc { 
        name: func.name, 
        ret_ty: func.ret_ty, 
        args: func.args, 
        body: parse_scope(&func.body)
    });
}
