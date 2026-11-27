use crate::{lexer::{Token, TokenType}, ty::Type};


#[derive(Debug)]
pub struct PreParserFunc {
    pub name: String,
    pub ret_ty: Type,
    pub args: Vec<(Type, String)>,
    pub tags: Vec<String>,
    pub body: Vec<Token>
}

#[derive(Debug)]
pub enum PreParserOutput {
    CppBlock(String),
    Func(PreParserFunc),
    Enum((String, Type, Vec<(String, Option<i64>)>)),
    Option((String, Vec<(Type, String)>)),
    Struct((String, Vec<(Type, String)>))
}


fn pre_parse_find_body(index: &mut usize, tokens: &[Token]) -> Vec<Token> {
    let mut stack = 0;
    let start = *index;

    loop {
        if tokens[*index].ty == TokenType::FancyOpen {
            stack += 1;
        } else if tokens[*index].ty == TokenType::FancyClose {
            stack -= 1;
            if stack == 0 {
                if *index + 1 < tokens.len() && tokens[*index + 1].ty == TokenType::KeyElse {
                    *index += 1;
                    continue;
                }
                break;
            }
        } else if tokens[*index].ty == TokenType::Semi {
            if stack == 0 {
                if *index + 1 < tokens.len() && tokens[*index + 1].ty == TokenType::KeyElse {
                    *index += 1;
                    continue;
                }
                break;
            }
        }

        *index += 1;
    }

    let end = *index;

    return tokens[start..=end].to_vec();
}

pub fn pre_parse(mut tokens: Vec<Token>) -> Vec<PreParserOutput> {
    tokens.append(&mut vec![Token { ty: TokenType::EOF, line: 0, char: 0, file: "".to_string() }; 50]);
    let mut output = Vec::new();

    let mut i = 0;

    while tokens.len() > i + 50 {
        match &tokens[i].ty {
            TokenType::CppBlock(code) => {
                output.push(PreParserOutput::CppBlock(code.to_string())); 
            }
            TokenType::KeyFunc => {
                i += 1;
                let ret_ty = Type::parse_type(&mut i, &tokens).unwrap();
                let name = match &tokens[i].ty { TokenType::Name(name) => { name.to_string() } _ => { panic!("pre_parse: unknown func name expected Name got: {:#?}", tokens[i]) }};
                i += 1;

                if tokens[i].ty == TokenType::PrencOpen { i += 1; } else { panic!("pre_parse: expected ( got: {:#?}", tokens[i]) };

                let mut args = Vec::new();
                i -= 1;
                'lop: loop {
                    i += 1;
                    if tokens[i].ty == TokenType::PrencClose {
                        break 'lop;
                    } else if tokens[i].ty == TokenType::Comma {
                        i += 1;
                    }

                    let arg_ty = Type::parse_type(&mut i, &tokens).unwrap();
                    let name = match &tokens[i].ty { TokenType::Name(name) => { name.to_string() } _ => { panic!("pre_parse: unknown arg name expected Name got: {:#?}", tokens[i]) }};

                    args.push((arg_ty, name));
                }
                i += 1; // )

                if tokens[i].ty == TokenType::CubeOpen { i += 1; } else { panic!("pre_parse: expected [ got: {:#?}", tokens[i]) };

                let mut tags = Vec::new();
                i -= 1;
                'lopdwa: loop {
                    i += 1;
                    if tokens[i].ty == TokenType::CubeClose {
                        break 'lopdwa;
                    } else if tokens[i].ty == TokenType::Comma {
                        i += 1;
                    }

                    let tag = match &tokens[i].ty { TokenType::Name(name) => { name.to_string() } _ => { panic!("pre_parse: unknown tag name expected Name got: {:#?}", tokens[i]) }};

                    tags.push(tag);                    
                }
                i += 1; // ]

                let body = pre_parse_find_body(&mut i, &tokens);

                output.push(PreParserOutput::Func(PreParserFunc {
                    name, 
                    ret_ty,
                    args,
                    tags,
                    body 
                }));
            }
            TokenType::KeyEnum => {
                i += 1;
                let ty = Type::parse_type(&mut i, &tokens).unwrap();
                let name = match &tokens[i].ty { TokenType::Name(name) => { name.to_string() } _ => { panic!("pre_parse: unknown func name expected Name got: {:#?}", tokens[i]) }};
                i += 1;

                if tokens[i].ty == TokenType::FancyOpen { i += 1; } else { panic!("pre_parse: expected {{ got: {:#?}", tokens[i]) };

                let mut elements = Vec::new();
                i -= 1;
                'lop: loop {
                    i += 1;
                    if tokens[i].ty == TokenType::FancyClose {
                        break 'lop;
                    } else if tokens[i].ty == TokenType::Comma {
                        i += 1;
                    }

                    let element = match &tokens[i].ty { TokenType::Name(name) => { name.to_string() } _ => { panic!("pre_parse: unknown enum element name expected Name got: {:#?}", tokens[i]) }};

                    elements.push((element, None));                    
                }

                output.push(PreParserOutput::Enum((name, ty, elements)));
            }
            TokenType::KeyOption => {
                i += 1;
                let name = match &tokens[i].ty { TokenType::Name(name) => { name.to_string() } _ => { panic!("pre_parse: unknown func name expected Name got: {:#?}", tokens[i]) }};
                i += 1;

                if tokens[i].ty == TokenType::FancyOpen { i += 1; } else { panic!("pre_parse: expected {{ got: {:#?}", tokens[i]) };

                let mut elements = Vec::new();
                i -= 1;
                'lop: loop {
                    i += 1;
                    if tokens[i].ty == TokenType::FancyClose {
                        break 'lop;
                    } else if tokens[i].ty == TokenType::Comma {
                        i += 1;
                    }

                    let ty = Type::parse_type(&mut i, &tokens).unwrap();
                    let name = match &tokens[i].ty { TokenType::Name(name) => { name.to_string() } _ => { panic!("pre_parse: unknown enum element name expected Name got: {:#?}", tokens[i]) }};

                    elements.push((ty, name));                    
                }

                output.push(PreParserOutput::Option((name, elements)));
            }
            TokenType::KeyUse => {
                i += 2;
            }
            TokenType::KeyStruct => {
                i += 1;
                let name = match &tokens[i].ty { TokenType::Name(name) => { name.to_string() } _ => { panic!("pre_parse: unknown func name expected Name got: {:#?}", tokens[i]) }};
                i += 1;

                if tokens[i].ty == TokenType::FancyOpen { i += 1; } else { panic!("pre_parse: expected {{ got: {:#?}", tokens[i]) };

                let mut elements = Vec::new();
                i -= 1;
                'lop: loop {
                    i += 1;
                    if tokens[i].ty == TokenType::Semi {
                        i += 1;
                    }
                    if tokens[i].ty == TokenType::FancyClose {
                        break 'lop;
                    }

                    let ty = Type::parse_type(&mut i, &tokens).unwrap();
                    let name = match &tokens[i].ty { TokenType::Name(name) => { name.to_string() } _ => { panic!("pre_parse: unknown enum element name expected Name got: {:#?}", tokens[i]) }};

                    elements.push((ty, name));                    
                }

                output.push(PreParserOutput::Struct((name, elements)));
            }
            _ => { panic!("pre_parse: unknown token as start: {:#?}", tokens[i]) }
        }

        i += 1;
    }

    return output;
}