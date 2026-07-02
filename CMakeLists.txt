cmake_minimum_required(VERSION 3.28)
project(Browser VERSION 0.1.0 LANGUAGES CXX C)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# ============================================================
# Build options
# ============================================================
option(BUILD_TESTS "Build tests" ON)
option(BUILD_RENDERER_PROCESS "Build renderer process" ON)
option(BUILD_NETWORK_PROCESS "Build network service process" ON)
option(ENABLE_GPU_PROCESS "Build GPU process" ON)

# ============================================================
# Find Qt6
# ============================================================
find_package(Qt6 REQUIRED COMPONENTS 
    Widgets 
    Core 
    Gui 
    Network
)

# ============================================================
# Rust integration via Corrosion
# ============================================================
include(FetchContent)
FetchContent_Declare(
    Corrosion
    GIT_REPOSITORY https://github.com/corrosion-rs/corrosion.git
    GIT_TAG v0.5.1
)
FetchContent_MakeAvailable(Corrosion)

# Import Rust crates
corrosion_import_crate(
    MANIFEST_PATH "${CMAKE_SOURCE_DIR}/crates/browser-engine/Cargo.toml"
)

# ============================================================
# C++ GUI sources
# ============================================================
set(GUI_SOURCES
    src/main.cpp
    src/browser_app.cpp
    src/main_window.cpp
    src/tab_widget.cpp
    src/address_bar.cpp
    src/toolbar.cpp
    src/process_manager.cpp
    src/update_dialog.cpp
    src/bookmark_manager.cpp
    src/history_panel.cpp
    src/download_manager.cpp
    src/settings_dialog.cpp
    src/dev_tools/inspector.cpp
    src/dev_tools/console.cpp
    src/dev_tools/network_monitor.cpp
    src/ffi_bridge.cpp
)

set(GUI_HEADERS
    src/browser_app.h
    src/main_window.h
    src/tab_widget.h
    src/address_bar.h
    src/toolbar.h
    src/process_manager.h
    src/update_dialog.h
    src/bookmark_manager.h
    src/history_panel.h
    src/download_manager.h
    src/settings_dialog.h
    src/dev_tools/inspector.h
    src/dev_tools/console.h
    src/dev_tools/network_monitor.h
    src/ffi_bridge.h
)

# ============================================================
# Main executable
# ============================================================
qt_add_executable(Browser
    ${GUI_SOURCES}
    ${GUI_HEADERS}
)

target_include_directories(Browser PRIVATE
    ${CMAKE_SOURCE_DIR}/src
)

target_link_libraries(Browser PRIVATE
    Qt6::Widgets
    Qt6::Core
    Qt6::Gui
    Qt6::Network
    browser-engine
)

# Set application properties
set_target_properties(Browser PROPERTIES
    WIN32_EXECUTABLE TRUE
    MACOSX_BUNDLE TRUE
)

# ============================================================
# Tests
# ============================================================
if(BUILD_TESTS)
    enable_testing()
    add_subdirectory(tests)
endif()

# ============================================================
# Install
# ============================================================
install(TARGETS Browser
    BUNDLE DESTINATION .
    RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR}
)

install(DIRECTORY resources/
    DESTINATION ${CMAKE_INSTALL_DATADIR}/browser/resources
)
