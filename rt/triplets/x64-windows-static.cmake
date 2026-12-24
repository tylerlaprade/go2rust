include("$ENV{VCPKG_ROOT}/triplets/x64-windows-static.cmake")
if(PORT STREQUAL "bdwgc")
    list(APPEND VCPKG_CMAKE_CONFIGURE_OPTIONS -Denable_large_config=ON)
endif()
