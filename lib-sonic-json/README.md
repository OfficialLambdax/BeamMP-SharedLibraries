# Shared Library - SonicJson

## Description
The SonicJson shared library uses parallelism (SIMD) to archive massively better Json encoding and decoding performance compared to Util.JsonEncode/JsonDecode.

## Dependencies
- `Log3.lua`, `inspect.lua`, `colors.lua` from the `libs` folder.

## Example

```lua
local SonicJson = require("clibs/SonicJson")
local Log = require("libs/Log3") -- optional


local function filePath(string)
	local _, pos = string:find(".*/")
	if pos == nil then return nil end

	return string:sub(1, pos)
end

local function myPath()
	local source_path = debug.getinfo(2).source:gsub("\\", "/")
	if source_path:sub(1, 1) == '@' then return filePath(source_path:sub(2)) end
	return filePath(source_path)
end


local function testSonicJson()
    -- This test was written using this test sample put into the same folder as this script is in
    -- https://github.com/antonmedv/json-examples/raw/refs/heads/master/data_1gb.json?download=

    local file_path = string.format('%sdata_1gb.json', myPath())
    local timer = MP.CreateTimer()
    local handle = io.open(file_path, 'r')
    if not handle then
        Log.error('Could not open the data_1gb.json')
        return
    end

    timer:Start()
    local sample_json = handle:read("*all")
    handle:close()
    local time = timer:GetCurrent()
    Log.infof("Reading file took %s seconds", time)

    local total_size = #sample_json * 0.00000095367432 -- mb


    timer:Start()
    local decode = Util.JsonDecode(sample_json)
    local time = timer:GetCurrent()
    if type(decode) ~= "table" then Log.error('Could not decode sample json') end
    Log.infof("Util.JsonDecode took\t%s seconds\t@ %s mb/s", math.floor(time), math.floor(total_size / time))

    timer:Start()
    local encode = Util.JsonEncode(decode)
    local time = timer:GetCurrent()
    if encode:len() < 3 then Log.error('Could not reencode sample json') end
    Log.infof("Util.JsonEncode took\t%s seconds\t@ %s mb/s", math.floor(time), math.floor(total_size / time))

    timer:Start()
    local decode, err = SonicJson.decode(sample_json)
    local time = timer:GetCurrent()
    if not decode then Log.error('Could not decode sample json - %s', err) end
    Log.infof("SonicJson.decode took\t%s seconds\t@ %s mb/s", math.floor(time), math.floor(total_size / time))

    timer:Start()
    local encode, err = SonicJson.encode(decode)
    local time = timer:GetCurrent()
    if not encode then Log.error('Could not reencode sample json - %s', err) end
    Log.infof("SonicJson.encode took\t%s seconds\t@ %s mb/s", math.floor(time), math.floor(total_size / time))

end


-- The BeamMP Server runs this function for us once the script has fully loaded.
-- Its preferable to run any initialization here
function onInit()
    SonicJson.init() -- F64 requires init
    if not SonicJson.isOk() then
        Log.error("SonicJson is not available. Test cannot be executed")

    else
        testSonicJson()
    end
end
```
