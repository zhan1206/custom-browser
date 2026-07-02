# Test configuration
enable_testing()

# HTML parser tests
add_test(
    NAME html_parser_test
    COMMAND cargo test --package html-parser
    WORKING_DIRECTORY ${CMAKE_SOURCE_DIR}
)

# Netstack tests
add_test(
    NAME netstack_test
    COMMAND cargo test --package netstack
    WORKING_DIRECTORY ${CMAKE_SOURCE_DIR}
)

# Storage tests
add_test(
    NAME storage_test
    COMMAND cargo test --package storage
    WORKING_DIRECTORY ${CMAKE_SOURCE_DIR}
)
