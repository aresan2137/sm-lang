#!/bin/bash
set -e

g++ -std=c++23 -x c++-header assets/pch.h -o assets/pch.h.gch