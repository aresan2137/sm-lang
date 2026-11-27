use crate::{parser::{parse_func::{ASTFunc, parse_func}, pre_parse::PreParserOutput}, ty::Type};

pub mod pre_parse;
pub mod parse_func;
pub mod tree;

#[derive(Debug)]
pub enum AST {
    CppBlock(String),
    Func(ASTFunc),
    Enum((String, Type, Vec<(String, Option<i64>)>)),
    Option((String, Vec<(Type, String)>)),
    Struct((String, Vec<(Type, String)>))
}

pub fn parse(pre_parser_outputs: Vec<PreParserOutput>) -> Vec<AST> {
    let mut output = Vec::with_capacity(pre_parser_outputs.len());
    
    for element in pre_parser_outputs {
        match element {
            PreParserOutput::CppBlock(code) => {
                output.push(AST::CppBlock(code));
            }
            PreParserOutput::Func(func) => {
                output.push(parse_func(func));
            }
            PreParserOutput::Enum(en) => {
                output.push(AST::Enum(en));
            }
            PreParserOutput::Option(op) => {
                output.push(AST::Option(op));
            }
            PreParserOutput::Struct(st) => {
                output.push(AST::Struct(st));
            }
        }
    }

    return output;
}