cmake_minimum_required(VERSION 3.16)
project(bittensor_metal_c_qemu C ASM)

if(NOT CMAKE_C_COMPILER_ID STREQUAL "GNU")
  message(FATAL_ERROR "The independent Cortex-M33 C gate requires GNU Arm C")
endif()
if(NOT BITTENSOR_METAL_FLOAT_ABI MATCHES "^(soft|hard)$")
  message(FATAL_ERROR "BITTENSOR_METAL_FLOAT_ABI must be soft or hard")
endif()

get_filename_component(BITTENSOR_METAL_C_FIXTURES "${BITTENSOR_METAL_C_FIXTURES}"
  ABSOLUTE BASE_DIR "${CMAKE_CURRENT_LIST_DIR}/../../..")
find_package(BittensorMetal ${BITTENSOR_METAL_REQUIRED_VERSION} REQUIRED)
include(../../conformance/cmake/c_api_kat.cmake)
add_executable(c_api_kat ${BITTENSOR_METAL_C_KAT_SOURCES} start.S)
target_include_directories(c_api_kat PRIVATE
  ${BITTENSOR_METAL_C_FIXTURES})
target_compile_options(c_api_kat PRIVATE
  -mcpu=cortex-m33 -mthumb -mfpu=fpv5-sp-d16
  -mfloat-abi=${BITTENSOR_METAL_FLOAT_ABI}
  -O2 -ffunction-sections -fdata-sections
  -Wall -Wextra -Wpedantic -Wconversion -Wcast-qual -Werror)
target_link_options(c_api_kat PRIVATE
  -mcpu=cortex-m33 -mthumb -mfpu=fpv5-sp-d16
  -mfloat-abi=${BITTENSOR_METAL_FLOAT_ABI}
  -nostartfiles --specs=rdimon.specs
  -T${CMAKE_CURRENT_LIST_DIR}/mps2-an505.ld
  -Wl,--gc-sections -Wl,-z,noexecstack -Wl,-Map,c_api_kat.map)
set_property(TARGET c_api_kat APPEND PROPERTY LINK_DEPENDS
  ${CMAKE_CURRENT_LIST_DIR}/mps2-an505.ld)
target_link_libraries(c_api_kat PRIVATE BittensorMetal::metal)

enable_testing()
add_test(NAME c_api_kat_${BITTENSOR_METAL_FLOAT_ABI}
  COMMAND ${BITTENSOR_METAL_QEMU}
    -M mps2-an505 -nographic -no-reboot
    -semihosting-config enable=on,target=native
    -kernel $<TARGET_FILE:c_api_kat>)
set_tests_properties(c_api_kat_${BITTENSOR_METAL_FLOAT_ABI} PROPERTIES
  TIMEOUT 300)
