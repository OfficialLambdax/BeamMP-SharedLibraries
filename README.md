# BeamMP-SharedLibraries
This repository provides lua compatible cdylibs that extend the BeamMP server environment without requiring lua rocks or OS specific packages.

## Motivation
BeamMP server run within many environments:
- Docker containers
- On a bare metal machine
- Behind systemd services
- In pterodactyl containers
- On windows
- Or inside hoster provided game server environments

Server scripts that require additional functionality, such as for example http requests, currently rely on approaches that are not consistently available across all system environments. And they may require:
- [lua rocks](https://luarocks.org/) dependencies,
- or system binaries (eg wget, curl etc.)

Both of which most often require the eventual user of the server script to preinstall the dependencies first. Which can be very inconvenient or straight impossible to perform.

This repository aims to propose a third way to extend the server's lua environment where server scripts can just bundle required functionalities within the server scripts themselfs so that using a script is a simple as to install the script and start the server.


## Usage
Each folder in this repository that starts with `lib-`, such as eg `lib-zip` contains a shared library and their describtion.

Once you have decided to use a shared library the way you install it is straight forward.
1. Within your server script `Resources/Server/YourServerScript` create two folder. `libs` and `clibs`
2. Within the root for this repository is a folder named `libs`. When you visit the `lib-x` folder of the shared libraries it defines which lua libaries it requires from `libs`. Grab the ones required and drop them into your scripts `Resources/Server/YourServerScript/libs` folder.
3. Next grab the appropriate clib from the shared libaries root folder and move it into your scripts `clibs` folder. eg. `lib-zip/Zip.lua` -> `Resources/Server/YourServerScript/clibs/Zip.lua`
4. And lastly grab the shared library itself and move it into the root of your scripts folder without renaming the file. eg `lib-zip/zip.so` -> `Resources/Server/YourServerScript/zip.so`.

Example file structure within your server script
```
./main.lua          <- Your script
./zip.so            <- The shared library
./clibs/Zip.lua     <- The wrapper of the shared library
./libs/Log3.lua     <- The dependencies of the wrapper
./libs/inspect.lua
./libs/colors.lua
```

For direct example usages please see each shared libraries readme.

Note: The shared libraries in this repository only load in Linux environments. But some shared library wrappers automatically evaluate alternatives if the shared library cannot be loaded to maintain the functionality even if the script is run on another OS.


## Shared Libraries

### F64
> Provides an interface for 64 bit numbers

### Hash
> Provides a hardware accelerated hashing algorhytm for input caching

### Http
> Provides simple http get and post requests with an extra functionality to read non blockingly

### LuaMinifier
> Lua code minifier made for sending bandwidth reduced lua payloads to game clients.

### SonicJson
> A Json library that uses parallelism to encode & decode strict json.

### Zip
> A library that allows parsing and reading from zip files, such as from `Resources/Client/*` mods.


## Self compilation
If you want to self compile the shared libraries please follow this guide.

### Linux only
1. Install rust on your OS. Since this is distribution dependent there is no single way. Please visit https://rust-lang.org/tools/install. On arch based distributions it would be `sudo pacman -S rustup && rustup update stable`
2. Run the `build.sh` script from within the root for this repository `chmod +x build.sh && ./build.sh`