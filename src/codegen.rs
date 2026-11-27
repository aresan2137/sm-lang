use std::fs;

use crate::{
    parser::{
        AST,
        parse_func::{ASTFunc, ASTFuncSTMT},
        tree::{ASTFuncEXPR, BinaryOp},
    },
    ty::Type,
};

pub fn generate_code(ast: Vec<AST>) {
    let mut header = String::new();

    // 1. Najpierw wszystkie globalne bloki __cpp (np. #include)
    for node in &ast {
        if let AST::CppBlock(code) = node {
            header.push_str(code);
            header.push_str("\n\n");
        }
    }

    for node in &ast {
        if let AST::Enum(en) = node {
            header.push_str(&gen_enum(en));
            header.push_str("\n\n");
        }
    }

    for node in &ast {
        if let AST::Option(op) = node {
            header.push_str(&gen_option(op));
            header.push_str("\n\n");
        }
    }

    for node in &ast {
        if let AST::Struct(st) = node {
            header.push_str(&&gen_struct(st));
            header.push_str("\n\n");
        }
    }
    // 2. Forward declarations wszystkich funkcji (rozwiązuje problem kolejności funkcji w pliku)
    for node in &ast {
        if let AST::Func(func) = node {
            header.push_str(&gen_func_signature(func));
            header.push_str(";\n");
        }
    }
    header.push('\n');


    fs::write("out/includes.h", header).unwrap();

    // 3. Pełne definicje funkcji
    for node in &ast {
        if let AST::Func(func) = node {
            let mut func_code = "".to_string();
            func_code.push_str(&gen_func(func));
            func_code.push_str("\n\n");


            fs::write(format!("out/func_{}.cpp", func.name), func_code).unwrap();
        }
    }
}

fn gen_type(ty: &Type) -> String {
    let mut base = match ty.element.as_str() {
        "()" => {
            if ty.templating.is_empty() {
                "void".to_string()
            } else {
                let inner: Vec<String> = ty.templating.iter().map(gen_type).collect();
                format!("std::tuple<{}>", inner.join(", "))
            }
        }

        "void" => "void".to_string(),
        "bool" => "bool".to_string(),
        "str" => "std::string".to_string(),
        "strv" => "std::string_view".to_string(),

        "i8" => "int8_t".to_string(),
        "i16" => "int16_t".to_string(),
        "i32" => "int32_t".to_string(),
        "i64" => "int64_t".to_string(),

        "u8" => "uint8_t".to_string(),
        "u16" => "uint16_t".to_string(),
        "u32" => "uint32_t".to_string(),
        "u64" => "uint64_t".to_string(),

        "f32" => "std::float32_t".to_string(),
        "f64" => "std::float64_t".to_string(),

        "us" => "std::size_t".to_string(),
        "is" => "std::ptrdiff_t".to_string(),

        "avec" => {
            let inner: Vec<String> = ty.templating.iter().map(gen_type).collect();
            format!("std::vector<{}>", inner.join(", "))
        }

        "res" => {
            let inner: Vec<String> = ty.templating.iter().map(gen_type).collect();
            format!("std::expected<{}>", inner.join(", "))
        }

        other => {
            if ty.templating.is_empty() {
                other.to_string()
            } else {
                let inner: Vec<String> = ty.templating.iter().map(gen_type).collect();
                format!("{}<{}>", other, inner.join(", "))
            }
        }
    };

    if ty.pointer_depth > 0 {
        base.push_str(&"*".repeat(ty.pointer_depth));
    }

    if ty.is_ref {
        if ty.is_mut {
            format!("{}&", base)
        } else if ty.pointer_depth > 0 {
            format!("{} const&", base)
        } else {
            format!("const {}&", base)
        }
    } else {
        base
    }
}

fn gen_func_signature(func: &ASTFunc) -> String {
    let args: Vec<String> = func
        .args
        .iter()
        .map(|(ty, name)| format!("{} {}", gen_type(ty), name))
        .collect();

    format!("{} {}({})", gen_type(&func.ret_ty), func.name, args.join(", "))
}

fn gen_enum(en: &(String, Type, Vec<(String, Option<i64>)>)) -> String {
    let mut out = format!("enum class {} : {} {{ ", en.0, gen_type(&en. 1));
    
    for element in en.2.iter() {
        out.push_str(&format!("\n\t{}, ", element.0));
    }

    out.push_str("\n};");

    return out;
}

fn gen_option(en: &(String, Vec<(Type, String)>)) -> String {
    let mut out = "".to_string();
    
    let mut types = "".to_string();
    for element in en.1.iter() {
        let mut ty = gen_type(&element.0);
        if ty == "void" {
            ty = "std::monostate".to_string();
        }
        out.push_str(&format!("\nstruct {}_{} final {{ {} v; }};", en.0, element.1, ty));
        types.push_str(&format!("{}_{}, ", en.0, element.1));
    }

    types.pop();
    types.pop();

    out.push_str(&format!("\n\nusing {} = std::variant<{}>;", en.0, types));

    return out;
}

