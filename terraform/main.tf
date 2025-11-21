terraform {
  required_version = ">= 1.0"

  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }
  }
}

provider "aws" {
  region = var.aws_region
}

# RDS PostgreSQL Instance
resource "aws_db_instance" "postgres" {
  count = var.enable_postgres ? 1 : 0

  identifier           = "${var.project_name}-postgres"
  engine              = "postgres"
  engine_version      = "15.4"
  instance_class      = var.postgres_instance_class
  allocated_storage   = var.postgres_allocated_storage
  storage_encrypted   = true

  db_name  = var.postgres_db_name
  username = var.postgres_username
  password = var.postgres_password

  vpc_security_group_ids = [aws_security_group.db[0].id]
  db_subnet_group_name   = aws_db_subnet_group.db[0].name

  backup_retention_period = 7
  skip_final_snapshot    = var.skip_final_snapshot
  final_snapshot_identifier = "${var.project_name}-postgres-final-${formatdate("YYYY-MM-DD-hhmm", timestamp())}"

  tags = {
    Name        = "${var.project_name}-postgres"
    Environment = var.environment
    ManagedBy   = "Terraform"
  }
}

# RDS MySQL Instance
resource "aws_db_instance" "mysql" {
  count = var.enable_mysql ? 1 : 0

  identifier           = "${var.project_name}-mysql"
  engine              = "mysql"
  engine_version      = "8.0"
  instance_class      = var.mysql_instance_class
  allocated_storage   = var.mysql_allocated_storage
  storage_encrypted   = true

  db_name  = var.mysql_db_name
  username = var.mysql_username
  password = var.mysql_password

  vpc_security_group_ids = [aws_security_group.db[0].id]
  db_subnet_group_name   = aws_db_subnet_group.db[0].name

  backup_retention_period = 7
  skip_final_snapshot    = var.skip_final_snapshot
  final_snapshot_identifier = "${var.project_name}-mysql-final-${formatdate("YYYY-MM-DD-hhmm", timestamp())}"

  tags = {
    Name        = "${var.project_name}-mysql"
    Environment = var.environment
    ManagedBy   = "Terraform"
  }
}

# VPC for RDS
resource "aws_vpc" "main" {
  count = var.create_vpc ? 1 : 0

  cidr_block           = var.vpc_cidr
  enable_dns_hostnames = true
  enable_dns_support   = true

  tags = {
    Name        = "${var.project_name}-vpc"
    Environment = var.environment
  }
}

# Subnets
resource "aws_subnet" "private" {
  count = var.create_vpc ? 2 : 0

  vpc_id            = aws_vpc.main[0].id
  cidr_block        = cidrsubnet(var.vpc_cidr, 8, count.index)
  availability_zone = data.aws_availability_zones.available.names[count.index]

  tags = {
    Name        = "${var.project_name}-private-${count.index + 1}"
    Environment = var.environment
  }
}

# DB Subnet Group
resource "aws_db_subnet_group" "db" {
  count = var.create_vpc ? 1 : 0

  name       = "${var.project_name}-db-subnet-group"
  subnet_ids = aws_subnet.private[*].id

  tags = {
    Name        = "${var.project_name}-db-subnet-group"
    Environment = var.environment
  }
}

# Security Group for RDS
resource "aws_security_group" "db" {
  count = var.create_vpc ? 1 : 0

  name        = "${var.project_name}-db-sg"
  description = "Security group for RDS instances"
  vpc_id      = aws_vpc.main[0].id

  ingress {
    from_port   = 5432
    to_port     = 5432
    protocol    = "tcp"
    cidr_blocks = [var.vpc_cidr]
    description = "PostgreSQL access from VPC"
  }

  ingress {
    from_port   = 3306
    to_port     = 3306
    protocol    = "tcp"
    cidr_blocks = [var.vpc_cidr]
    description = "MySQL access from VPC"
  }

  egress {
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
    description = "Allow all outbound traffic"
  }

  tags = {
    Name        = "${var.project_name}-db-sg"
    Environment = var.environment
  }
}

# Data source for availability zones
data "aws_availability_zones" "available" {
  state = "available"
}
