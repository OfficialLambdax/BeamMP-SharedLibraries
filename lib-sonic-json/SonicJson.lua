
--[[
    Notes
        - Util.Json* is kept as the fallbacks

]]

local Log = require("libs/Log3")

local M = {}

local IS_OK = false

-- ----------------------------------------------------------------------------------------
-- Load
local function init()
    Log.load("Trying to load cdylib 'sonic_json'")
    local is_ok, r = pcall(require, "sonic_json")
    if not is_ok then
        Log.error('Cannot load cdylib ' .. tostring(r))
        IS_OK = false
    else
        M.encode, M.decode = r.encode, r.decode
        Log.ok("Successfully loaded 'sonic_json'")

        IS_OK = true
    end

    --IS_OK = false
end


-- ----------------------------------------------------------------------------------------
-- Interface (Errors by default. Patched during init)
M.init = function()
    init()
    return M
end

M.encode = function(table)
    local string = Util.JsonEncode(table)
    if type(string) ~= "string" then return nil, string end
    return string
end

M.decode = function(string)
    local table = Util.JsonDecode(string)
    if type(table) ~= "table" then return nil, table end
    return table
end

M.isOk = function()
    return IS_OK
end

--init()
return M
