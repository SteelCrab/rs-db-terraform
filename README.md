# rs-db-terraform

A Rust application for database management with Terraform infrastructure automation. This project combines Rust's performance and safety with Terraform's infrastructure-as-code capabilities to manage database deployments.

## Features

- **Multi-Database Support**: PostgreSQL, MySQL, and SQLite
- **Infrastructure as Code**: Terraform configurations for AWS RDS
- **Local Development**: Docker Compose for local database instances
- **CLI Tool**: Command-line interface for database operations
- **Health Checks**: Built-in database connectivity testing
- **Schema Management**: Automated schema initialization

## Project Structure

```
rs-db-terraform/
├── src/                    # Rust source code
│   ├── main.rs            # CLI entry point
│   ├── db.rs              # Database operations
│   └── config.rs          # Configuration management
├── terraform/             # Terraform configurations
│   ├── main.tf           # Main infrastructure definitions
│   ├── variables.tf      # Input variables
│   ├── outputs.tf        # Output values
│   └── terraform.tfvars.example  # Example configuration
├── scripts/              # Database initialization scripts
│   ├── init-postgres.sql
│   └── init-mysql.sql
├── docker-compose.yml    # Local development environment
├── Cargo.toml           # Rust dependencies
└── README.md            # This file
```

## Prerequisites

- **Rust** (1.70+): [Install Rust](https://rustup.rs/)
- **Docker** and **Docker Compose**: [Install Docker](https://docs.docker.com/get-docker/)
- **Terraform** (1.0+): [Install Terraform](https://www.terraform.io/downloads)
- **AWS CLI** (optional, for cloud deployment): [Install AWS CLI](https://aws.amazon.com/cli/)

## Quick Start

### 1. Clone and Setup

```bash
git clone <repository-url>
cd rs-db-terraform
cp .env.example .env
```

### 2. Start Local Databases

```bash
# Start PostgreSQL and MySQL with Docker Compose
docker-compose up -d

# Check status
docker-compose ps

# View logs
docker-compose logs -f
```

The following services will be available:
- **PostgreSQL**: `localhost:5432`
- **MySQL**: `localhost:3306`
- **Adminer** (Database UI): `http://localhost:8080`

### 3. Build and Run the Application

```bash
# Build the project
cargo build --release

# Run health check for PostgreSQL
cargo run -- health-check --db-type postgres

# Initialize schema
cargo run -- init-schema --db-type postgres

# List tables
cargo run -- list-tables --db-type postgres
```

## CLI Usage

The application provides several commands:

### Health Check

Test database connectivity:

```bash
# PostgreSQL
cargo run -- health-check --db-type postgres

# MySQL
cargo run -- health-check --db-type mysql

# SQLite
cargo run -- health-check --db-type sqlite
```

### Initialize Schema

Create database tables:

```bash
cargo run -- init-schema --db-type postgres
```

### List Tables

Display all tables in the database:

```bash
cargo run -- list-tables --db-type postgres
```

## Terraform Deployment

### AWS RDS Setup

1. **Configure Variables**

```bash
cd terraform
cp terraform.tfvars.example terraform.tfvars
# Edit terraform.tfvars with your configuration
```

2. **Initialize Terraform**

```bash
terraform init
```

3. **Plan Deployment**

```bash
terraform plan
```

4. **Apply Configuration**

```bash
terraform apply
```

5. **Get Outputs**

```bash
terraform output
```

### Terraform Configuration

Key variables in `terraform.tfvars`:

```hcl
project_name = "rs-db-terraform"
environment  = "dev"
aws_region   = "us-east-1"

# Enable/disable databases
enable_postgres = true
enable_mysql    = false

# PostgreSQL configuration
postgres_instance_class    = "db.t3.micro"
postgres_allocated_storage = 20
postgres_username         = "postgres"
postgres_password         = "secure-password-here"
```

## Environment Variables

Create a `.env` file based on `.env.example`:

```env
# Database URLs
POSTGRES_URL=postgresql://postgres:postgres@localhost:5432/testdb
MYSQL_URL=mysql://root:root@localhost:3306/testdb
SQLITE_URL=sqlite://data/test.db

# AWS Configuration
AWS_REGION=us-east-1
AWS_ACCESS_KEY_ID=your-access-key
AWS_SECRET_ACCESS_KEY=your-secret-key

# Logging
RUST_LOG=info
```

## Development

### Running Tests

```bash
cargo test
```

### Code Formatting

```bash
cargo fmt
```

### Linting

```bash
cargo clippy
```

### Watch Mode

```bash
cargo install cargo-watch
cargo watch -x run
```

## Docker Commands

### Manage Containers

```bash
# Start services
docker-compose up -d

# Stop services
docker-compose down

# Stop and remove volumes
docker-compose down -v

# Restart a service
docker-compose restart postgres

# View logs
docker-compose logs -f postgres
```

### Database Access

Connect to databases directly:

```bash
# PostgreSQL
docker-compose exec postgres psql -U postgres -d testdb

# MySQL
docker-compose exec mysql mysql -u root -proot testdb
```

## Architecture

### Rust Application

- **main.rs**: CLI argument parsing and command routing
- **db.rs**: Database connection and operations (health checks, schema init, queries)
- **config.rs**: Environment-based configuration management

### Terraform Infrastructure

- **VPC**: Isolated network environment
- **Subnets**: Multi-AZ setup for high availability
- **Security Groups**: Controlled database access
- **RDS Instances**: Managed PostgreSQL/MySQL databases
- **Outputs**: Connection endpoints and configuration

## Security Best Practices

1. **Never commit sensitive data**:
   - Use `.env` for local secrets (already in `.gitignore`)
   - Use AWS Secrets Manager for production
   - Keep `terraform.tfvars` out of version control

2. **Database passwords**:
   - Use strong, randomly generated passwords
   - Rotate credentials regularly
   - Consider AWS RDS IAM authentication

3. **Network security**:
   - Restrict security group ingress rules
   - Use VPC peering or VPN for access
   - Enable SSL/TLS for database connections

## Troubleshooting

### Connection Issues

```bash
# Check if containers are running
docker-compose ps

# Test network connectivity
docker-compose exec postgres pg_isready -U postgres

# Check application logs
RUST_LOG=debug cargo run -- health-check --db-type postgres
```

### Terraform Issues

```bash
# Refresh state
terraform refresh

# Validate configuration
terraform validate

# Format configuration
terraform fmt

# Show current state
terraform show
```

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Resources

- [Rust Documentation](https://doc.rust-lang.org/)
- [SQLx Documentation](https://github.com/launchbadge/sqlx)
- [Terraform AWS Provider](https://registry.terraform.io/providers/hashicorp/aws/latest/docs)
- [PostgreSQL Documentation](https://www.postgresql.org/docs/)
- [MySQL Documentation](https://dev.mysql.com/doc/)

## Roadmap

- [ ] Add migration support with SQLx migrations
- [ ] Implement connection pooling
- [ ] Add monitoring and metrics
- [ ] Support for additional databases (MongoDB, Redis)
- [ ] CI/CD pipeline integration
- [ ] Kubernetes deployment configurations
- [ ] Backup and restore functionality
- [ ] Performance benchmarking tools
