resource "google_artifact_registry_repository" "images" {
  repository_id = local.name
  location      = var.region
  format        = "DOCKER"
  description   = "Imagenes de Legacy2Modern y sidecars, copiadas por digest tras verificar la firma con cosign"

  docker_config {
    immutable_tags = true
  }

  cleanup_policies {
    id     = "conservar-recientes"
    action = "KEEP"

    most_recent_versions {
      keep_count = 10
    }
  }

  cleanup_policies {
    id     = "borrar-antiguas"
    action = "DELETE"

    condition {
      older_than = "7776000s"
    }
  }

  depends_on = [google_project_service.apis]
}

resource "random_password" "db_app" {
  length  = 32
  special = false
}

resource "random_password" "db_worker" {
  length  = 32
  special = false
}

resource "random_password" "cookie_secret" {
  length  = 32
  special = false
}

resource "random_password" "audit_hash_key" {
  length  = 64
  special = false
}

resource "google_sql_database_instance" "main" {
  name                = "${local.name}-mysql"
  region              = var.region
  database_version    = "MYSQL_8_4"
  deletion_protection = var.db_deletion_protection

  settings {
    edition                     = "ENTERPRISE"
    tier                        = var.db_tier
    availability_type           = var.db_high_availability ? "REGIONAL" : "ZONAL"
    disk_type                   = "PD_SSD"
    disk_size                   = var.db_disk_gb
    disk_autoresize             = true
    deletion_protection_enabled = var.db_deletion_protection

    ip_configuration {
      ipv4_enabled       = false
      private_network    = google_compute_network.main.id
      ssl_mode           = "ENCRYPTED_ONLY"
      allocated_ip_range = google_compute_global_address.private_services.name
    }

    backup_configuration {
      enabled                        = true
      binary_log_enabled             = true
      start_time                     = "07:00"
      transaction_log_retention_days = min(var.db_backup_retained_days, 7)

      backup_retention_settings {
        retained_backups = var.db_backup_retained_days
        retention_unit   = "COUNT"
      }
    }

    maintenance_window {
      day          = 7
      hour         = 8
      update_track = "stable"
    }

    database_flags {
      name  = "skip_show_database"
      value = "on"
    }

    database_flags {
      name  = "character_set_server"
      value = "utf8mb4"
    }

    insights_config {
      query_insights_enabled = true
    }
  }

  depends_on = [google_service_networking_connection.private_services]
}

resource "google_sql_database" "migrador" {
  name      = "migrador"
  instance  = google_sql_database_instance.main.name
  charset   = "utf8mb4"
  collation = "utf8mb4_0900_ai_ci"
}

resource "google_sql_user" "app" {
  name     = "migrador"
  instance = google_sql_database_instance.main.name
  host     = "%"
  password = random_password.db_app.result
}

resource "google_sql_user" "worker" {
  name     = "migrador_worker"
  instance = google_sql_database_instance.main.name
  host     = "%"
  password = random_password.db_worker.result
}

resource "google_memorystore_instance" "valkey" {
  instance_id                 = "${local.name}-valkey"
  location                    = var.region
  shard_count                 = 1
  replica_count               = var.valkey_replica_count
  node_type                   = var.valkey_node_type
  mode                        = "CLUSTER_DISABLED"
  engine_version              = "VALKEY_9_0"
  authorization_mode          = "AUTH_DISABLED"
  transit_encryption_mode     = "TRANSIT_ENCRYPTION_DISABLED"
  deletion_protection_enabled = var.db_deletion_protection

  desired_auto_created_endpoints {
    network    = google_compute_network.main.id
    project_id = var.project_id
  }

  persistence_config {
    mode = "DISABLED"
  }

  zone_distribution_config {
    mode = "MULTI_ZONE"
  }

  depends_on = [google_network_connectivity_service_connection_policy.memorystore]
}

locals {
  registry = "${var.region}-docker.pkg.dev/${var.project_id}/${google_artifact_registry_repository.images.repository_id}"

  valkey_address = google_memorystore_instance.valkey.endpoints[0].connections[0].psc_auto_connection[0].ip_address
  valkey_url     = "redis://${local.valkey_address}:6379"
  db_host        = google_sql_database_instance.main.private_ip_address
  db_jdbc_url    = "jdbc:mysql://${local.db_host}:3306/migrador?sslMode=REQUIRED"
  db_worker_url  = "mysql://migrador_worker:${random_password.db_worker.result}@${local.db_host}:3306/migrador?ssl-mode=REQUIRED"

  secrets = {
    db_password         = random_password.db_app.result
    worker_database     = local.db_worker_url
    oauth_client_secret = var.google_oauth_client_secret
    cookie_secret       = random_password.cookie_secret.result
    audit_hash_key      = random_password.audit_hash_key.result
    mailtrap_api_token  = var.mailtrap_api_token != "" ? var.mailtrap_api_token : "sin-token"
    grafana_otlp_token  = var.grafana_otlp_token
    alloy_config        = file("${path.module}/../../observability/cloud/alloy/config.alloy")
  }

  secret_keys        = ["db_password", "worker_database", "oauth_client_secret", "cookie_secret", "audit_hash_key", "mailtrap_api_token", "grafana_otlp_token", "alloy_config"]
  worker_secret_keys = ["worker_database", "grafana_otlp_token", "alloy_config"]
  app_secret_keys    = [for k in local.secret_keys : k if k != "worker_database"]
}

resource "google_secret_manager_secret" "this" {
  for_each = toset(local.secret_keys)

  secret_id = "${local.name}-${replace(each.key, "_", "-")}"

  replication {
    auto {}
  }

  depends_on = [google_project_service.apis]
}

resource "google_secret_manager_secret_version" "this" {
  for_each = toset(local.secret_keys)

  secret      = google_secret_manager_secret.this[each.key].id
  secret_data = local.secrets[each.key]
}

locals {
  app_secret_ids    = { for k in local.app_secret_keys : k => google_secret_manager_secret.this[k].id }
  worker_secret_ids = { for k in local.worker_secret_keys : k => google_secret_manager_secret.this[k].id }
}
