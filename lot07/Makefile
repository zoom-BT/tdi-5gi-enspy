CC      ?= gcc
CFLAGS  = -std=c99 -Wall -Wextra -pedantic -O2
LDLIBS  = -lm
BUILD   = build

all: $(BUILD)/test_contours

$(BUILD)/test_contours: contours.c contours.h test_contours.c | $(BUILD)
	$(CC) $(CFLAGS) contours.c test_contours.c -o $@ $(LDLIBS)

$(BUILD):
	mkdir -p $(BUILD)

test: $(BUILD)/test_contours
	./$(BUILD)/test_contours

clean:
	rm -rf $(BUILD)

.PHONY: all test clean
