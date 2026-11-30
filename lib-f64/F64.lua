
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
    Log.load("Trying to load cdylib 'f64'")
    local is_ok, r = pcall(require, "f64")
    if not is_ok then
        Log.error('Cannot load cdylib ' .. tostring(r))
        IS_OK = false
    else
        M.toNumber, M.multiply, M.divide, M.add, M.sub = r.toNumber, r.multiply, r.divide, r.add, r.sub
        Log.ok("Successfully loaded 'f64'")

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

M.toNumber = function(number_as_string)
    return nil, "f64 failed to load or wasnt initialized."
end

M.multiply = function(a_as_string, b_as_string)
    return nil, "f64 failed to load or wasnt initialized."
end

M.divide = function(a_as_string, b_as_string)
    return nil, "f64 failed to load or wasnt initialized."
end

M.add = function(a_as_string, b_as_string)
    return nil, "f64 failed to load or wasnt initialized."
end

M.sub = function(a_as_string, b_as_string)
    return nil, "f64 failed to load or wasnt initialized."
end

M.isOk = function()
    return IS_OK
end

--init()
return M
