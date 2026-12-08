# Load this project's ESP-IDF environment with: source env.sh
_esp_temperature_env() {
    local project_dir idf_version sdk_dir host_python
    project_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd) || return
    idf_version=${ESP_IDF_VERSION:-$(python3 -c 'import sys, tomllib; print(tomllib.load(open(sys.argv[1], "rb"))["env"]["ESP_IDF_VERSION"])' "$project_dir/.cargo/config.toml")} || return
    sdk_dir=${ESP_IDF_SDK_DIR:-"$HOME/esp/esp-idf-$idf_version"}

    if [[ ! -r "$sdk_dir/export.sh" ]]; then
        printf 'ESP-IDF %s not found at %s (override with ESP_IDF_SDK_DIR).\n' "$idf_version" "$sdk_dir" >&2
        return 1
    fi

    # Use the same host Python version as install.sh if managed Python is available.
    if command -v uv >/dev/null && host_python=$(uv python find --no-project 3.12 2>/dev/null); then
        export PATH="$(dirname -- "$host_python"):$PATH"
    fi
    source "$sdk_dir/export.sh" || return
    command -v riscv32-esp-elf-gcc >/dev/null
}

if [[ ${BASH_SOURCE[0]} == "$0" ]]; then
    printf 'Run source env.sh instead.\n' >&2
    exit 1
fi
_esp_temperature_env