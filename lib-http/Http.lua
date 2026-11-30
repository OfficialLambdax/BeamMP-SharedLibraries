
--[[
    Todo
        - Create alternates
]]

local Log = require("libs/Log3")

local M = {}

local ALTERNATIVES = {
    --"curl -s %s --output httpGetTemp.dat",
    --"wget -q -O httpGetTemp.dat %s"
}
local ALTERNATIVE_SAMPLE_URL = "https://one.one.one.one/"
local ALTERNATE_FILE_PATH = "httpGetTemp.dat"
local ALTERNATIVE

local IS_OK = false

-- ----------------------------------------------------------------------------------------
-- Load
local function evalAlternates()
    for _, alternate in ipairs(ALTERNATIVES) do
        local is_ok, r = pcall(os.execute, alternate:format(ALTERNATIVE_SAMPLE_URL))
        if is_ok and r then
            return alternate
        end
    end
end

--[[
local function alternateGetToFile(url, v1, v2, file_path)
    local is_ok, r = pcall(os.execute, ALTERNATIVE:format(url))
    if not is_ok then return nil, r
    elseif not r then return nil, "Unknown error"
    end

    FS.Rename("httpGetTemp.dat", file_path) -- TEST
    return true
end

local function alternateGet(url)
    local is_ok, r = alternateGetToFile(url, nil, nil, ALTERNATE_FILE_PATH)
    if not is_ok then return nil, r end
    
    local handle = io.open(ALTERNATE_FILE_PATH, "r")
    if not handle then return nil, "Unknown error" end

    local data = handle:read("*all")
    handle:close()
    FS.Remove(ALTERNATE_FILE_PATH)

    return data
end
]]

local function init()
    Log.load("Trying to load cdylib 'http'")
    local is_ok, r = pcall(require, "http")
    if not is_ok then
        Log.error('Cannot load cdylib ' .. tostring(r))

        Log.load('Trying alternatives')
        local alternate = evalAlternates()
        if not alternate then
            Log.fatal('Failed to find alternatives. Libary will not be functional')
            IS_OK = false
        
        --[[
        else
            ALTERNATIVE = alternate
            M.get_text, M.get_to_file = alternateGet, alternateGetToFile
            Log.ok('Found alternative system libary')
            Log.warn('Functionality is limited')

            IS_OK = true
        ]]
        end

    else
        M.getText, M.getTextWithBearer, M.getToFile, M.postText, M.getTextStream, M.getTextStreamWithBearer, M.postTextStream, M.postTextStreamWithBearer = r.getText, r.getTextWithBearer, r.getToFile, r.postText, r.getTextStream, r.getTextStreamWithBearer, r.postTextStream, r.postTextStreamWithBearer
        Log.ok("Successfully loaded 'http'")

        IS_OK = true
    end

    --IS_OK = false
end


-- ----------------------------------------------------------------------------------------
-- Interface (Errors by default. Patched during init)
M.init = function(alternates, alternate_sample_url, alternate_file_path)
    ALTERNATIVES = alternates or ALTERNATIVES
    ALTERNATIVE_SAMPLE_URL = alternate_sample_url or ALTERNATIVE_SAMPLE_URL
    ALTERNATE_FILE_PATH = alternate_file_path or ALTERNATE_FILE_PATH

    init()
    return M
end

M.get_text = function(url, content_type, ignore_ssl_errors)
    return nil, "Http failed to load or wasnt initialized. No http option available on this system."
end

M.get_text_with_bearer = function(url, content_type, ignore_ssl_errors, token)
    return nil, "Http failed to load or wasnt initialized. No http option available on this system."
end

M.get_to_file = function(url, content_type, ignore_ssl_errors, file_path)
    return nil, "Http failed to load or wasnt initialized. No http option available on this system."
end

M.post_text = function(url, content_type, body, ignore_ssl_errors)
    return nil, "Http failed to load or wasnt initialized. No http option available on this system."
end

M.get_text_stream = function(url, content_type, ignore_ssl_errors)
    return nil, "Http failed to load or wasnt initialized. No http option available on this system."
end

M.get_text_stream_with_bearer = function(url, content_type, ignore_ssl_errors, token)
    return nil, "Http failed to load or wasnt initialized. No http option available on this system."
end

M.post_text_stream = function(url, content_type, body, ignore_ssl_errors)
    return nil, "Http failed to load or wasnt initialized. No http option available on this system."
end

M.post_text_stream_with_bearer = function(url, content_type, body, ignore_ssl_errors, token)
    return nil, "Http failed to load or wasnt initialized. No http option available on this system."
end

M.isOk = function()
    return IS_OK
end

--init()
return M
