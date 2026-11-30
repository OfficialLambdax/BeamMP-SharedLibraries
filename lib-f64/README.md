# Shared Library - F64

## Description
Any number within lua is a float and the builtin lua was compiled only with 32bit floats, that can cause large numbers to overflow the 32bits allocation. So imagine you are parsing a json and one of its keys contains a very large number, then decoding it will cause the number not to be represented correctly. An alternative to it is to turn the value in that key first to a string and then do math with it using this shared library.

F64 by itself doesnt add 64 bit floats into lua, it allows doing math on strings to eg round them to numbers that lua can then again work with. Eg bytes to megabytes.

It is planed to in the future to have this shared library provide a userdata type that can be used like a 64bit number directly.

## Dependencies
- `Log3.lua`, `inspect.lua`, `colors.lua` from the `libs` folder.

## Example

```lua
local F64 = require("clibs/F64")
local Log = require("libs/Log3") -- optional


local function testF64()
    -- ---------------------------------------------
    -- Example of a to big number

    local big_numger = 10737418240
    if tostring(big_number) ~= "10737418240" then
        Log.warn('Number is to large')
    end


    -- ---------------------------------------------
    -- Using F64 to turn a big number to a lua 32 bit number

    local my_number = "10737418240" -- 10 gb as bytes

    -- now lets convert that to megabytes
    local my_number_as_megabytes = F64.multiply(my_number, "0.00000095367432")

    local my_lua_compatible_number = F64.toNumber(my_number_as_megabytes)
    Log.okf("Converted %s bytes to %s megabytes", my_number, my_lua_compatible_number)


    -- ---------------------------------------------
    -- Replacing a large number in a json first and then converting it to a bigger unit

    local my_json = '{"variable_1":"abc","variable_2":10737418240}'

    -- turning the value in 'variable_2' to a string
    local my_edited_json = my_json:gsub('("variable_2"%s*:%s*)(%d+)', '%1"%2"')

    -- lets demonstrate the decoding issue
    local decode_1 = Util.JsonDecode(my_json)
    local decode_2 = Util.JsonDecode(my_edited_json)
    print('variable_2 of my_json is:', decode_1.variable_2, 'variable_2 of my_edited_json is', decode_2.variable_2)

    -- next we decode and convert the big number
    local decode = Util.JsonDecode(my_edited_json)
    decode.variable_2 = F64.toNumber(F64.multiply(decode.variable_2, "0.00000095367432"))
    Log.okf('The decoded variable_2 contains %s megabytes', decode.variable_2)
end


-- The BeamMP Server runs this function for us once the script has fully loaded.
-- Its preferable to run any initialization here
function onInit()
    F64.init() -- F64 requires init
    if not F64.isOk() then
        Log.error("F64 is not available. Test cannot be executed")

    else
        testF64()
    end
end
```
