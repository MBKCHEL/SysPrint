BIN= sysprint
DEST= /usr/local/bin/$(BIN)
SUDO= $(shell command -v doas >/dev/null 2>&1 && echo doas || echo sudo)

BASH_COMP_DIR= /usr/share/bash-completion/completions
ZSH_COMP_DIR= /usr/share/zsh/site-functions
FISH_COMP_DIR= /usr/share/fish/vendor_completions.d

.PHONY: build install install-completions clean

build:
	cargo build --release

install: build install-completions
	$(SUDO) install -m 755 target/release/$(BIN) $(DEST)
	@echo "Installed to $(DEST)"

install-completions:
	$(SUDO) install -Dm644 completions/sysprint.bash $(BASH_COMP_DIR)/$(BIN)
	$(SUDO) install -Dm644 completions/_sysprint $(ZSH_COMP_DIR)/_$(BIN)
	$(SUDO) install -Dm644 completions/sysprint.fish $(FISH_COMP_DIR)/$(BIN).fish
	@echo "Installed shell completions"

clean:
	cargo clean
