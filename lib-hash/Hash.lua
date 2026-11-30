
--[[
    Notes
        - No alternates available

]]

local Log = require("libs/Log3")

local M = {}

local IS_OK = false

-- ----------------------------------------------------------------------------------------
-- Load
local function init()
    Log.load("Trying to load cdylib 'hash'")
    local is_ok, r = pcall(require, "hash")
    if not is_ok then
        Log.error('Cannot load cdylib ' .. tostring(r))
        IS_OK = false
    else
        M.hashString = r.hashString
        Log.ok("Successfully loaded 'hash'")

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

M.hashString = function(string, seed)
    return nil, "hash failed to load or wasnt initialized."
end

M.isOk = function()
    return IS_OK
end

--init()
return M
