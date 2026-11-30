#!/bin/bash

cd lib-f64/src-f64
cargo build --release && mv target/release/libf64.so ../f64.so
cd ../..

cd lib-hash/src-hash
cargo build --release && mv target/release/libhash.so ../hash.so
cd ../..

cd lib-http/src-http
cargo build --release && mv target/release/libhttp.so ../http.so
cd ../..

cd lib-lua-minifier/src-lua-minifier
cargo build --release && mv target/release/liblua_minifier.so ../lua_minifier.so
cd ../..

cd lib-sonic-json/src-sonic-json
cargo build --release && mv target/release/libsonic_json.so ../sonic_json.so
cd ../..

cd lib-zip/src-zip
cargo build --release && mv target/release/libzip.so ../zip.so
cd ../..
