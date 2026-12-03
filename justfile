set dotenv-load

export CARGO_MSG_LIMIT := '1'

default:
	just --list

alias f := fmt
alias r := run
alias t := test

all: build test clippy fmt-check

[group: 'dev']
build:
  cargo build --workspace

[group: 'check']
check:
  cargo check --workspace

[group: 'check']
ci: test clippy forbid generate-check
  cargo fmt --all -- --check

[group: 'check']
clippy:
  cargo clippy --workspace --all-targets

[group: 'format']
fmt:
  cargo fmt --all

[group: 'format']
fmt-check:
  cargo fmt --all -- --check

[group: 'check']
forbid:
  ./bin/forbid

[group: 'dev']
generate:
  cargo run --package generate

[group: 'check']
generate-check: generate
  git diff --exit-code -- www/public/covers www/src/generated

[group: 'dev']
run *args:
  cargo run {{ args }}

[group: 'test']
test:
  cargo test --workspace --all-targets

[group: 'dev']
watch +COMMAND='test':
  cargo watch --clear --exec "{{ COMMAND }}"

[group: 'web']
[working-directory: 'www']
web-build: web-install
  bun run build

[group: 'web']
[working-directory: 'www']
web-dev: web-install
  bun run dev

[group: 'web']
[working-directory: 'www']
web-e2e *args: web-build
  bunx playwright install chromium
  bun run e2e {{ args }}

[group: 'web']
[working-directory: 'www']
web-fmt:
  bun run format

[group: 'web']
[working-directory: 'www']
web-install:
  bun install
