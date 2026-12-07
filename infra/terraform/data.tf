locals {
  name = "${var.project}-${var.environment}"
}

resource "aws_secretsmanager_secret" "worker_database_url" {
  name        = "${local.name}/worker-database-url"
  description = "mysql://migrador_worker:<password>@<writer>:3306/migrador para el usuario de aplicacion del worker"
}

resource "aws_ecr_repository" "api" {
  name                 = "${var.project}-api"
  image_tag_mutability = "IMMUTABLE"
  image_scanning_configuration {
    scan_on_push = true
  }
}

resource "aws_ecr_repository" "worker" {
  name                 = "${var.project}-worker"
  image_tag_mutability = "IMMUTABLE"
  image_scanning_configuration {
    scan_on_push = true
  }
}

resource "aws_security_group" "aurora" {
  name   = "${local.name}-aurora"
  vpc_id = var.vpc_id
  ingress {
    from_port       = 3306
    to_port         = 3306
    protocol        = "tcp"
    security_groups = [aws_security_group.api.id, aws_security_group.worker.id]
  }
}

resource "aws_security_group" "valkey" {
  name   = "${local.name}-valkey"
  vpc_id = var.vpc_id
  ingress {
    from_port       = 6379
    to_port         = 6379
    protocol        = "tcp"
    security_groups = [aws_security_group.api.id, aws_security_group.worker.id]
  }
}

resource "aws_db_subnet_group" "aurora" {
  name       = "${local.name}-aurora"
  subnet_ids = var.private_subnet_ids
}

resource "aws_rds_cluster" "aurora" {
  cluster_identifier              = "${local.name}-aurora"
  engine                          = "aurora-mysql"
  engine_mode                     = "provisioned"
  engine_version                  = var.aurora_engine_version
  database_name                   = "migrador"
  master_username                 = "migrador_admin"
  manage_master_user_password     = true
  db_subnet_group_name            = aws_db_subnet_group.aurora.name
  vpc_security_group_ids          = [aws_security_group.aurora.id]
  storage_encrypted               = true
  backup_retention_period         = 7
  preferred_backup_window         = "07:00-08:00"
  copy_tags_to_snapshot           = true
  deletion_protection             = var.environment != "qa"
  skip_final_snapshot             = var.environment == "qa"
  final_snapshot_identifier       = "${local.name}-aurora-final"
  enabled_cloudwatch_logs_exports = ["error", "slowquery"]
  serverlessv2_scaling_configuration {
    min_capacity = var.aurora_min_acu
    max_capacity = var.aurora_max_acu
  }
}

resource "aws_rds_cluster_instance" "aurora" {
  count                        = var.aurora_instances
  identifier                   = "${local.name}-aurora-${count.index}"
  cluster_identifier           = aws_rds_cluster.aurora.id
  engine                       = aws_rds_cluster.aurora.engine
  engine_version               = aws_rds_cluster.aurora.engine_version
  instance_class               = "db.serverless"
  db_subnet_group_name         = aws_db_subnet_group.aurora.name
  performance_insights_enabled = true
}

resource "aws_elasticache_serverless_cache" "valkey" {
  name                 = "${local.name}-valkey"
  engine               = "valkey"
  major_engine_version = var.valkey_major_version
  subnet_ids           = var.private_subnet_ids
  security_group_ids   = [aws_security_group.valkey.id]
  cache_usage_limits {
    data_storage {
      maximum = var.valkey_max_storage_gb
      unit    = "GB"
    }
    ecpu_per_second {
      maximum = var.valkey_max_ecpu_per_second
    }
  }
}

locals {
  aurora_secret_arn = aws_rds_cluster.aurora.master_user_secret[0].secret_arn
  valkey_url        = "rediss://${aws_elasticache_serverless_cache.valkey.endpoint[0].address}:${aws_elasticache_serverless_cache.valkey.endpoint[0].port}"
  jdbc_url          = "jdbc:mysql://${aws_rds_cluster.aurora.endpoint}:3306/migrador?sslMode=REQUIRED"
}
