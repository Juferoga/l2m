variable "region" {
  type    = string
  default = "us-east-1"
}

variable "project" {
  type    = string
  default = "migrador"
}

variable "environment" {
  type    = string
  default = "qa"
}

variable "vpc_id" {
  type = string
}

variable "private_subnet_ids" {
  type = list(string)
}

variable "private_route_table_ids" {
  type = list(string)
}

variable "alb_certificate_arn" {
  type = string
}

variable "api_origin_domain" {
  type = string
}

variable "api_egress_cidrs" {
  type    = list(string)
  default = []
}

variable "image_tag" {
  type     = string
  nullable = false

  validation {
    condition     = length(trimspace(var.image_tag)) > 0 && var.image_tag != "latest"
    error_message = "image_tag es obligatoria y no puede ser \"latest\": los repositorios de ECR son IMMUTABLE."
  }
}

variable "api_desired_count" {
  type    = number
  default = 2
}

variable "worker_min_count" {
  type    = number
  default = 1
}

variable "worker_max_count" {
  type    = number
  default = 10
}

variable "origin_verify_header" {
  type      = string
  sensitive = true
}

variable "worker_cpu" {
  type    = number
  default = 512
}

variable "worker_memory" {
  type    = number
  default = 1024
}

variable "worker_backlog_per_task" {
  type    = number
  default = 20
}

variable "waf_post_limit_per_5min" {
  type    = number
  default = 300
}

variable "worker_concurrency" {
  type    = number
  default = 2
}

variable "aurora_engine_version" {
  type    = string
  default = "8.0.mysql_aurora.3.08.2"
}

variable "aurora_instances" {
  type    = number
  default = 2
}

variable "aurora_min_acu" {
  type    = number
  default = 0.5
}

variable "aurora_max_acu" {
  type    = number
  default = 8
}

variable "valkey_major_version" {
  type    = string
  default = "8"
}

variable "valkey_max_storage_gb" {
  type    = number
  default = 5
}

variable "valkey_max_ecpu_per_second" {
  type    = number
  default = 20000
}

variable "alarm_topic_arn" {
  type    = string
  default = ""
}
