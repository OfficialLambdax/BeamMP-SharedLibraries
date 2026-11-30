
--[[
    Notes
        - No alternates available

]]

local Log = require("libs/Log3")

local M = {}

local IS_OK = false

-- ----------------------------------------------------------------------------------------
-- Internal
local function openZip(path)
    return nil, "zip failed to load or wasnt initialized."
end

local function filePath(string)
	local _, pos = string:find(".*/")
	if pos == nil then return nil end
	
	return string:sub(1, pos)
end

local function fileName(string)
	local str = string:sub(1):gsub("\\", "/")
	local _, pos = str:find(".*/")
	if pos == nil then return string end
	return str:sub(pos + 1, -1)
end

-- ----------------------------------------------------------------------------------------
-- Load
local function init()
    Log.load("Trying to load cdylib 'zip'")
    local is_ok, r = pcall(require, "zip")
    if not is_ok then
        Log.error('Cannot load cdylib ' .. tostring(r))
        IS_OK = false
    else
        openZip = r.openZip
        Log.ok("Successfully loaded 'zip'")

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

M.isOk = function()
    return IS_OK
end

M.new = function(path)
    local handle, err = openZip(path)
    if not handle then return nil, err end

    local Zip = {
        zip = handle,
        files = nil, -- filled once requested
        files_lookup = {},

        --[[----------------------------------------
            ["dir_path"] = table
                [1..n] = string (eg. "myFile.txt" not "path/myFile.txt")
        ]]
        files_tree = {}
        --><----------------------------------------
    }

    -- ------------------------------------------------------
    -- Interface
    function Zip:index()
        local files = self.zip:getFileList()
        self.files = files
        self.files_tree['/'] = {}
        -- NOTE: if the zip lib allows writing in the future then it should reset the self.files_lookup/files_tree before refreshing it
        for _, file in ipairs(files) do
            self.files_lookup[file] = true
            
            -- if is dir
            if file:sub(-1) == '/' then
                self.files_tree[file] = {}
                local file_no_dash = file:sub(1, -2)
                table.insert(self.files_tree[filePath(file_no_dash) or '/'], fileName(file_no_dash) .. '/')
            else
                table.insert(self.files_tree[filePath(file)], fileName(file))
            end
        end

        return self
    end

    -- directories must end with a /
    function Zip:exists(path)
        return self.files_lookup[path]
    end

    -- director path must end with a /
    function Zip:listDirectory(path)
        return self.files_tree[path]
    end

    function Zip:findFileRecursive(path, file)
        if not self:exists(path) then return end
        local try_path = path .. file
        if self:exists(try_path) then return try_path end

        for _, v in ipairs(self:listDirectory(path)) do
            if v:sub(-1) == '/' then
                local found = self:findFileRecursive(path .. v, file)
                if found then return found end
            end
        end

        return nil
    end

    function Zip:readFileAsUTF8(path)
        return self.zip:readFileAsUTF8(path)
    end

    function Zip:readFileAsBytes(path)
        return self.zip:readFileAsBytes(path)
    end

    function Zip:getFileSize(path)
        return self.zip:getFileSize(path)
    end

    -- this * 0.00000095367432 = megabytes
    function Zip:getFolderSizeRecursive(path)
        local total = 0
        for _, file in ipairs(self.files_tree[path]) do
            if file:sub(-1) == '/' then
                total = total + self:getFolderSizeRecursive(path .. file)

            else
                local size = self:getFileSize(path .. file)
                total = total + size
            end
        end

        return total
    end

    return Zip
end

--init()
return M
