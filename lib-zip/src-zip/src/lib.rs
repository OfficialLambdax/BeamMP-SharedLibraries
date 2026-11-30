// cargo build --release && mv target/release/libzip.so ../../zip.so

use mlua::prelude::*;
use mlua::{Value, UserData, AnyUserData, UserDataMethods};
use std::fs::File;
use std::io::Read;
use zip::ZipArchive;

#[mlua::lua_module]
fn zip(lua: &Lua) -> LuaResult<LuaTable> {
	let exports = lua.create_table()?;
	exports.set("openZip", lua.create_function(open_zip)?)?;
	Ok(exports)
}

// ------------------------------------------------------------------------------------------------------------------
// Common
fn error_user_data(lua: &Lua, error: &str) -> LuaResult< (Option<AnyUserData>, Option<LuaString>) > {
	Ok((
		None,
		Some(lua.create_string(error).unwrap())
	))
}

fn error_string(lua: &Lua, error: &str) -> LuaResult< (Option<String>, Option<LuaString>) > {
	Ok((
		None,
		Some(lua.create_string(error).unwrap())
	))
}

fn error_vec_u8(lua: &Lua, error: &str) -> LuaResult< (Option<Vec<u8>>, Option<LuaString>) > {
	Ok((
		None,
		Some(lua.create_string(error).unwrap())
	))
}

fn error_value(lua: &Lua, error: &str) -> LuaResult< (Option<Value>, Option<LuaString>) > {
	Ok((
		None,
		Some(lua.create_string(error).unwrap())
	))
}

// ------------------------------------------------------------------------------------------------------------------
// Zip
struct Zip {
	archive: ZipArchive<File>
}

impl Zip {
	fn new(path: &str) -> anyhow::Result<Zip> {
		let archive = File::open(path)?;
		let archive = ZipArchive::new(archive)?;

		Ok(Zip{archive})
	}

	fn get_file_list(&mut self) -> LuaResult<Vec<String>> {
		let mut files: Vec<String> = Vec::new();
		let mut index: usize = 0;
		while index <= self.archive.len() {
			if let Ok(zip_entry) = self.archive.by_index(index) {
				if let Some(entry) = zip_entry.enclosed_name() {
					if let Some(file) = entry.to_str() {
						let mut file = file.to_string();
						if zip_entry.is_dir() {file.push_str("/")}
						files.push(file);
					}
				}
			}

			index += 1;
		}

		Ok(files)
	}

	fn get_file_size(&mut self, lua: &Lua, path: &str) -> LuaResult< (Option<Value>, Option<LuaString>) > {
		let entry = match self.archive.by_name(path) {
			Ok(v) => v,
			Err(e) => return error_value(lua, &e.to_string()),
		};

		let size = entry.size();
		Ok((Some(Value::Number(size as f64)), None))
	}

	fn read_file_as_utf8(&mut self, lua: &Lua, path: &str) -> LuaResult< (Option<String>, Option<LuaString>) > {
		let mut entry = match self.archive.by_name(path) {
			Ok(v) => v,
			Err(e) => return error_string(lua, &e.to_string()),
		};

		if entry.is_dir() {return error_string(lua, "Path is a directory")}
		
		let mut buf = String::new();
		if let Err(e) = entry.read_to_string(&mut buf) {
			return error_string(lua, &e.to_string())
		}

		Ok((Some(buf), None))
	}

	fn read_file_as_bytes(&mut self, lua: &Lua, path: &str) -> LuaResult< (Option<Vec<u8>>, Option<LuaString>) > {
		let mut entry = match self.archive.by_name(path) {
			Ok(v) => v,
			Err(e) => return error_vec_u8(lua, &e.to_string()),
		};

		if entry.is_dir() {return error_vec_u8(lua, "Path is a directory")}
		
		let mut buf: Vec<u8> = Vec::new();
		if let Err(e) = entry.read_to_end(&mut buf) {
			return error_vec_u8(lua, &e.to_string())
		}

		Ok((Some(buf), None))
	}
}

impl UserData for Zip {
	fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
		methods.add_method_mut("getFileList", |_, this, ()| {
			this.get_file_list()
		});

		methods.add_method_mut("readFileAsUTF8", |lua, this, path: String| {
			this.read_file_as_utf8(lua, &path)
		});

		methods.add_method_mut("readFileAsBytes", |lua, this, path: String| {
			this.read_file_as_bytes(lua, &path)
		});

		methods.add_method_mut("getFileSize", |lua, this, path: String| {
			this.get_file_size(lua, &path)
		});
	}
}

fn open_zip(lua: &Lua, path: String) -> LuaResult< (Option<AnyUserData>, Option<LuaString>) > {
	let zip: Zip = match Zip::new(&path) {
		Ok(v) => v,
		Err(e) => return error_user_data(lua, &e.to_string()),
	};

	let user_data = match lua.create_userdata(zip) {
		Ok(v) => v,
		Err(e) => return error_user_data(lua, &e.to_string()),
	};

	Ok((Some(user_data), None))
}