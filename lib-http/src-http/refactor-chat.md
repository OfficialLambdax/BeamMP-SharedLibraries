User: Would it be possible to setup the reqwest sender .send() in #sym:post_text_stream so that it doesnt block while it waits for a response from the server? Id want it to work so that the lua that calls this function can just call a method like "try_get_status" which would return a status if it was received yet

Copilot: Read , lines 1 to 520
Completed with input: {
  "path": "/home/neverless/Desktop/MPServer/1/Resources/Server/cdylibdev/src/http/src/lib.rs",
  "view_range": [
    1,
    520
  ]
}

Read 
Completed with input: {
  "path": "/home/neverless/Desktop/MPServer/1/Resources/Server/cdylibdev/src/http/Cargo.toml"
}

Yes. The current `send()` uses `reqwest::blocking`, so it waits for the server’s response headers before returning. The existing background thread only starts reading the response body afterward, in `TextStream::new`.

A background worker could perform the POST and report the result through a channel. `post_text_stream` could then return userdata immediately, with a `try_get_status()` method that returns `nil` while the request is pending and the HTTP status once the response arrives. The worker could then stream the response body as it does today.

One design detail: request failures happen asynchronously too, so the Lua API should expose those explicitly—through an error return from `try_get_status()` or a separate method—rather than making a failed request look perpetually pending. The existing 10-second client timeout would still apply. The change would affect both `post_text_stream` and `post_text_stream_with_bearer`.

User: How would the change look that i need to make?

Copilot: The simplest approach is to do the POST in a worker thread and send the `Response` back over a channel. The Lua userdata can poll that channel without waiting; once it receives the response, it records the status and hands the response to the existing body-streaming code.

In `src/lib.rs`, add a userdata type along these lines:

```rust
struct PendingPostStream {
    response: Option<Receiver<Result<Response, String>>>,
    status: Option<u16>,
    stream: Option<TextStream>,
    error: Option<String>,
}

impl PendingPostStream {
    fn new(
        client: reqwest::blocking::Client,
        url: String,
        content_type: String,
        body: String,
    ) -> Self {
        let (tx, rx) = mpsc::channel();

        thread::spawn(move || {
            let result = client
                .post(url)
                .header(reqwest::header::CONTENT_TYPE, content_type)
                .body(body)
                .send()
                .map_err(|e| e.to_string());

            // If the Lua userdata was dropped, sending will fail and the
            // response (if any) will be dropped here.
            let _ = tx.send(result);
        });

        Self {
            response: Some(rx),
            status: None,
            stream: None,
            error: None,
        }
    }

    fn poll_response(&mut self) -> mlua::Result<()> {
        if let Some(message) = &self.error {
            return Err(mlua::Error::external(message.clone()));
        }

        let Some(rx) = self.response.take() else {
            return Ok(());
        };

        match rx.try_recv() {
            Ok(Ok(response)) => {
                self.status = Some(response.status().as_u16());
                self.stream = Some(TextStream::new(response));
            }
            Ok(Err(message)) => {
                self.error = Some(message.clone());
                return Err(mlua::Error::external(message));
            }
            Err(TryRecvError::Empty) => {
                self.response = Some(rx);
            }
            Err(TryRecvError::Disconnected) => {
                let message = "request worker stopped before returning a response";
                self.error = Some(message.to_owned());
                return Err(mlua::Error::external(message));
            }
        }

        Ok(())
    }

    fn try_get_status(&mut self) -> mlua::Result<Option<u16>> {
        self.poll_response()?;
        Ok(self.status)
    }

    fn try_read_line(&mut self) -> mlua::Result<Option<String>> {
        self.poll_response()?;

        match &self.stream {
            Some(stream) => stream.try_read_line(),
            None => Ok(None), // Still waiting for response headers.
        }
    }
}

impl UserData for PendingPostStream {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method_mut("try_get_status", |_, this, ()| {
            this.try_get_status()
        });

        methods.add_method_mut("try_read_line", |_, this, ()| {
            this.try_read_line()
        });
    }
}
```

Then change `post_text_stream` to create and return this userdata **without calling `.send()` itself**:

```rust
fn post_text_stream(
    lua: &Lua,
    (url, content_type, body, ignore_ssl_errors):
        (String, String, String, bool),
) -> LuaResult<(Option<AnyUserData>, Option<LuaString>)> {
    let client = match get_reqwest_client(ignore_ssl_errors) {
        Ok(client) => client,
        Err(e) => return errorUserData(lua, &e.to_string()),
    };

    let stream = PendingPostStream::new(client, url, content_type, body);
    let user_data = match lua.create_userdata(stream) {
        Ok(value) => value,
        Err(e) => return errorUserData(lua, &e.to_string()),
    };

    Ok((Some(user_data), None))
}
```

Lua can then poll without blocking:

```lua
local stream = http.post_text_stream(url, content_type, body, false)

local status = stream:try_get_status()
if status ~= nil then
    print("HTTP status:", status)
end

local line = stream:try_read_line()
```

A pending request returns `nil` for status and lines; a request failure raises a Lua error when polled. `post_text_stream_with_bearer` would use the same pattern, adding `.bearer_auth(token)` inside the worker. The existing client timeout still applies, but the wait happens on the worker thread rather than blocking Lua.
