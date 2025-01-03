.PHONY: build
format:
	cargo fmt --all

.PHONY: lints
lints:
	cargo clippy --workspace --all-targets -- -D warnings


.PHONY: build.sql
build.sql:
	docker-compose down
	docker-compose up -d --build postgres

.PHONY: test.sql
test.sql:
	cargo test -p vantor-sql test_postgres -- --nocapture --test-threads=1

.PHONY: test.types
test.types:
	cargo test -p vantor-types -- --nocapture --test-threads=1

.PHONY: test.dispatch
test.dispatch:
	cargo test -p vantor-dispatch -- --nocapture --test-threads=1

.PHONY: test.drift
test.drift:
	cargo test -p vantor-drift --all-features -- --nocapture --test-threads=1

.PHONY: test.drift.executor
test.drift.executor:
	cargo test -p vantor-drift test_drift_executor --all-features -- --nocapture --test-threads=1


.PHONY: test.profile
test.profile:
	cargo test -p vantor-profile -- --nocapture --test-threads=1

.PHONY: build.sql_kafka
build.sql_kafka:
	docker-compose down
	docker-compose up --build postgres-kafka

.PHONY: test.server
test.server:
	cargo test -p vantor-server --all-features -- --nocapture --test-threads=1

.PHONY: run.server
run.server:
	cargo run -p vantor-server --all-features
