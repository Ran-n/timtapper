#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/10 21:15:03.448620
#+ Revised: 	2026/12/24 01:08:25.725449
# ------------------------------------------------------------------------------

# The checks to run before every push to main or of a version tag, which GitHub also runs for pull requests
# (.github/workflows/ci.yml; docs/development.md, "CI"):
#   bash packaging/ci.sh            every job that runs on this OS: python everywhere, rust on Windows
#   bash packaging/ci.sh python     the Python tooling: a locked install, format, lint, then the default test run
#                                   (the markers that drive a built app stay out, pyproject.toml's addopts)
#   bash packaging/ci.sh rust       the Rust app, on Windows: format, clippy on Windows, Android and the web, rustdoc
#                                   with warnings as errors, cargo audit, every test under the coverage gate
#   bash packaging/ci.sh android-build  (GitHub's android job, Linux) the release APK for every ABI, unsigned: signed
#                                   with a throwaway key made here, never the upload key (packaging/android/build.py)
#   bash packaging/ci.sh android-check  (inside the emulator, after android-build) the APK starts and its first screen
#                                   is drawn (packaging/android/first_frame.py)
# The runners install the tools (the Rust toolchain, cargo-llvm-cov, cargo-audit, uv, dx, the Android SDK and NDK);
# this script only checks them.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

die() {
    echo "ci.sh: $*" >&2
    exit 1
}

# echoes each command before it runs, so a CI log shows what failed
run() {
    echo "+ $*"
    "$@"
}

is_windows() {
    case "$(uname -s)" in
        MINGW* | MSYS*) return 0 ;;
        *) return 1 ;;
    esac
}

python_checks() {
    run uv sync --locked
    run uv run ruff format --check .
    run uv run ruff check .
    run uv run pytest
}

# cargo-llvm-cov and cargo-audit are installed by the runner (CI: taiki-e/install-action at these versions)
require_cargo_tool() { # require_cargo_tool <subcommand> <version>
    local found
    found="$(cargo "$1" --version 2>/dev/null || true)"
    if [[ "$found" != *"$2"* ]]; then
        die "cargo $1 $2 is needed (CI installs it): cargo install cargo-$1 --version $2 --locked"
    fi
}

# the root of the Android NDK, whose clang compiles the C of ring and zstd for the Android and web targets (CI: the
# runner's NDK; here the newest under the SDK folder)
android_ndk_root() {
    local ndk="${ANDROID_NDK_LATEST_HOME:-}"
    if [[ -z "$ndk" ]]; then
        ndk="$(ls -d "$HOME"/Android/sdk/ndk/*/ 2>/dev/null | sort -V | tail -n 1 || true)"
        ndk="${ndk%/}"
    fi
    [[ -n "$ndk" && -d "$ndk" ]] || die "no Android NDK: set ANDROID_NDK_LATEST_HOME to one (CI's runner sets it)"
    if command -v cygpath >/dev/null 2>&1; then
        ndk="$(cygpath -m "$ndk")"
    fi
    echo "$ndk"
}

# the Android and web lints compile C with the NDK clang, in a subshell so the settings don't reach the tests
android_and_web_clippy() {
    (
        local ndk_root ndk_bin
        ndk_root="$(android_ndk_root)"
        ndk_bin="$ndk_root/toolchains/llvm/prebuilt/windows-x86_64/bin"
        export ANDROID_NDK_HOME="$ndk_root"
        export CC_x86_64_linux_android="$ndk_bin/x86_64-linux-android28-clang.cmd"
        export AR_x86_64_linux_android="$ndk_bin/llvm-ar.exe"
        export CC_wasm32_unknown_unknown="$ndk_bin/clang.exe"
        export AR_wasm32_unknown_unknown="$ndk_bin/llvm-ar.exe"
        run cargo clippy --workspace --exclude timtapper-leaders --exclude timtapper-sign \
            --target x86_64-linux-android --features timtapper/mobile,timtapper/desktop -- -D warnings
        run cargo clippy -p timtapper --target x86_64-linux-android --features timtapper/mobile -- -D warnings
        run cargo clippy --workspace --exclude timtapper-leaders --exclude timtapper-sign \
            --target wasm32-unknown-unknown --features timtapper/web -- -D warnings
    )
}

rust_checks() {
    is_windows || die "the rust checks run on Windows (the CI's windows-latest runner and this PC)"
    require_cargo_tool llvm-cov 0.9.1
    require_cargo_tool audit 0.22.2
    run cargo fmt --all --check
    run cargo clippy --workspace --all-targets --features timtapper/desktop -- -D warnings
    run cargo clippy -p timtapper --all-targets --features timtapper/desktop,timtapper/test-driver -- -D warnings
    (
        export RUSTDOCFLAGS="-D warnings" # a broken doc link fails
        run cargo doc --workspace --no-deps --document-private-items --features timtapper/desktop
    )
    android_and_web_clippy
    # a known vulnerability in any dependency fails; the informational notices (unmaintained crates dioxus 0.7.10
    # brings) are listed in docs/development.md, "Dependencies"
    run cargo audit
    # every test, under coverage: fails on a failed test or under the line gate (packaging/rust_coverage.toml)
    run python packaging/rust_coverage.py lines
    # the same crates built with the test driver, as the rendered tests' builds are
    run cargo test -p timtapper -p timtapper-ui-workspace -p timtapper-share-sheet \
        --features timtapper/desktop,timtapper/test-driver,timtapper-ui-workspace/test-driver,timtapper-share-sheet/test-driver
}

# the release APKs, unsigned: build.py signs with the upload key unless TIMTAPPER_KEYSTORE says otherwise, so this makes
# a throwaway key for the run, in a folder removed at the end (the upload key never reaches CI)
android_build() {
    # `keys` stays global: the trap runs once the function has returned, when a local one is gone
    [[ -n "${ANDROID_NDK_LATEST_HOME:-}" ]] || die "no Android NDK: the runner sets ANDROID_NDK_LATEST_HOME"
    local password
    keys="$(mktemp -d)"
    trap 'rm -rf "$keys"' EXIT
    password="$(uv run python -c 'import secrets; print(secrets.token_hex(16))')"
    run keytool -genkeypair -keystore "$keys/ci.jks" -storetype PKCS12 -alias upload -keyalg RSA -keysize 2048 \
        -validity 2 -storepass "$password" -keypass "$password" -dname "CN=timtapper CI throwaway"
    export TIMTAPPER_KEYSTORE="$keys/ci.jks" TIMTAPPER_KEY_ALIAS=upload TIMTAPPER_KEY_PASSWORD="$password"
    export ANDROID_NDK_HOME="$ANDROID_NDK_LATEST_HOME"
    run uv run python packaging/android/build.py --unsigned
}

# the one APK the emulator job installs: the x86_64 one of android-build
android_check() {
    local apks=(dist/timtapper-*-x86_64.apk)
    [[ ${#apks[@]} -eq 1 && -f "${apks[0]}" ]] || die "expected one dist/timtapper-*-x86_64.apk, found ${#apks[@]}"
    run uv run python packaging/android/first_frame.py "${apks[0]}"
}

case "${1:-}" in
    python) python_checks ;;
    rust) rust_checks ;;
    android-build) android_build ;;
    android-check) android_check ;;
    "")
        python_checks
        if is_windows; then
            rust_checks
        fi
        ;;
    *) die "usage: bash packaging/ci.sh [python|rust|android-build|android-check]" ;;
esac
