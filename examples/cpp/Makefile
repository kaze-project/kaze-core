CXX      ?= g++
CXXFLAGS ?= -std=c++20 -O2 -Wall -Wextra -Wpedantic
LDFLAGS  ?= -ldl

.PHONY: all test clean

all: kaze-run

kaze-run: run.cpp executor.hpp manifest.hpp cuda_api.hpp json.hpp
	$(CXX) $(CXXFLAGS) -o $@ run.cpp $(LDFLAGS)

test_manifest: test_manifest.cpp executor.hpp manifest.hpp cuda_api.hpp json.hpp
	$(CXX) $(CXXFLAGS) -o $@ test_manifest.cpp $(LDFLAGS)

test: test_manifest kaze-run
	./test_manifest

clean:
	rm -f kaze-run test_manifest
