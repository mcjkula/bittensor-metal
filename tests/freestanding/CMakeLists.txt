cmake_minimum_required(VERSION 3.13)

option(PICO_F0 "Add the signing and proof timings to the measurement firmware" OFF)

if(NOT DEFINED PICO_SDK_PATH OR NOT DEFINED METAL_ARCHIVE OR NOT DEFINED BITTENSOR_METAL_C_FIXTURES)
  message(FATAL_ERROR "PICO_SDK_PATH, METAL_ARCHIVE and BITTENSOR_METAL_C_FIXTURES are required")
endif()
get_filename_component(PICO_SDK_PATH "${PICO_SDK_PATH}" ABSOLUTE
  BASE_DIR "${CMAKE_CURRENT_LIST_DIR}/../..")
if(DEFINED PICO_TOOLCHAIN_PATH)
  get_filename_component(PICO_TOOLCHAIN_PATH "${PICO_TOOLCHAIN_PATH}" ABSOLUTE
    BASE_DIR "${CMAKE_CURRENT_LIST_DIR}/../..")
endif()
get_filename_component(BITTENSOR_METAL_C_FIXTURES "${BITTENSOR_METAL_C_FIXTURES}" ABSOLUTE
  BASE_DIR "${CMAKE_CURRENT_LIST_DIR}/../..")
if(NOT IS_ABSOLUTE "${METAL_ARCHIVE}")
  get_filename_component(METAL_ARCHIVE "${METAL_ARCHIVE}" ABSOLUTE
    BASE_DIR "${CMAKE_CURRENT_LIST_DIR}/../..")
endif()

execute_process(
  COMMAND git rev-parse HEAD
  WORKING_DIRECTORY "${PICO_SDK_PATH}"
  OUTPUT_VARIABLE PICO_SDK_COMMIT
  OUTPUT_STRIP_TRAILING_WHITESPACE
  RESULT_VARIABLE PICO_SDK_GIT_RESULT
)
if(NOT PICO_SDK_GIT_RESULT EQUAL 0 OR NOT PICO_SDK_COMMIT STREQUAL "a1438dff1d38bd9c65dbd693f0e5db4b9ae91779")
  message(FATAL_ERROR "references/pico-sdk is not the pinned Pico SDK 2.2.0 commit")
endif()

include("${PICO_SDK_PATH}/external/pico_sdk_import.cmake")
project(bittensor_metal_pico2 C CXX ASM)
pico_sdk_init()

file(READ "${PICO_SDK_PATH}/src/rp2_common/pico_crt0/rp2350/memmap_default.ld" PICO_STACK_MAP)
foreach(required IN ITEMS
    "KEEP(*(.stack*))\n    } > SCRATCH_Y"
    "__HeapLimit = ORIGIN(RAM) + LENGTH(RAM);"
    "__StackLimit = ORIGIN(RAM) + LENGTH(RAM);"
    "__StackTop = ORIGIN(SCRATCH_Y) + LENGTH(SCRATCH_Y);")
  string(FIND "${PICO_STACK_MAP}" "${required}" first)
  string(FIND "${PICO_STACK_MAP}" "${required}" last REVERSE)
  if(first LESS 0 OR NOT first EQUAL last)
    message(FATAL_ERROR "Pinned SDK stack map no longer has one expected declaration: ${required}")
  endif()
endforeach()
string(REPLACE "KEEP(*(.stack*))\n    } > SCRATCH_Y" "KEEP(*(.stack*))\n    } > RAM" PICO_STACK_MAP "${PICO_STACK_MAP}")
string(REPLACE "__HeapLimit = ORIGIN(RAM) + LENGTH(RAM);" "__HeapLimit = ORIGIN(RAM) + LENGTH(RAM) - 65536;" PICO_STACK_MAP "${PICO_STACK_MAP}")
string(REPLACE "__StackLimit = ORIGIN(RAM) + LENGTH(RAM);" "__StackLimit = __HeapLimit;" PICO_STACK_MAP "${PICO_STACK_MAP}")
string(REPLACE "__StackTop = ORIGIN(SCRATCH_Y) + LENGTH(SCRATCH_Y);" "__StackTop = ORIGIN(RAM) + LENGTH(RAM);" PICO_STACK_MAP "${PICO_STACK_MAP}")
string(APPEND PICO_STACK_MAP "\nASSERT(__HeapLimit >= __end__ + SIZEOF(.heap), \"test heap overlaps reserved stack\")\nASSERT(__StackBottom == __HeapLimit, \"test stack reservation disagrees with heap limit\")\n")
file(WRITE "${CMAKE_CURRENT_BINARY_DIR}/pico_stack.ld" "${PICO_STACK_MAP}")
file(SHA256 "${CMAKE_CURRENT_BINARY_DIR}/pico_stack.ld" PICO_STACK_SHA256)
file(SHA256 "${BITTENSOR_METAL_C_FIXTURES}/c_fixtures.c" PICO_FIXTURE_SOURCE_SHA256)
file(SHA256 "${BITTENSOR_METAL_C_FIXTURES}/c_fixtures.h" PICO_FIXTURE_HEADER_SHA256)

