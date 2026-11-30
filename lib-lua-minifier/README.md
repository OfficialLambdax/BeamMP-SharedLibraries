# Shared Library - LuaMinifier

## Description
This shared library was made to help reducing bandwith usage when sending lua payloads to game clients. It just minifies lua code to make it sometimes massively smaller.

## Dependencies
- `Log3.lua`, `inspect.lua`, `colors.lua` from the `libs` folder.

## Example

```lua
local LuaMinifier = require("clibs/LuaMinifier")
local Log = require("libs/Log3") -- optional

local function testLuaMinifier()
    -- we will read our own file and minify it
    local source = debug.getinfo(1).source

    local handle = io.open(source, 'r')
    local source_data = handle:read("*all")
    handle:close()

    local minify_data, err = LuaMinifier.minify(source_data)
    if not minify_data then
        Log.errorf('Failed to minify lua code - %s', err)
        return
    end

    Log.infof("Successfully minified %s of bytes of code to %s bytes", #source_data, #minify_data)
end


-- The BeamMP Server runs this function for us once the script has fully loaded.
-- Its preferable to run any initialization here
function onInit()
    LuaMinifier.init() -- F64 requires init
    if not LuaMinifier.isOk() then
        Log.error("LuaMinifier is not available. Test cannot be executed")

    else
        testLuaMinifier()
    end
end
```
