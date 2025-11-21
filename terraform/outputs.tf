output "postgres_endpoint" {
  description = "PostgreSQL instance endpoint"
  value       = var.enable_postgres ? aws_db_instance.postgres[0].endpoint : null
}

output "postgres_address" {
  description = "PostgreSQL instance address"
  value       = var.enable_postgres ? aws_db_instance.postgres[0].address : null
}

output "postgres_port" {
  description = "PostgreSQL instance port"
  value       = var.enable_postgres ? aws_db_instance.postgres[0].port : null
}

output "mysql_endpoint" {
  description = "MySQL instance endpoint"
  value       = var.enable_mysql ? aws_db_instance.mysql[0].endpoint : null
}

output "mysql_address" {
  description = "MySQL instance address"
  value       = var.enable_mysql ? aws_db_instance.mysql[0].address : null
}

output "mysql_port" {
  description = "MySQL instance port"
  value       = var.enable_mysql ? aws_db_instance.mysql[0].port : null
}

output "vpc_id" {
  description = "VPC ID"
  value       = var.create_vpc ? aws_vpc.main[0].id : null
}

output "db_security_group_id" {
  description = "Security group ID for database instances"
  value       = var.create_vpc ? aws_security_group.db[0].id : null
}
