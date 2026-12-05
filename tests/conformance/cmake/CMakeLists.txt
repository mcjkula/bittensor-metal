cmake_minimum_required(VERSION 3.16)
project(bittensor_metal_consumer C CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

find_package(BittensorMetal ${BITTENSOR_METAL_REQUIRED_VERSION} EXACT REQUIRED)
enable_testing()
get_filename_component(BITTENSOR_METAL_C_FIXTURES "${BITTENSOR_METAL_C_FIXTURES}"
  ABSOLUTE BASE_DIR "${CMAKE_CURRENT_LIST_DIR}/../../..")
include(c_api_kat.cmake)

function(enable_strict_warnings target)
  if(MSVC)
    target_compile_options(${target} PRIVATE /W4 /WX)
    target_compile_definitions(${target} PRIVATE _CRT_SECURE_NO_WARNINGS)
  else()
    target_compile_options(
      ${target}
      PRIVATE -Wall -Wextra -Wpedantic -Wconversion -Wcast-qual -Werror)
  endif()
endfunction()

function(add_bittensor_metal_consumers suffix library)
  add_executable(bittensor_metal_${suffix}_c_api_kat
    ${BITTENSOR_METAL_C_KAT_SOURCES})
  target_include_directories(bittensor_metal_${suffix}_c_api_kat PRIVATE ${BITTENSOR_METAL_C_FIXTURES})
  enable_strict_warnings(bittensor_metal_${suffix}_c_api_kat)
  target_link_libraries(bittensor_metal_${suffix}_c_api_kat PRIVATE ${library})
  add_test(NAME bittensor_metal_${suffix}_c_api_kat
    COMMAND bittensor_metal_${suffix}_c_api_kat)

  add_executable(bittensor_metal_${suffix}_consumer ../c_consumer.c)
  enable_strict_warnings(bittensor_metal_${suffix}_consumer)
  target_link_libraries(bittensor_metal_${suffix}_consumer PRIVATE ${library})
  add_test(
    NAME bittensor_metal_${suffix}_consumer
    COMMAND bittensor_metal_${suffix}_consumer)

  add_executable(bittensor_metal_${suffix}_retained_cpp
    ../runtime_retained_consumer.cpp
    ${BITTENSOR_METAL_C_FIXTURES}/c_fixtures.c)
  target_include_directories(bittensor_metal_${suffix}_retained_cpp PRIVATE ${BITTENSOR_METAL_C_FIXTURES})
  enable_strict_warnings(bittensor_metal_${suffix}_retained_cpp)
  target_link_libraries(bittensor_metal_${suffix}_retained_cpp PRIVATE ${library})
  add_test(NAME bittensor_metal_${suffix}_retained_cpp
    COMMAND bittensor_metal_${suffix}_retained_cpp)

  add_executable(bittensor_metal_${suffix}_metadata_call_encode
    ../../../docs/examples/metadata_call_encode.c
    ../metadata_call_encode_main.c)
  enable_strict_warnings(bittensor_metal_${suffix}_metadata_call_encode)
  target_link_libraries(bittensor_metal_${suffix}_metadata_call_encode PRIVATE ${library})
  add_test(NAME bittensor_metal_${suffix}_metadata_call_encode
    COMMAND bittensor_metal_${suffix}_metadata_call_encode
      ${CMAKE_CURRENT_LIST_DIR}/../../../metadata/subtensor.scale)

  add_executable(bittensor_metal_${suffix}_metadata_value_cursor_next
    ../../../docs/examples/metadata_value_cursor_next.c
    ../metadata_value_cursor_next_main.c
    ${BITTENSOR_METAL_C_FIXTURES}/c_fixtures.c)
  target_include_directories(bittensor_metal_${suffix}_metadata_value_cursor_next PRIVATE ${BITTENSOR_METAL_C_FIXTURES})
  enable_strict_warnings(bittensor_metal_${suffix}_metadata_value_cursor_next)
  target_link_libraries(bittensor_metal_${suffix}_metadata_value_cursor_next PRIVATE ${library})
  add_test(NAME bittensor_metal_${suffix}_metadata_value_cursor_next
    COMMAND bittensor_metal_${suffix}_metadata_value_cursor_next)

endfunction()

add_bittensor_metal_consumers(static BittensorMetal::metal_static)

if(TARGET BittensorMetal::metal_shared)
  add_bittensor_metal_consumers(shared BittensorMetal::metal_shared)
endif()
