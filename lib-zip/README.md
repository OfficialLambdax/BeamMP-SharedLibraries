# Shared Library - Zip

## Description
Provides read access to zip files. Can be usefull to parse server side installed mods or just zip archives in general.

## Dependencies
- `Log3.lua`, `inspect.lua`, `colors.lua` from the `libs` folder.

## Example

```lua
local Zip = require("clibs/Zip")
local Log = require("libs/Log3") -- optional


local function testReadZip()
    local my_zip_file = "Resources/Client/AnyModName.zip"
    local my_directory_inside_the_zip = 'mod_info/' -- directories cannot start with a /, but must end with a /
    local my_file_inside_the_zip = 'mod_info/>>mod_id<</info.json'
    local my_file_to_search_for = "info.json"

    -- --------------------------------------
    -- Opening and loading a zip

    local zip, err = Zip.new(my_zip_file)
    if not zip then
        Log.errorf("Cannot open zip - %s", err)
        return
    end
    Log.ok('Successfully opened the zip')

    -- The shared library does not automatically index all the contents of a zip.
    -- The zip only needs to be indexed if you perform lookup operations, such as :exists(), listDirectory(), :findFileRecursive() or :getFolderSizeRecursive()
    -- If you just read from files within the zip because you know of their certain locations then indexing is not required.
    zip:index()

    -- --------------------------------------
    -- Reading a file from a zip

    if not zip:exists(my_file_inside_the_zip) then
        Log.warnf("There is no file in the zip at path %s", my_file_inside_the_zip)

    else
        Log.infof("The file is %s bytes in size", zip:getFileSize(my_file_inside_the_zip))

        -- read a file from the zip
        local mod_info, err = zip:readFileAsUTF8(my_file_inside_the_zip)
        if not mod_info then
            Log.errorf("Cannot read file from zip - %s", err)

        else
            Log.ok('Successfully read file from zip')
        end
    end

    -- --------------------------------------
    -- Parsing a zip

    local directory_contents = zip:listDirectory('/')
    Log.info('The following contents can be found at the zip root', directory_contents)

    -- Search a file within the given directory and every sub directory
    local find_file_path = zip:findFileRecursive(my_directory_inside_the_zip, my_file_to_search_for)
    if not find_file_path then
        Log.errorf('Could not find file %s', my_file_to_search_for)

    else
        Log.okf("Successfully found file at %s", find_file_path)
    end

    local directory_size = zip:getFolderSizeRecursive(my_directory_inside_the_zip)
    Log.okf("The directory size is %s", directory_size)

    -- --------------------------------------
    -- You can find all available functions within the Zip.lua
end


-- The BeamMP Server runs this function for us once the script has fully loaded.
-- Its preferable to run any initialization here
function onInit()
    Zip.init() -- Zip requires init
    if not Zip.isOk() then
        Log.error("Zip is not available. Test cannot be executed")

    else
        testReadZip()
    end
end
```
