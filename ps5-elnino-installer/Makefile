HOST_CC ?= cc
HOST_CFLAGS := -std=c11 -Wall -Wextra -Werror -O2 -pthread -DPSPF_ELNINO_HOST_TEST -Isrc

SRCS := src/installer_core.c
TARGET := PSPackForge-ElNino-Installer.elf
HOST_BIN := pspackforge-elnino-installer-host

.PHONY: all host test clean

all: $(TARGET)

$(TARGET): src/main.c $(SRCS)
ifndef PS5_PAYLOAD_SDK
	$(error PS5_PAYLOAD_SDK is not set. Download ps5-payload-sdk.zip from https://github.com/ps5-payload-dev/sdk/releases/latest and set PS5_PAYLOAD_SDK=/opt/ps5-payload-sdk)
endif
	$(PS5_PAYLOAD_SDK)/bin/prospero-clang -std=c11 -Wall -Wextra -O2 -pthread -Isrc \
		src/main.c $(SRCS) \
		-lSceAppInstUtil -lSceSystemService -lSceUserService -lSceSysmodule \
		-o $(TARGET)

host: $(HOST_BIN)

$(HOST_BIN): src/main.c $(SRCS)
	$(HOST_CC) $(HOST_CFLAGS) src/main.c $(SRCS) -o $(HOST_BIN)

test:
	$(HOST_CC) $(HOST_CFLAGS) tests/host_test.c $(SRCS) -o host_test
	./host_test

clean:
	rm -f $(TARGET) $(HOST_BIN) host_test
