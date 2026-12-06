output "url" {
  value = "https://${aws_cloudfront_distribution.this.domain_name}"
}

output "ecr_api" {
  value = aws_ecr_repository.api.repository_url
}

output "ecr_worker" {
  value = aws_ecr_repository.worker.repository_url
}

output "front_bucket" {
  value = aws_s3_bucket.front.bucket
}

output "aurora_writer_endpoint" {
  value = aws_rds_cluster.aurora.endpoint
}

output "aurora_master_secret_arn" {
  value = local.aurora_secret_arn
}

output "valkey_url" {
  value = local.valkey_url
}

output "prometheus_workspace" {
  value = aws_prometheus_workspace.this.prometheus_endpoint
}

output "worker_database_url_secret" {
  value = aws_secretsmanager_secret.worker_database_url.name
}

output "waf_web_acl" {
  value = aws_wafv2_web_acl.edge.arn
}
