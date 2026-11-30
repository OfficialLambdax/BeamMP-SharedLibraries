// cargo build --release && mv target/release/libhttp.so ../../http.so

use mlua::prelude::*;
use mlua::{AnyUserData, Lua, UserData, UserDataMethods};
use reqwest::blocking::Response;
use std::time::Duration;
use std::{
    io::Read,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
        Arc,
    },
    thread,
};

use std::io::Write;
use mlua::Value;

#[mlua::lua_module]
fn http(lua: &Lua) -> LuaResult<LuaTable> {
    let exports = lua.create_table()?;
    exports.set("getText", lua.create_function(get_text)?)?;
    exports.set("getTextWithBearer", lua.create_function(get_text_with_bearer)?)?;
    exports.set("getToTile", lua.create_function(get_to_file)?)?;
    exports.set("postText", lua.create_function(post_text)?)?;
    exports.set("getTextStream", lua.create_function(get_text_stream)?)?;
    exports.set("getTextStreamWithBearer", lua.create_function(get_text_stream_with_bearer)?)?;
    exports.set("postTextStream", lua.create_function(post_text_stream)?)?;
    exports.set("postTextStreamWithBearer", lua.create_function(post_text_stream_with_bearer)?)?;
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

fn errorUserData(lua: &Lua, error: &str) -> LuaResult< (Option<AnyUserData>, Option<LuaString>) > {
    Ok((
        None,
        Some(lua.create_string(error).unwrap())
    ))
}

fn get_reqwest_client(ignore_ssl_errors: bool) -> Result<reqwest::blocking::Client, reqwest::Error> {
	let client = match reqwest::blocking::ClientBuilder::new()
		.danger_accept_invalid_certs(ignore_ssl_errors)
        .timeout(Duration::from_secs(10))
		.build() {
			Ok(v) => v,
			Err(e) => return Err(e),
	};
	Ok(client)
}

// ------------------------------------------------------------------------------------------------------------------
// Simple blocking get
fn get_text(lua: &Lua, (url, content_type, ignore_ssl_errors): (String, String, bool)) -> LuaResult< (Option<Value>, Option<LuaString>) > {
    let client = match get_reqwest_client(ignore_ssl_errors) {
        Err(e) => return errorValue(lua, &e.to_string()),
        Ok(v) => v,
    };
    
    let response = match client.get(url).header(reqwest::header::CONTENT_TYPE, content_type).send() {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    if response.status() != 200 && response.status() != 2000 {
        return errorValue(lua, &response.status().to_string())
    }

    let content = match response.bytes() {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    let content = match str::from_utf8(&content) {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    let lua_string = match lua.create_string(content) {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    Ok((Some(Value::String(lua_string)), None))
}

fn get_text_with_bearer(lua: &Lua, (url, content_type, ignore_ssl_errors, token): (String, String, bool, String)) -> LuaResult< (Option<Value>, Option<LuaString>) > {
    let client = match get_reqwest_client(ignore_ssl_errors) {
        Err(e) => return errorValue(lua, &e.to_string()),
        Ok(v) => v,
    };
    
    let response = match client.get(url)
        .header(reqwest::header::CONTENT_TYPE, content_type)
        .bearer_auth(token)
        .send() {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    if response.status() != 200 && response.status() != 2000 {
        return errorValue(lua, &response.status().to_string())
    }

    let content = match response.bytes() {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    let content = match str::from_utf8(&content) {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    let lua_string = match lua.create_string(content) {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    Ok((Some(Value::String(lua_string)), None))
}

fn get_to_file(lua: &Lua, (url, content_type, ignore_ssl_errors, file_path): (String, String, bool, String)) -> LuaResult< (Option<Value>, Option<LuaString>) > {
    let client = match get_reqwest_client(ignore_ssl_errors) {
        Err(e) => return errorValue(lua, &e.to_string()),
        Ok(v) => v,
    };
    
    let response = match client.get(url).header(reqwest::header::CONTENT_TYPE, content_type).send() {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    if response.status() != 200 && response.status() != 2000 {
        return errorValue(lua, &response.status().to_string())
    }

    let content = match response.bytes() {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    let mut file = match std::fs::File::create(file_path) {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string())
    };
    file.write_all(&content)?;

    Ok((Some(Value::Boolean(true)), None))
}

// ------------------------------------------------------------------------------------------------------------------
// Simple blocking post
fn post_text(lua: &Lua, (url, content_type, body, ignore_ssl_errors): (String, String, String, bool)) -> LuaResult< (Option<Value>, Option<LuaString>) > {
    let client = match get_reqwest_client(ignore_ssl_errors) {
        Err(e) => return errorValue(lua, &e.to_string()),
        Ok(v) => v,
    };
    
    let response = match client.post(&url)
        .header(reqwest::header::CONTENT_TYPE, &content_type)
        .body(body)
        .send() {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    if response.status() != 200 && response.status() != 2000 {
        return errorValue(lua, &response.status().to_string())
    }

    let content = match response.bytes() {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    let content = match str::from_utf8(&content) {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    let lua_string = match lua.create_string(content) {
        Ok(v) => v,
        Err(e) => return errorValue(lua, &e.to_string()),
    };

    Ok((Some(Value::String(lua_string)), None))
}

// ------------------------------------------------------------------------------------------------------------------
// Streams
// AI disclosue. This entire section was written by ChatGPT
struct TextStream {
    lines: Option<Receiver<Result<String, String>>>,
    done: Arc<AtomicBool>,
}

impl Drop for TextStream {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Release);
    }
}

impl TextStream {
    fn new(response: Response) -> Self {
        let (tx, rx) = mpsc::channel::<Result<String, String>>();
        let done = Arc::new(AtomicBool::new(false));
        let worker_done = Arc::clone(&done);

        thread::spawn(move || {
            let mut response = response;
            let mut buffer = Vec::<u8>::new();
            let mut chunk = [0u8; 4096];

            loop {
                if worker_done.load(Ordering::Relaxed) {
                    break;
                }

                let n = match response.read(&mut chunk) { // this might block forever
                    Ok(n) => n,
                    Err(e) => {
                        let _ = tx.send(Err(e.to_string()));
                        break;
                    }
                };

                if n == 0 {
                    if !buffer.is_empty() {
                        let line = std::mem::take(&mut buffer);
                        let result = String::from_utf8(line)
                            .map_err(|e| e.to_string());

                        let _ = tx.send(result);
                    }
                    break;
                }

                buffer.extend_from_slice(&chunk[..n]);

                while let Some(pos) = buffer.iter().position(|&b| b == b'\n') {
                    let mut line: Vec<u8> = buffer.drain(..=pos).collect();
                    line.pop();

                    if line.last() == Some(&b'\r') {
                        line.pop();
                    }

                    let result = String::from_utf8(line)
                        .map_err(|e| e.to_string());

                    if tx.send(result).is_err() {
                        break;
                    }

                    if worker_done.load(Ordering::Relaxed) {
                        break;
                    }
                }

                if worker_done.load(Ordering::Relaxed) {
                    break;
                }
            }

            // The worker loop has finished.
            worker_done.store(true, Ordering::Release);
        });

        Self {
            lines: Some(rx),
            done
        }
    }

    fn try_read_line(&self) -> mlua::Result<Option<String>> {
        let Some(rx) = &self.lines else {
            return Ok(None);
        };

        let result = match rx.try_recv() {
            Ok(Ok(line)) => Ok(Some(line)),
            Ok(Err(message)) => Err(mlua::Error::external(message)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Ok(None),
        };

        result

        /*
        let line = match rx.try_recv() {
            Ok(v) => v,
            Err(e) => return Err(mlua::Error::external(e))
        };

        if let Ok(string) = line {
            return Ok(Some(string))

        } /*else if self.done.load(Ordering::Relaxed) {
            self.lines = None;
        }*/

        Ok(None)
        */

    }

    fn cancel(&mut self) {
        self.done.store(true, Ordering::Relaxed);
        self.lines = None;
    }

    fn is_done(&self) -> mlua::Result<bool> {
        let is_done = self.done.load(Ordering::Acquire);
        let Some(rx) = &self.lines else {
            return Ok(is_done); // has no lines left
        };

        // the iter does consume a line. Damn
        // only if the thread is done and there are no lines left is it considered done
        //let has_lines = rx.iter().peekable().peek().is_some();
        //Ok(is_done && !has_lines)

        Ok(is_done)
    }
}

impl UserData for TextStream {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("try_read_line", |_, this, ()| {
            this.try_read_line()
        });

        methods.add_method_mut("cancel", |_, this, ()| {
            this.cancel();
            Ok(())
        });

        methods.add_method("is_done", |_, this, ()| {
            this.is_done()
        });
    }
}

fn get_text_stream(lua: &Lua, (url, content_type, ignore_ssl_errors): (String, String, bool)) -> LuaResult< (Option<AnyUserData>, Option<LuaString>) > {
    let client = get_reqwest_client(ignore_ssl_errors)
        .map_err(mlua::Error::external)?;

    let response = match client.get(url).header(reqwest::header::CONTENT_TYPE, content_type).send() {
        Ok(v) => v,
        Err(e) => return errorUserData(lua, &e.to_string()),
    };

    let user_data = match lua.create_userdata(TextStream::new(response)) {
        Ok(v) => v,
        Err(e) => return errorUserData(lua, &e.to_string()),
    };

    Ok((
        Some(user_data),
        None
    ))
}

fn get_text_stream_with_bearer(lua: &Lua, (url, content_type, ignore_ssl_errors, token): (String, String, bool, String)) -> LuaResult< (Option<AnyUserData>, Option<LuaString>) > {
    let client = get_reqwest_client(ignore_ssl_errors)
        .map_err(mlua::Error::external)?;

    let response = match client.get(url)
        .header(reqwest::header::CONTENT_TYPE, content_type)
        .bearer_auth(token)
        .send() {
        Ok(v) => v,
        Err(e) => return errorUserData(lua, &e.to_string()),
    };

    let user_data = match lua.create_userdata(TextStream::new(response)) {
        Ok(v) => v,
        Err(e) => return errorUserData(lua, &e.to_string()),
    };

    Ok((
        Some(user_data),
        None
    ))
}

fn post_text_stream(lua: &Lua, (url, content_type, body, ignore_ssl_errors): (String, String, String, bool)) -> LuaResult< (Option<AnyUserData>, Option<LuaString>) > {
    let client = get_reqwest_client(ignore_ssl_errors)
        .map_err(mlua::Error::external)?;

    let response = match client.post(url).header(reqwest::header::CONTENT_TYPE, content_type).body(body).send() {
        Ok(v) => v,
        Err(e) => return errorUserData(lua, &e.to_string()),
    };

    let user_data = match lua.create_userdata(TextStream::new(response)) {
        Ok(v) => v,
        Err(e) => return errorUserData(lua, &e.to_string()),
    };

    Ok((
        Some(user_data),
        None
    ))
}

fn post_text_stream_with_bearer(lua: &Lua, (url, content_type, body, ignore_ssl_errors, token): (String, String, String, bool, String)) -> LuaResult< (Option<AnyUserData>, Option<LuaString>) > {
    let client = get_reqwest_client(ignore_ssl_errors)
        .map_err(mlua::Error::external)?;

    let response = match client.post(url)
        .header(reqwest::header::CONTENT_TYPE, content_type)
        .bearer_auth(token)
        .body(body)
        .send() {
        Ok(v) => v,
        Err(e) => return errorUserData(lua, &e.to_string()),
    };

    let user_data = match lua.create_userdata(TextStream::new(response)) {
        Ok(v) => v,
        Err(e) => return errorUserData(lua, &e.to_string()),
    };

    Ok((
        Some(user_data),
        None
    ))
}