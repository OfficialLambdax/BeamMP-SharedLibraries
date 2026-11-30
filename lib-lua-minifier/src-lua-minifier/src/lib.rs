// cargo build --release && mv target/release/liblua_minifier.so ../lua_minifier.so


use mlua::prelude::*;
use mlua::Value;

pub mod minifier;

#[mlua::lua_module]
fn lua_minifier(lua: &Lua) -> LuaResult<LuaTable> {
    let exports = lua.create_table()?;
    exports.set("minify", lua.create_function(minify)?)?;
    Ok(exports)
}

fn error(lua: &Lua, error: &str) -> LuaResult< (Option<Value>, Option<LuaString>) > {
    Ok((
        None,
        Some(lua.create_string(error).unwrap())
    ))
}

fn minify(lua: &Lua, input: String) -> LuaResult< (Option<Value>, Option<LuaString>) > {
    let output = match minifier::minify(&input) {
        Ok(v) => v,
        Err(_) => return error(lua, "")
    };

    Ok((Some(Value::String(lua.create_string(output).unwrap())), None))
}
