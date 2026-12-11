cmake_minimum_required(VERSION 3.16)
project(spiderbob_kinematics NONE)

find_package(ament_cmake REQUIRED)

set(CARGO_TARGET_DIR ${CMAKE_CURRENT_BINARY_DIR}/cargo)

add_custom_target(cargo_build ALL
  COMMAND ${CMAKE_COMMAND} -E env CARGO_TARGET_DIR=${CARGO_TARGET_DIR} cargo build --release
  WORKING_DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR}
  USES_TERMINAL
)

install(PROGRAMS ${CARGO_TARGET_DIR}/release/gait_node DESTINATION lib/${PROJECT_NAME})
install(DIRECTORY launch DESTINATION share/${PROJECT_NAME})

ament_package()
