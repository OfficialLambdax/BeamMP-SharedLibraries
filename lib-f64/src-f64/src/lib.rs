// cargo build --release && mv target/release/libf64.so ../../f64.so

use mlua::prelude::*;
use mlua::Value;

#[mlua::lua_module]
fn f64(lua: &Lua) -> LuaResult<LuaTable> {
    let exports = lua.create_table()?;
    exports.set("toNumber", lua.create_function(to_number)?)?;
    exports.set("multiply", lua.create_function(multiply)?)?;
    exports.set("divide", lua.create_function(divide)?)?;
    exports.set("add", lua.create_function(add)?)?;
    exports.set("sub", lua.create_function(sub)?)?;
    Ok(exports)
}

// ------------------------------------------------------------------------------------------------------------------
// Common
fn errorValue(lua: &Lua, error: &str) -> LuaResult< (Option<Value>, Option<LuaString>) > {
    Ok((
        None,
        Some(lua.create_string(error).unwrap())
    ))
}

// ------------------------------------------------------------------------------------------------------------------
// Common
/*
fn to_number(lua: &Lua, a: String) -> LuaResult< (Option<Value>, Option<LuaString>) > {
    let int = match a.parse::<f64>() {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    Ok((Some(Value::Number(int)), None))
}
*/

fn to_number(lua: &Lua, a: String) -> LuaResult<Value> {
    let int = a.parse::<f64>().unwrap();
    Ok(Value::Number(int))
}

fn multiply(lua: &Lua, (a, b): (String, String)) -> LuaResult<mlua::String> {
    let a = a.parse::<f64>().unwrap();
    let b = b.parse::<f64>().unwrap();

    let r = (a * b).to_string();

    Ok(lua.create_string(r).unwrap())
}

fn divide(lua: &Lua, (a, b): (String, String)) -> LuaResult<mlua::String> {
    let a = a.parse::<f64>().unwrap();
    let b = b.parse::<f64>().unwrap();

    let r = (a / b).to_string();

    Ok(lua.create_string(r).unwrap())
}

fn add(lua: &Lua, (a, b): (String, String)) -> LuaResult<mlua::String> {
    let a = a.parse::<f64>().unwrap();
    let b = b.parse::<f64>().unwrap();

    let r = (a + b).to_string();

    Ok(lua.create_string(r).unwrap())
}

fn sub(lua: &Lua, (a, b): (String, String)) -> LuaResult<mlua::String> {
    let a = a.parse::<f64>().unwrap();
    let b = b.parse::<f64>().unwrap();

    let r = (a - b).to_string();

    Ok(lua.create_string(r).unwrap())
}