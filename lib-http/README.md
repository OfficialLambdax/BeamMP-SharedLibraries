# Shared Library - Http

## Description
The http shared library adds simple get and post requests to the BeamMP lua environment.

## Dependencies
- `Log3.lua`, `inspect.lua`, `colors.lua` from the `libs` folder.


## Ai Disclosure
The functions that contain `stream` in their name have been written by ChatGPT and require a rewrite at a later point.

## Example

```lua
local Http = require("clibs/Http")
local Log = require("libs/Log3") -- optional

local function testHttp()
    local test_url = "http://ip-api.com/json/24.48.0.1" -- https://ip-api.com/docs/api:json
    local content_type = 'application/json'
    local ignore_ssl_errors = false

    local get_result, err = Http.getText(test_url, content_type, ignore_ssl_errors)
    if not get_result then
        Log.errorf('Failed retrieving text - %s', err)
        return
    end

    Log.ok('Successfully retrieved data from server')

    local decode = Util.JsonDecode(get_result)
    if type(decode) ~= "table" then
        Log.error('Could not decode server response')
        return
    end

    Log.info("Decoded server response:", decode)
end


-- The BeamMP Server runs this function for us once the script has fully loaded.
-- Its preferable to run any initialization here
function onInit()
    Http.init() -- Http requires init
    if not Http.isOk() then
        Log.error("Http is not available. Test cannot be executed")

    else
        testHttp()
    end
end
```
