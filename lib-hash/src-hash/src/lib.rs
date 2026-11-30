// cargo build --release && mv target/release/libhash.so ../../hash.so

use mlua::prelude::*;
use mlua::Value;

use ahash::RandomState;
use std::hash::BuildHasher;

#[mlua::lua_module]
fn hash(lua: &Lua) -> LuaResult<LuaTable> {
    let exports = lua.create_table()?;
    exports.set("hashString", lua.create_function(hash_string)?)?;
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
// Interface
fn hash_string(lua: &Lua, (input, seed): (String, Vec<u64>)) -> LuaResult<LuaString> {
    let state = RandomState::with_seeds(seed[0], seed[1], seed[2], seed[3]);
    let hash = state.hash_one(input);

    Ok(lua.create_string(hash.to_string()).unwrap())
}