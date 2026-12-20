CC      ?= gcc
CFLAGS  = -std=c99 -Wall -Wextra -pedantic -O2
LDLIBS  = -lm
BUILD   = build
SRC     = histogramme.c stats.c

all: $(BUILD)/test_histogramme $(BUILD)/demo

$(BUILD)/test_histogramme: $(SRC) histogramme.h test_histogramme.c | $(BUILD)
	$(CC) $(CFLAGS) $(SRC) test_histogramme.c -o $@ $(LDLIBS)

$(BUILD)/demo: $(SRC) histogramme.h demo.c | $(BUILD)
	$(CC) $(CFLAGS) $(SRC) demo.c -o $@ $(LDLIBS)

$(BUILD):
	mkdir -p $(BUILD)

test: $(BUILD)/test_histogramme
	./$(BUILD)/test_histogramme

demo: $(BUILD)/demo
	./$(BUILD)/demo $(IMAGE)

clean:
	rm -rf $(BUILD) sorties

.PHONY: all test demo clean
