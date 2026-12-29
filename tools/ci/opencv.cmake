# CC-11 / CC-193. CC-43 / CC-52. Native PiP tracking and JPEG scrub surfaces.
# From repository root: cmake -P tools/ci/opencv.cmake
cmake_minimum_required(VERSION 3.22)
get_filename_component(root "${CMAKE_CURRENT_LIST_DIR}/../.." ABSOLUTE)
if(DEFINED ENV{RUNNER_TEMP})
    set(cache "$ENV{RUNNER_TEMP}/ccpro-vision")
else()
    set(cache "${root}/.ci-cache/vision")
endif()
if(NOT DEFINED PROFILE)
    set(PROFILE preview)
endif()
if(NOT DEFINED JOBS)
    set(JOBS 3)
endif()
set(version 4.12.0)
set(source "${cache}/opencv-${version}")
set(archive "${cache}/opencv.tar.gz")
set(sha 44c106d5bb47efec04e531fd93008b3fcd1d27138985c5baf4eafac0e1ec9e9d)
set(native "${cache}/native")
file(MAKE_DIRECTORY "${cache}")
file(DOWNLOAD "https://codeload.github.com/opencv/opencv/tar.gz/refs/tags/${version}"
    "${archive}" EXPECTED_HASH SHA256=${sha} TLS_VERIFY ON)
if(NOT EXISTS "${source}/CMakeLists.txt")
    file(ARCHIVE_EXTRACT INPUT "${archive}" DESTINATION "${cache}")
endif()

set(jpeg liblibjpeg-turbo.a)
set(dispatch AVX2)
set(crt OFF)
if(CMAKE_HOST_WIN32)
    set(crt ON)
    set(suffix 4120)
    set(jpeg libjpeg-turbo.lib)
    if(NOT DEFINED ENV{LIBCLANG_PATH})
        set(ENV{LIBCLANG_PATH} "$ENV{ProgramFiles}/LLVM/bin")
    endif()
elseif(CMAKE_HOST_APPLE)
    set(dispatch "")
    set(frameworks ",framework=Accelerate,framework=CoreFoundation")
endif()
execute_process(COMMAND "${CMAKE_COMMAND}" -S "${source}" -B "${cache}/build"
    "-DCMAKE_INSTALL_PREFIX=${native}"
    "-DBUILD_WITH_STATIC_CRT=${crt}"
    "-DCPU_DISPATCH=${dispatch}"
    -DCMAKE_BUILD_TYPE=Release
    -DBUILD_LIST=core,imgproc,video,imgcodecs
    -DBUILD_SHARED_LIBS=OFF
    -DBUILD_opencv_apps=OFF
    -DBUILD_EXAMPLES=OFF
    -DBUILD_TESTS=OFF
    -DBUILD_PERF_TESTS=OFF
    -DBUILD_JAVA=OFF
    -DBUILD_opencv_python_bindings_generator=OFF
    -DOPENCV_PYTHON_SKIP_DETECTION=ON
    -DBUILD_ZLIB=ON
    -DWITH_IPP=OFF
    -DWITH_ITT=OFF
    -DWITH_OPENCL=OFF
    -DWITH_LAPACK=OFF
    -DWITH_EIGEN=OFF
    -DWITH_PROTOBUF=OFF
    -DWITH_FFMPEG=OFF
    -DWITH_GSTREAMER=OFF
    -DWITH_GTK=OFF
    -DWITH_V4L=OFF
    -DWITH_OPENEXR=OFF
    -DWITH_ADE=OFF
    -DWITH_JPEG=ON
    -DBUILD_JPEG=ON
    -DWITH_JASPER=OFF
    -DWITH_GDAL=OFF
    -DWITH_GDCM=OFF
    -DWITH_PNG=OFF
    -DWITH_TIFF=OFF
    -DWITH_WEBP=OFF
    -DWITH_OPENJPEG=OFF
    -DWITH_AVIF=OFF
    -DWITH_CAROTENE=OFF
    -DWITH_KLEIDICV=OFF
    -DWITH_ACCELERATE=OFF
    -DOPENCV_LIB_INSTALL_PATH=lib
    -DOPENCV_3P_LIB_INSTALL_PATH=lib
    -DOPENCV_INCLUDE_INSTALL_PATH=include
    -DOPENCV_SKIP_CMAKE_ROOT_CONFIG=ON
    COMMAND_ERROR_IS_FATAL ANY)
execute_process(COMMAND "${CMAKE_COMMAND}" --build "${cache}/build" --config Release
    --parallel "${JOBS}" --target install COMMAND_ERROR_IS_FATAL ANY)

set(ENV{OPENCV_LINK_PATHS} "${native}/lib")
set(ENV{OPENCV_INCLUDE_PATHS} "${native}/include")
set(ENV{OPENCV_LINK_LIBS}
    "static=opencv_video${suffix},static=opencv_imgcodecs${suffix},static=opencv_imgproc${suffix},static=opencv_core${suffix},static=${jpeg},static=zlib${frameworks}")
if(DEFINED TARGET_TRIPLE)
    set(target --target "${TARGET_TRIPLE}")
endif()
# CC-12. Jammy's PipeWire 0.3.48 lacks CPAL's pw_stream_get_time_n.
# Use ALSA playback on this baseline and retain native portal capture.
if(CMAKE_HOST_SYSTEM_NAME STREQUAL "Linux")
    file(STRINGS "/etc/os-release" jammy REGEX "^VERSION_ID=\"?22\\.04\"?$")
    if(jammy)
        set(playback --no-default-features)
    endif()
endif()
execute_process(COMMAND cargo build --locked --profile "${PROFILE}" --workspace ${playback}
    --features creator-capture/opencv-pip,creator-ui/opencv-scrub ${target}
    WORKING_DIRECTORY "${root}/prod" COMMAND_ERROR_IS_FATAL ANY)
