.PHONY: build
format:
	cargo fmt --all

.PHONY: docs.install
docs.install:
	pnpm --dir docs install

.PHONY: docs.dev
docs.dev:
	pnpm --dir docs dev --host

.PHONY: docs.build
docs.build:
	pnpm --dir docs build

.PHONY: docs.preview
docs.preview: docs.build
	pnpm --dir docs preview --host

.PHONY: lints
lints:
	cargo clippy --workspace --all-targets --all-features -- -D warnings

# build for kafka
.PHONY: build.kafka
build.kafka:
	docker compose down -v
	docker compose up -d --build init-kafka --wait

# For tests that need postgres
.PHONY: build.sql
build.sql:
	docker compose down -v
	docker compose up --build postgres --wait

.PHONY: test.sql
test.sql:
	cargo test -p vantor-sql test_postgres --all-features -- --nocapture --test-threads=1

.PHONY: test.server
test.server:
	cargo test -p vantor-server --all-features -- --nocapture --test-threads=1 --skip test_storage_integration_cloud

.PHONY: test.server.archive.agent
test.server.archive.agent:
	cargo test -p vantor-server test_data_archive_agent --all-features -- --nocapture --test-threads=1


.PHONY: test.server.cloud
test.server.cloud: build.all_backends
	cargo test -p vantor-server test_storage_integration_cloud --all-features -- --nocapture --test-threads=1

.PHONY: test.drift.executor
test.drift.executor:
	cargo test -p vantor-drift test_drift_executor --all-features -- --nocapture --test-threads=1

.PHONY: test.needs_sql
test.needs_sql: test.sql test.server test.evaluate test.drift.executor

#### Unit tests
.PHONY: test.types
test.types:
	cargo test -p vantor-types --all-features -- --nocapture --test-threads=1

#### agent profile tests
.PHONY: test.agent
test.agent:
	cargo test -p vantor-types test_agent --all-features -- --nocapture --test-threads=1

.PHONY: test.dispatch
test.dispatch:
	cargo test -p vantor-dispatch -- --nocapture --test-threads=1

.PHONY: test.drift
test.drift:
	cargo test -p vantor-drift --all-features -- --nocapture --test-threads=1 --skip test_drift_executor

.PHONY: test.profile
test.profile:
	cargo test -p vantor-profile -- --nocapture --test-threads=1

.PHONY: test.unit
test.unit: test.types test.dispatch test.drift test.profile

.PHONY: test.kafka_events
test.kafka_events:
	cargo run --example kafka_integration --all-features -- --nocapture

.PHONY: test.redis_events
test.redis_events:
	cargo run --example redis_integration --all-features -- --nocapture

.PHONY: test.rabbitmq_events
test.rabbitmq_events:
	cargo run --example rabbitmq_integration --all-features -- --nocapture

.PHONY: test.events
test.events: test.kafka_events test.rabbitmq_events

test.evaluate: test.evaluate
	cargo test -p vantor-evaluate -- --nocapture --test-threads=1

.PHONY: test.dataframe
test.dataframe:
	cargo test -p vantor-dataframe -- --nocapture --test-threads=1

.PHONY: test.dataframe.cloud.gcs
test.dataframe.cloud.gcs:
	cargo test -p vantor-dataframe test_trace_service_gcs_integration \
	  --all-features -- --nocapture --test-threads=1

.PHONY: test.dataframe.cloud.s3
test.dataframe.cloud.s3:
	cargo test -p vantor-dataframe test_trace_service_s3_integration \
	  --all-features -- --nocapture --test-threads=1

.PHONY: test.dataframe.cloud.azure
test.dataframe.cloud.azure:
	cargo test -p vantor-dataframe test_trace_service_azure_integration \
	  --all-features -- --nocapture --test-threads=1

.PHONY: bench.core
bench.core:
	VANTOR_BENCH_TIER=0 cargo bench -p vantor-dataframe \
		--bench trace_service_benchmark -- "$$(cargo run -q -p vantor-dataframe --bin bench_tier_filter -- --tier 0 --bench trace_service_benchmark)"
	VANTOR_BENCH_TIER=0 cargo bench -p vantor-dataframe \
		--bench hot_path_bench -- "$$(cargo run -q -p vantor-dataframe --bin bench_tier_filter -- --tier 0 --bench hot_path_bench)"
	VANTOR_BENCH_TIER=0 cargo bench -p vantor-dataframe \
		--bench dataset_benchmark -- "$$(cargo run -q -p vantor-dataframe --bin bench_tier_filter -- --tier 0 --bench dataset_benchmark)"
	cargo run -q -p vantor-dataframe --bin bench_compare -- --tier 0

.PHONY: bench.extended
bench.extended:
	VANTOR_BENCH_TIER=1 cargo bench -p vantor-dataframe
	cargo run -q -p vantor-dataframe --bin bench_compare -- --tier 1

.PHONY: bench.certification
bench.certification:
	VANTOR_BENCH_TIER=2 VANTOR_BENCH_STORAGE_PROFILE=$${VANTOR_BENCH_STORAGE_PROFILE:-P2_object_warm} \
		cargo bench -p vantor-dataframe --bench stress_test --bench trace_service_benchmark
	cargo run -q -p vantor-dataframe --bin bench_compare -- --tier 2


.PHONY: test
test: build.all_backends test.needs_sql test.unit build.shutdown

###### Server tests
.PHONY: build.all_backends
build.all_backends:
	docker compose down -v
	docker compose up --build server-backends --wait

.PHONE: start.server
start.server: stop.server build.all_backends
	export KAFKA_BROKERS=localhost:9092 && \
	export RABBITMQ_ADDR=amqp://guest:guest@127.0.0.1:5672/%2f && \
	export REDIS_ADDR=redis://127.0.0.1:6379 && \
	cargo build -p vantor-server --all-features && \
	./target/debug/vantor-server &

.PHONY: build.shutdown_backends
build.shutdown:
	docker compose down -v

.PHONY: start.server.http
start.server.http: stop.server build.all_backends
	export KAFKA_BROKERS=localhost:9092 && \
	export RABBITMQ_ADDR=amqp://guest:guest@127.0.0.1:5672/%2f && \
	export REDIS_ADDR=redis://127.0.0.1:6379 && \
	cargo build -p vantor-server --all-features && \
	./target/debug/vantor-server --mode http &

.PHONY: start.server.grpc
start.server.grpc: stop.server build.all_backends
	export KAFKA_BROKERS=localhost:9092 && \
	export RABBITMQ_ADDR=amqp://guest:guest@127.0.0.1:5672/%2f && \
	export REDIS_ADDR=redis://127.0.0.1:6379 && \
	cargo build -p vantor-server --all-features && \
	./target/debug/vantor-server --mode grpc &

.PHONE: stop.server
stop.server:
	-lsof -ti:8000 | xargs kill -9 2>/dev/null || true
	-lsof -ti:50051 | xargs kill -9 2>/dev/null || true

.PHONY: changelog
prepend.changelog:
	# get version from Cargo.toml
	@VERSION=$(shell grep '^version =' Cargo.toml | cut -d '"' -f 2) && \
	git cliff --unreleased --tag $$VERSION --prepend CHANGELOG.md
