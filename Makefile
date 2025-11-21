.PHONY: help build run test clean tf-init tf-plan tf-apply tf-destroy docker-db

help:
	@echo "Available commands:"
	@echo "  make build       - Build the Rust application"
	@echo "  make run         - Run the Rust application"
	@echo "  make test        - Run tests"
	@echo "  make clean       - Clean build artifacts"
	@echo "  make docker-db   - Start PostgreSQL in Docker"
	@echo "  make tf-init     - Initialize Terraform"
	@echo "  make tf-plan     - Show Terraform plan"
	@echo "  make tf-apply    - Apply Terraform changes"
	@echo "  make tf-destroy  - Destroy Terraform infrastructure"

build:
	cargo build --release

run:
	cargo run

test:
	cargo test

clean:
	cargo clean

docker-db:
	docker run --name postgres-rds \
		-e POSTGRES_PASSWORD=postgres \
		-e POSTGRES_DB=rdsdb \
		-p 5432:5432 \
		-d postgres:15

docker-db-stop:
	docker stop postgres-rds || true
	docker rm postgres-rds || true

tf-init:
	cd terraform && terraform init

tf-plan:
	cd terraform && terraform plan

tf-apply:
	cd terraform && terraform apply

tf-destroy:
	cd terraform && terraform destroy

tf-output:
	cd terraform && terraform output
