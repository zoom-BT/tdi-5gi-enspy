# Lot 03 : compilation et tests (a lancer depuis la racine du depot)
#   make -f lot03.mk         compile les tests
#   make -f lot03.mk test    compile et lance les tests
#   make -f lot03.mk clean   supprime les fichiers compiles
CC     ?= gcc
CFLAGS ?= -std=c99 -Wall -Wextra -Wpedantic -O2
BUILD   = build/lot03
INC     = -Isrc/timg/core -Isrc/timg/ch02_base -Isrc/timg/ch03_convolution
SRC     = src/timg/core/image.c src/timg/ch02_base/arithmetique.c \
          src/timg/ch03_convolution/ordre.c src/timg/ch03_convolution/bruit.c
HDR     = src/timg/core/image.h src/timg/ch02_base/arithmetique.h \
          src/timg/ch03_convolution/ordre.h src/timg/ch03_convolution/bruit.h
TESTS   = $(BUILD)/test_arithmetique $(BUILD)/test_ordre $(BUILD)/test_bruit

all: $(TESTS)

$(BUILD)/test_arithmetique: tests/ch02_base/test_arithmetique.c $(SRC) $(HDR)
$(BUILD)/test_ordre: tests/ch03_convolution/test_ordre.c $(SRC) $(HDR)
$(BUILD)/test_bruit: tests/ch03_convolution/test_bruit.c $(SRC) $(HDR)

# Le .gitignore cree dans le dossier evite de committer les binaires.
$(TESTS):
	@mkdir -p $(BUILD) && echo '*' > $(BUILD)/.gitignore
	$(CC) $(CFLAGS) $(INC) $(filter %.c,$^) -o $@ -lm

test: $(TESTS)
	@for t in $(TESTS); do echo "== $$t"; ./$$t || exit 1; done

clean:
	rm -rf $(BUILD)

.PHONY: all test clean
