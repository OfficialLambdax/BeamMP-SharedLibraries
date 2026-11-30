# Shared Library - Hash

## Description
Hash is a dead simple hashing utility that uses the CPU's AES instructions to hash strings at hyper speed.

Be aware that the underlying hashing algoryhtm doesnt use a hashing standard. The produced hashes can be different across systems.

The targeted goal of this shared library is to help with input caching. Eg imagine you process files or big jsons to produce some sort of result. What you can do once you have the result is to hash the input file or json and cache the result with it. The next time, maybe on the next boot of the server, when it usually wants to reprocess all the files or jsons you can bash the inputs against your cache first and that way save yourself on processing time.

The shared library is ment to offer hashing algorhytm standards in the future.

## Dependencies
- `Log3.lua`, `inspect.lua`, `colors.lua` from the `libs` folder.

## Example

```lua
local Hash = require("clibs/Hash")
local Log = require("libs/Log3") -- optional


local INPUT_CACHE = {}

-- The hashing algorhytm requires 4 8bit unsigned integers as a seed. Each seed produces different results
local SEED = {42, 42, 42, 42}

local function testHash()
    local input_data = '{"some_value":123}'

    local hash = Hash.hashString(input_data, SEED)

    -- We check first if we actually have the result cached
    local result = INPUT_CACHE[hash]

    -- if we do not then we produce it
    if not result then
        -- imagine some heavy operations done on the data
        -- ...

        -- and then we simply cache the result
        result = "some result"
        INPUT_CACHE[hash] = result
    end

    -- work with the result
    -- ...
end


-- The BeamMP Server runs this function for us once the script has fully loaded.
-- Its preferable to run any initialization here
function onInit()
    Hash.init() -- F64 requires init
    if not Hash.isOk() then
        Log.error("Hash is not available. Test cannot be executed")

    else
        testHash()
    end
end
```