fn gen_struct(en: &(String, Vec<(Type, String)>)) -> String {
    let mut out = format!("struct {} final {{ ", en.0);
    
    for element in en.1.iter() {
        out.push_str(&format!("\n\t{} {}; ", gen_type(&element.0), element.1));
    }

    out.push_str("\n};");

    return out;
}

fn gen_func(func: &ASTFunc) -> String {
    let mut out = gen_func_signature(func);
    out.push(' ');
    out.push_str(&gen_stmt(&func.body, 0));
    out
}

fn gen_stmt(stmt: &ASTFuncSTMT, indent: usize) -> String {
    let pad = "    ".repeat(indent);
    let inner_pad = "    ".repeat(indent + 1);

    match stmt {
        ASTFuncSTMT::Scope(stmts) => {
            let mut out = String::from("{\n");
            for s in stmts {
                out.push_str(&inner_pad);
                out.push_str(&gen_stmt(s, indent + 1));
                out.push('\n');
            }
            out.push_str(&pad);
            out.push('}');
            out
        }
        ASTFuncSTMT::Ret(expr) => match expr {
            Some(e) => format!("return {};", gen_expr(e)),
            None => "return;".to_string(),
        },
        ASTFuncSTMT::Var((ty, name, init)) => match init {
            Some(e) => format!("{} {} = {};", gen_type(ty), name, gen_expr(e)),
            None => format!("{} {};", gen_type(ty), name),
        },
        ASTFuncSTMT::Set((name, expr)) => {
            format!("{} = {};", name, gen_expr(expr))
        }
        ASTFuncSTMT::While((cond, body)) => {
            format!("while ({}) {}", gen_expr(cond), gen_stmt(body, indent))
        }
        ASTFuncSTMT::If((cond, then_branch, else_branch)) => {
            let mut out = format!("if ({}) {}", gen_expr(cond), gen_stmt(then_branch, indent));
            if let Some(else_b) = else_branch {
                out.push_str(" else ");
                out.push_str(&gen_stmt(else_b, indent));
            }
            out
        }
        ASTFuncSTMT::For((init, cond, step)) => {
            // Jeśli zaimplementujesz for w przyszłości
            format!(
                "for ({} {}; {}) {{}}",
                gen_stmt(init, 0),
                gen_stmt(cond, 0),
                gen_stmt(step, 0)
            )
        }
        ASTFuncSTMT::Break() => "break;".to_string(),
        ASTFuncSTMT::Continue() => "continue;".to_string(),
        ASTFuncSTMT::Expr(expr) => match &**expr {
            // CppBlock nie potrzebuje średnika na końcu, bo sam w sobie jest surowym kodem C++
            ASTFuncEXPR::CppBlock(code) => code.clone(),
            other => format!("{};", gen_expr(other)),
        },
    }
}

fn gen_expr(expr: &ASTFuncEXPR) -> String {
    match expr {
        ASTFuncEXPR::Int(n) => n.to_string(),
        ASTFuncEXPR::Float(f) => f.to_string(),
        ASTFuncEXPR::Bool(b) => b.to_string(),
        ASTFuncEXPR::String(s) => format!("\"{}\"", s),
        ASTFuncEXPR::Ident(name) => name.clone(),
        ASTFuncEXPR::Call { callee, args } => {
            let args_str: Vec<String> = args.iter().map(gen_expr).collect();
            format!("{}({})", callee, args_str.join(", "))
        }
        ASTFuncEXPR::Unary { op, expr } => {
            // Jeśli masz enum UnaryOp, zamień format! na match po op (np. "-" lub "!")
            format!("({:?}{})", op, gen_expr(expr))
        }
        ASTFuncEXPR::FieldAccess { target, field } => {
            format!("{}.{}", gen_expr(target), field)
        }
        ASTFuncEXPR::MethodCall { target, method, args } => {
            let args_str: Vec<String> = args.iter().map(gen_expr).collect();
            format!("{}.{}({})", gen_expr(target), method, args_str.join(", "))
        }
        ASTFuncEXPR::Binary { op, left, right } => {
            let op_str = match op {
                BinaryOp::Add => "+",
                BinaryOp::Sub => "-",
                BinaryOp::Mul => "*",
                BinaryOp::Div => "/",
                BinaryOp::Mod => "%",
                BinaryOp::Eq => "==",
                BinaryOp::NotEq => "!=",
                BinaryOp::Lt => "<",
                BinaryOp::Gt => ">",
                BinaryOp::LtEq => "<=",
                BinaryOp::GtEq => ">=",
                BinaryOp::And => "&&",
                BinaryOp::Or => "||",
            };
            format!("({} {} {})", gen_expr(left), op_str, gen_expr(right))
        }
        ASTFuncEXPR::CppBlock(code) => code.clone(),
    }
}