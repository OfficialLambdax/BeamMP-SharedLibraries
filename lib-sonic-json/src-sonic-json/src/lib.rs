// cargo build --release && mv target/release/libsonic_json.so ../../sonic_json.so

use mlua::prelude::*;
use mlua::Value;

use sonic_rs::{Serialize, Deserialize};


#[mlua::lua_module]
fn sonic_json(lua: &Lua) -> LuaResult<LuaTable> {
	let exports = lua.create_table()?;
	exports.set("encode", lua.create_function(encode)?)?;
	exports.set("decode", lua.create_function(decode)?)?;
	Ok(exports)
}

// ------------------------------------------------------------------------------------------------------------------
// Interface
/*
fn encode(lua: &Lua, value: Value) -> LuaResult<String> {
	Ok(serde_json::to_string(&value).unwrap())
}

fn decode(lua: &Lua, value: String) -> LuaResult<Value> {
	let json: serde_json::Value = serde_json::from_str(&value).unwrap();
	lua.to_value(&json)
}
*/

fn encode(_lua: &Lua, value: Value) -> LuaResult< (Option<String>, Option<String>) > {
	match sonic_rs::to_string(&value) {
		Ok(v) => Ok((Some(v), None)),
		Err(e) => Ok((None, Some(e.to_string())))
	}
}

fn decode(lua: &Lua, value: String) -> LuaResult< (Option<Value>, Option<String>) > {
	match sonic_rs::from_str::<sonic_rs::Value>(&value) {
		Ok(v) => Ok((Some(lua.to_value(&v).unwrap()), None)),
		Err(e) => Ok((None, Some(e.to_string())))
	}
}


// ------------------------------------------------------------------------------------------------------------------
// Testing

/*
#[derive(Serialize, Deserialize)]
struct Test (Vec<String>);

fn decode_test(lua: &Lua, value: String) -> LuaResult< (Option<Value>, Option<String>) > {
	let data: Test = match sonic_rs::from_str(&value) {
		Ok(v) => v,
		Err(e) => return Ok((None, Some(e.to_string()))),
	};

	let value = lua.to_value(&data).unwrap();

	Ok((Some(value), None))
}

// This method is not any faster

use mlua::{Lua, Table, Error as LuaError, Result as LuaResult};
use serde::de::{
    self,
    DeserializeSeed,
    MapAccess,
    SeqAccess,
    Visitor,
};
use std::fmt;

// The seed carries the Lua instance through the deserialization tree.
struct LuaValueSeed<'lua> {
    lua: &'lua Lua,
}

impl<'de> DeserializeSeed<'de> for LuaValueSeed<'_> {
    type Value = Value;

    fn deserialize<D>(self, deserializer: D) -> Result<Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(LuaValueVisitor {
            lua: self.lua,
        })
    }
}

struct LuaValueVisitor<'lua> {
    lua: &'lua Lua,
}

impl<'de> Visitor<'de> for LuaValueVisitor<'_> {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "a JSON value")
    }

    fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Boolean(v))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
        Ok(Value::Integer(v))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
        if let Ok(v) = i64::try_from(v) {
            Ok(Value::Integer(v))
        } else {
            Ok(Value::Number(v as f64))
        }
    }

    fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
        Ok(Value::Number(v))
    }

    fn visit_str<E>(self, v: &str) -> Result<Value, E>
    where
        E: de::Error,
    {
        self.lua
            .create_string(v)
            .map(Value::String)
            .map_err(E::custom)
    }

    fn visit_string<E>(self, v: String) -> Result<Value, E>
    where
        E: de::Error,
    {
        self.lua
            .create_string(v)
            .map(Value::String)
            .map_err(E::custom)
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(self.lua.null())
    }

    fn visit_none<E>(self) -> Result<Value, E> {
        Ok(self.lua.null())
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let table = self.lua
            .create_table()
            .map_err(de::Error::custom)?;

        let mut index = 1i64;

        while let Some(value) = seq.next_element_seed(
            LuaValueSeed { lua: self.lua }
        )? {
            table.raw_set(index, value)
                .map_err(de::Error::custom)?;

            index += 1;
        }

        Ok(Value::Table(table))
    }

    fn visit_map<A>(self, mut map: A) -> Result<Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let table = self.lua
            .create_table()
            .map_err(de::Error::custom)?;

        while let Some(key) = map.next_key::<String>()? {
            let value = map.next_value_seed(
                LuaValueSeed { lua: self.lua }
            )?;

            table.raw_set(key, value)
                .map_err(de::Error::custom)?;
        }

        Ok(Value::Table(table))
    }
}

fn decode_test2(lua: &Lua, json: String) -> LuaResult< (Option<Value>, Option<String>) > {
    let mut deserializer = sonic_rs::Deserializer::from_str(&json);

    let value = LuaValueSeed { lua }
        .deserialize(&mut deserializer)
        .map_err(LuaError::external)?;

    deserializer.end().map_err(LuaError::external)?;

    Ok((Some(value), None))
}
*/