if(DEFINED METAL_CT_ARCHIVE)
  get_filename_component(METAL_CT_ARCHIVE "${METAL_CT_ARCHIVE}" ABSOLUTE
    BASE_DIR "${CMAKE_CURRENT_LIST_DIR}/../..")
  add_executable(bittensor_metal_pico2_constant_time constant_time.c)
  target_link_libraries(bittensor_metal_pico2_constant_time PRIVATE "${METAL_CT_ARCHIVE}" hardware_clocks hardware_watchdog)
  file(SHA256 "${METAL_CT_ARCHIVE}" PICO_CT_ARCHIVE_SHA256)
  set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${METAL_CT_ARCHIVE}")
  target_compile_definitions(bittensor_metal_pico2_constant_time PRIVATE PICO_CT_PROGRAM="${PICO_CT_PROGRAM}")
  set(PICO_TARGETS bittensor_metal_pico2_constant_time)
else()
  add_executable(bittensor_metal_pico2 pico2.c)
  add_executable(bittensor_metal_pico2_c_abi c_abi/pico2.c)
  set(PICO_TARGETS bittensor_metal_pico2 bittensor_metal_pico2_c_abi)
endif()
file(SHA256 "${CMAKE_CURRENT_LIST_FILE}" PICO_CMAKE_SHA256)
file(SHA256 "${CMAKE_CURRENT_LIST_DIR}/../../include/bittensor_metal.h" PICO_HEADER_SHA256)
file(SHA256 "${METAL_ARCHIVE}" PICO_METAL_SHA256)
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS
  "${CMAKE_CURRENT_LIST_DIR}/../../include/bittensor_metal.h"
  "${METAL_ARCHIVE}"
  "${BITTENSOR_METAL_C_FIXTURES}/c_fixtures.c"
  "${BITTENSOR_METAL_C_FIXTURES}/c_fixtures.h"
)
foreach(target IN LISTS PICO_TARGETS)
  get_target_property(source ${target} SOURCES)
  set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS
    "${CMAKE_CURRENT_LIST_DIR}/${source}")
  file(SHA256 "${CMAKE_CURRENT_LIST_DIR}/${source}" PICO_SOURCE_SHA256)
  set(PICO_FIXTURE_IDENTITY "")
  if(target STREQUAL "bittensor_metal_pico2")
    set(PICO_FIXTURE_IDENTITY ":${PICO_FIXTURE_SOURCE_SHA256}:${PICO_FIXTURE_HEADER_SHA256}")
    if(PICO_F0)
      string(APPEND PICO_FIXTURE_IDENTITY ":f0")
    endif()
  elseif(target STREQUAL "bittensor_metal_pico2_constant_time")
    set(PICO_FIXTURE_IDENTITY ":${PICO_CT_PROGRAM}:${PICO_CT_ARCHIVE_SHA256}")
  endif()
  string(SHA256 PICO_BUILD_ID
    "${PICO_SOURCE_SHA256}:${PICO_CMAKE_SHA256}:${PICO_HEADER_SHA256}:${PICO_METAL_SHA256}:${PICO_SDK_COMMIT}:${CMAKE_C_COMPILER_ID}:${CMAKE_C_COMPILER_VERSION}:softfp:eabi:${PICO_STACK_SHA256}${PICO_FIXTURE_IDENTITY}"
  )
  set_source_files_properties(${source} PROPERTIES
    COMPILE_DEFINITIONS
      "BITTENSOR_METAL_STATIC;PICO_BUILD_ID=\"${PICO_BUILD_ID}\";PICO_SOURCE_SHA256=\"${PICO_SOURCE_SHA256}\""
    COMPILE_OPTIONS "-Wall;-Wextra;-Wpedantic;-Wconversion;-Werror")
  target_link_options(${target} PRIVATE -Wl,-z,noexecstack)
  target_compile_definitions(${target} PRIVATE PICO_STACK_SIZE=65536)
  pico_set_linker_script(${target} "${CMAKE_CURRENT_BINARY_DIR}/pico_stack.ld")
  target_include_directories(${target} PRIVATE "${CMAKE_CURRENT_LIST_DIR}/../../include")
  target_link_libraries(${target} PRIVATE "${METAL_ARCHIVE}" pico_stdlib)
  pico_enable_stdio_uart(${target} 0)
  pico_enable_stdio_usb(${target} 1)
  pico_add_extra_outputs(${target})
endforeach()
if(DEFINED METAL_CT_ARCHIVE AND DEFINED METAL_CT_GLUE)
  target_sources(bittensor_metal_pico2_constant_time PRIVATE "${METAL_CT_GLUE}")
  set_source_files_properties("${METAL_CT_GLUE}" PROPERTIES
    COMPILE_OPTIONS "-Wall;-Wextra;-Wpedantic;-Wconversion;-Werror")
endif()
if(NOT DEFINED METAL_CT_ARCHIVE)
target_sources(bittensor_metal_pico2 PRIVATE "${BITTENSOR_METAL_C_FIXTURES}/c_fixtures.c")
target_include_directories(bittensor_metal_pico2 PRIVATE "${BITTENSOR_METAL_C_FIXTURES}")
set_property(SOURCE pico2.c APPEND PROPERTY COMPILE_DEFINITIONS
  "PICO_SDK_COMMIT=\"${PICO_SDK_COMMIT}\";PICO_TOOLCHAIN_ID=\"${CMAKE_C_COMPILER_ID}-${CMAKE_C_COMPILER_VERSION}\"")
target_link_libraries(bittensor_metal_pico2 PRIVATE hardware_clocks hardware_flash)
if(PICO_F0)
  target_compile_definitions(bittensor_metal_pico2 PRIVATE PICO_F0=1)
endif()

endif()
