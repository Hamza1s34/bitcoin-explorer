#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

# rustup and Homebrew Rust may coexist. Use the compiler with the installed target.
if command -v rustup >/dev/null 2>&1; then
    RUSTC=${RUSTC:-$(rustup which rustc)}
    export RUSTC
fi
if [ "$(uname -s)" = Darwin ] && command -v brew >/dev/null 2>&1; then
    if qb_llvm_prefix=$(brew --prefix llvm 2>/dev/null); then
        CC_wasm32_unknown_unknown=${CC_wasm32_unknown_unknown:-$qb_llvm_prefix/bin/clang}
        AR_wasm32_unknown_unknown=${AR_wasm32_unknown_unknown:-$qb_llvm_prefix/bin/llvm-ar}
        export CC_wasm32_unknown_unknown AR_wasm32_unknown_unknown
    fi
fi
qb_bindgen=${WASM_BINDGEN:-wasm-bindgen}
"$qb_bindgen" --version
for qb_crate in tools-core local-tools; do
    case "$qb_crate" in
        tools-core) qb_name=qbitcoin_tools_core; qb_features="--features wasm" ;;
        local-tools) qb_name=qbitcoin_local_tools; qb_features="" ;;
    esac
    cargo build --manifest-path "backend/$qb_crate/Cargo.toml" --target wasm32-unknown-unknown --release --locked $qb_features
    "$qb_bindgen" "backend/$qb_crate/target/wasm32-unknown-unknown/release/$qb_name.wasm" --target web --out-dir frontend/site/assets/wasm --no-typescript
done
