variable "project_name" {
  description = "Name of the project"
  type        = string
  default     = "rs-db-terraform"
}

variable "environment" {
  description = "Environment name (dev, staging, prod)"
  type        = string
  default     = "dev"
}

variable "aws_region" {
  description = "AWS region"
  type        = string
  default     = "us-east-1"
}

# VPC Configuration
variable "create_vpc" {
  description = "Whether to create a new VPC"
  type        = bool
  default     = true
}

variable "vpc_cidr" {
  description = "CIDR block for VPC"
  type        = string
  default     = "10.0.0.0/16"
}

# PostgreSQL Configuration
variable "enable_postgres" {
  description = "Enable PostgreSQL RDS instance"
  type        = bool
  default     = true
}

variable "postgres_instance_class" {
  description = "Instance class for PostgreSQL"
  type        = string
  default     = "db.t3.micro"
}

variable "postgres_allocated_storage" {
  description = "Allocated storage for PostgreSQL (GB)"
  type        = number
  default     = 20
}

variable "postgres_db_name" {
  description = "Database name for PostgreSQL"
  type        = string
  default     = "testdb"
}

variable "postgres_username" {
  description = "Master username for PostgreSQL"
  type        = string
  default     = "postgres"
  sensitive   = true
}

variable "postgres_password" {
  description = "Master password for PostgreSQL"
  type        = string
  sensitive   = true
}

# MySQL Configuration
variable "enable_mysql" {
  description = "Enable MySQL RDS instance"
  type        = bool
  default     = false
}

variable "mysql_instance_class" {
  description = "Instance class for MySQL"
  type        = string
  default     = "db.t3.micro"
}

variable "mysql_allocated_storage" {
  description = "Allocated storage for MySQL (GB)"
  type        = number
  default     = 20
}

variable "mysql_db_name" {
  description = "Database name for MySQL"
  type        = string
  default     = "testdb"
}

variable "mysql_username" {
  description = "Master username for MySQL"
  type        = string
  default     = "root"
  sensitive   = true
}

variable "mysql_password" {
  description = "Master password for MySQL"
  type        = string
  sensitive   = true
}

# General Configuration
variable "skip_final_snapshot" {
  description = "Skip final snapshot when destroying"
  type        = bool
  default     = true
}
