--[[
	Notes
		- Server only library
		- If the collect mod is enabled then only one script should call the printCollect function.
]]

local Inspect = require("libs/inspect")
local Color = require("libs/colors")

local M = {}

local IS_COLLECT_MODE = false
local COLLECT = {}

--[[--------------------------------------------
	["source.source"] = table
		[source_path] = string (formatted)
		[function_index] = table
			["line_number"] = string (function name)
]]
local SOURCE_CACHE = {}
--><--------------------------------------------

local TAGS = {
	FATAL = Color.lightRed('FATAL'),
	ERROR = Color.lightRed("ERROR"),
	WARN = Color.lightYellow("-WARN"),
	OK = Color.lightGreen("---OK"),
	LOAD = Color.darkPurple("-LOAD"),
	INFO = Color.bold("-INFO"),
	DEBUG = Color.lightYellow("DEBUG"),
	NONE = Color.grey("-----")
}

local FUNCTION_MATCHES = {
    "^%s*local%s+function%s+([%w_]+)",
    "^%s*function%s+([%w_]+)%s*%(",
    "^%s*function%s+[%w_%.:]+[%.:]([%w_]+)%s*%(",
    "^%s*local%s+([%w_]+)%s*=%s*function",
    "^%s*([%w_]+)%s*=%s*function",
    "^%s*[%w_%.:]+[%.:]([%w_]+)%s*=%s*function",
}


-- ------------------------------------------------------------------------------------
-- Common
local function split(string, delimeter)
	local t = {}
	for str in string.gmatch(string, "([^" .. delimeter .. "]+)") do
		table.insert(t, str)
	end
	return t
end

local function tableInsert(input, ...)
	for i = 1, select('#', ...) do
		local v = select(i, ...)
		table.insert(input, v)
	end
	return input
end

local function tableClear(table)
	for k, _ in pairs(table) do table[k] = nil end
	return table
end

local function evalSourcePath(source)
	if not source.source or #source.source == 0 then return end

	local path = split(source.source, '/')
	if #path < 3 then return end
	
	local source = {}
	for i = 3, #path - 1 do
		local folder = path[i]
		tableInsert(source, folder, '/')
	end
	if #path > 4 then
		table.insert(source, path[#path]:sub(1, -5))
	else
		source[#source] = nil
	end

	return table.concat(source)
end

local function evalFunctionIndex(source)
	if not source.source or #source.source == 0 then return end

	local file = source.source
	if file:sub(1, 1) == '@' then file = file:sub(2) end

	local handle = io.open(file, 'r')
	if not handle then return end

	local function_index = {}
	local line_number = 1
	for line in handle:lines() do
		if line:find('function') then
			for _, match in ipairs(FUNCTION_MATCHES) do
				local try_name = line:match(match)
				if try_name then
					function_index[line_number] = try_name
					break
				end
			end
		end

		line_number = line_number + 1
	end
	handle:close()

	return function_index
end

local function evalSourceFunction(source, function_index)
	return function_index[source.linedefined or 0]
end

local function formatVarArg(into, ...)
	for i = 1, select('#', ...) do
		local v = select(i, ...)
		v = (type(v) == "table") and Inspect.inspect(v) or tostring(v)
		
		tableInsert(into, v, '	')
	end
	into[#into] = nil
end

local function formatInput(source, source_function, ...)
	local final = {source, source_function and string.format('^l.%s^r', source_function) or '', ' '}
	formatVarArg(final, ...)
	return table.concat(final)
end

local function printLog(source_path, source_function, tag, ...)
	local formatted = formatInput(source_path, source_function, ...)
	formatted = Color.build(formatted, tag)

	if IS_COLLECT_MODE then
		tableInsert(COLLECT, formatted, '\n')
	else
		printRaw(formatted)
	end
end

local function evalSource(source)
	local cache = SOURCE_CACHE[source.source]
	if cache then return cache.source_path, cache.function_index end

	local source_path = string.format('^l%s^r', evalSourcePath(source) or "UNK")
	local function_index = evalFunctionIndex(source)
	SOURCE_CACHE[source.source] = {
		source_path = source_path,
		function_index = function_index
	}

	return source_path, function_index
end

local function evalLogBasics(source)
	local source_path, function_index = evalSource(source)
	return source_path, evalSourceFunction(source, function_index)
end


-- ------------------------------------------------------------------------------------
-- Extra
M.setCollectMode = function(state)
	IS_COLLECT_MODE = state
	if not state then M.printCollect() end
	return M
end

M.printCollect = function()
	if #COLLECT == 0 then return end
	COLLECT[#COLLECT] = nil -- wipe last \n
	printRaw(table.concat(COLLECT))
	tableClear(COLLECT)
end

-- ------------------------------------------------------------------------------------
-- Logging
M.fatal = function(...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.FATAL, ...)
end

M.error = function(...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.ERROR, ...)
end

M.warn = function(...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.WARN, ...)
end

M.ok = function(...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.OK, ...)
end

M.load = function(...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.LOAD, ...)
end

M.info = function(...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.INFO, ...)
end

M.debug = function(...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.DEBUG, ...)
end

M.none = function(...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.NONE, ...)
end

-- ------------------------------------------------------------------------------------
-- Logging w. format
M.fatalf = function(into, ...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.FATAL, string.format(into, ...))
end

M.errorf = function(into, ...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.ERROR, string.format(into, ...))
end

M.warnf = function(into, ...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.WARN, string.format(into, ...))
end

M.okf = function(into, ...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.OK, string.format(into, ...))
end

M.loadf = function(into, ...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.LOAD, string.format(into, ...))
end

M.infof = function(into, ...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.INFO, string.format(into, ...))
end

M.debugf = function(into, ...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.DEBUG, string.format(into, ...))
end

M.nonef = function(into, ...)
	local source_path, source_function = evalLogBasics(debug.getinfo(2))
	printLog(source_path, source_function, TAGS.DONE, string.format(into, ...))
end


return M

