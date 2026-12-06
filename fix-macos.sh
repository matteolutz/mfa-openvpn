#!/bin/bash
#
# openvpn-connect fails to build its required C libs
# on my MacBook Air M1 because there are spaces in the path
# to Xcode. This fixes this issue, but not using Xcode `make`
# but rather `ninja` (installed via Homebrew)

export CC=/usr/bin/clang CXX=/usr/bin/clang++
export CMAKE_GENERATOR=Ninja
