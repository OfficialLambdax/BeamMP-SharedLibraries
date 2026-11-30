
local Log = require("libs/Log3")

local IS_OK = false


local M = {}


-- ------------------------------------------------------------------------------------
-- Init
M.init = function(trigger_client_event)
    Log.load("Trying to load cdylib 'lua_minifier'")
    local is_ok, r = pcall(require, "lua_minifier")
    if not is_ok then
        Log.error('Cannot load cdylib ' .. tostring(r))
        IS_OK = false

    else
		M.minify = r.minify
        Log.ok("Successfully loaded 'lua_minifier'")
        IS_OK = true
    end

	return M
end

-- ------------------------------------------------------------------------------------
-- Interface
M.isOk = function() return IS_OK end

M.minify = function() end

--M.init()
return M
