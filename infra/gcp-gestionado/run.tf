locals {
  app_images = {
    edge         = "${local.registry}/edge:${var.image_tag}"
    front        = "${local.registry}/front:${var.image_tag}"
    api          = "${local.registry}/api:${var.image_tag}"
    oauth2_proxy = "${local.registry}/oauth2-proxy:${var.oauth2_proxy_tag}"
    alloy        = "${local.registry}/alloy:${var.alloy_tag}"
    worker       = "${local.registry}/worker:${coalesce(var.worker_image_tag, var.image_tag)}"
  }

  alloy_env = [
    { name = "GRAFANA_OTLP_ENDPOINT", value = var.grafana_otlp_endpoint },
    { name = "GRAFANA_INSTANCE_ID", value = var.grafana_instance_id },
    { name = "L2M_ENVIRONMENT", value = var.environment },
  ]

  secret_ref = {
    for k in local.secret_keys : k => google_secret_manager_secret.this[k].secret_id
  }
}

resource "google_cloud_run_v2_service" "app" {
  name                = "${local.name}-app"
  location            = var.region
  ingress             = "INGRESS_TRAFFIC_INTERNAL_LOAD_BALANCER"
  deletion_protection = var.deletion_protection

  template {
    service_account                  = google_service_account.app.email
    execution_environment            = "EXECUTION_ENVIRONMENT_GEN2"
    max_instance_request_concurrency = 80
    timeout                          = "60s"

    scaling {
      min_instance_count = var.app_min_instances
      max_instance_count = var.app_max_instances
    }

    vpc_access {
      egress = "PRIVATE_RANGES_ONLY"

      network_interfaces {
        network    = google_compute_network.main.id
        subnetwork = google_compute_subnetwork.run.id
        tags       = [local.run_tag]
      }
    }

    containers {
      name       = "edge"
      image      = local.app_images.edge
      depends_on = ["oauth2-proxy", "front", "api"]

      ports {
        container_port = 8000
      }

      env {
        name  = "OAUTH2_PROXY_UPSTREAM"
        value = "127.0.0.1:4180"
      }

      resources {
        cpu_idle = false
        limits = {
          cpu    = "0.1"
          memory = "128Mi"
        }
      }

      startup_probe {
        tcp_socket {
          port = 8000
        }
        period_seconds    = 2
        failure_threshold = 15
      }
    }

    containers {
      name  = "oauth2-proxy"
      image = local.app_images.oauth2_proxy
      args = [
        "--http-address=127.0.0.1:4180",
        "--provider=google",
        "--upstream=static://202",
        "--email-domain=*",
        "--reverse-proxy=true",
        "--trusted-proxy-ip=127.0.0.1",
        "--redirect-url=https://${var.domain}/oauth2/callback",
        "--whitelist-domain=${var.domain}",
        "--set-xauthrequest=true",
        "--set-authorization-header=true",
        "--cookie-secure=true",
        "--cookie-httponly=true",
        "--cookie-samesite=lax",
        "--cookie-expire=8h",
        "--cookie-refresh=45m",
        "--cookie-name=_l2m_auth",
        "--pass-access-token=false",
        "--silence-ping-logging=true",
        "--real-client-ip-header=X-Real-IP",
        "--skip-provider-button=true",
        "--approval-prompt=force",
      ]

      env {
        name  = "OAUTH2_PROXY_CLIENT_ID"
        value = var.google_oauth_client_id
      }

      env {
        name = "OAUTH2_PROXY_CLIENT_SECRET"
        value_source {
          secret_key_ref {
            secret  = local.secret_ref["oauth_client_secret"]
            version = "latest"
          }
        }
      }

      env {
        name = "OAUTH2_PROXY_COOKIE_SECRET"
        value_source {
          secret_key_ref {
            secret  = local.secret_ref["cookie_secret"]
            version = "latest"
          }
        }
      }

      resources {
        cpu_idle = false
        limits = {
          cpu    = "0.1"
          memory = "128Mi"
        }
      }
    }

    containers {
      name  = "front"
      image = local.app_images.front

      resources {
        cpu_idle = false
        limits = {
          cpu    = "0.1"
          memory = "128Mi"
        }
      }
    }

    containers {
      name  = "api"
      image = local.app_images.api

      env {
        name  = "QUARKUS_HTTP_PORT"
        value = "8081"
      }

      env {
        name  = "DB_URL"
        value = local.db_jdbc_url
      }

      env {
        name  = "DB_USER"
        value = google_sql_user.app.name
      }

      env {
        name = "DB_PASSWORD"
        value_source {
          secret_key_ref {
            secret  = local.secret_ref["db_password"]
            version = "latest"
          }
        }
      }

      env {
        name  = "VALKEY_URL"
        value = local.valkey_url
      }

      env {
        name  = "OTEL_EXPORTER_OTLP_ENDPOINT"
        value = "http://127.0.0.1:4318"
      }

      env {
        name  = "OTEL_SERVICE_NAME"
        value = "l2m-api"
      }

      env {
        name  = "L2M_LOGS_OTLP"
        value = "true"
      }

      env {
        name  = "CORS_ORIGINS"
        value = "https://${var.domain}"
      }

      env {
        name  = "HTTP_PROXY_FORWARDING"
        value = "true"
      }

      env {
        name  = "HTTP_TRUSTED_PROXIES"
        value = "127.0.0.1"
      }

      env {
        name  = "MIGRADOR_AUTH_REQUIRED"
        value = "true"
      }

      env {
        name  = "MIGRADOR_ID_TOKEN_ENABLED"
        value = "true"
      }

      env {
        name  = "MIGRADOR_ID_TOKEN_AUDIENCE"
        value = var.google_oauth_client_id
      }

      env {
        name  = "ADMIN_EMAILS"
        value = var.admin_emails
      }

      env {
        name = "AUDIT_HASH_KEY"
        value_source {
          secret_key_ref {
            secret  = local.secret_ref["audit_hash_key"]
            version = "latest"
          }
        }
      }

      env {
        name = "MAILTRAP_API_TOKEN"
        value_source {
          secret_key_ref {
            secret  = local.secret_ref["mailtrap_api_token"]
            version = "latest"
          }
        }
      }

      env {
        name  = "MAIL_ENABLED"
        value = var.mailtrap_api_token != "" ? "true" : "false"
      }

      env {
        name  = "DOMAIN"
        value = var.domain
      }

      env {
        name  = "APP_ENV"
        value = var.environment
      }

      env {
        name  = "QUARKUS_FLYWAY_IGNORE_MIGRATION_PATTERNS"
        value = "*:future"
      }

      env {
        name  = "JAVA_TOOL_OPTIONS"
        value = "-XX:MaxRAMPercentage=70"
      }

      resources {
        cpu_idle          = false
        startup_cpu_boost = true
        limits = {
          cpu    = "1"
          memory = "1280Mi"
        }
      }

      startup_probe {
        http_get {
          path = "/q/health/ready"
          port = 8081
        }
        period_seconds    = 5
        failure_threshold = 24
      }

      liveness_probe {
        http_get {
          path = "/q/health/live"
          port = 8081
        }
        period_seconds = 30
      }
    }

    containers {
      name  = "alloy"
      image = local.app_images.alloy
      args = [
        "run",
        "--server.http.listen-addr=127.0.0.1:12345",
        "--storage.path=/tmp/alloy",
        "--disable-reporting",
        "/etc/alloy/config.alloy",
      ]

      dynamic "env" {
        for_each = concat(local.alloy_env, [{ name = "L2M_API_METRICS", value = "127.0.0.1:8081" }])

        content {
          name  = env.value.name
          value = env.value.value
        }
      }

      volume_mounts {
        name       = "alloy-config"
        mount_path = "/etc/alloy"
      }

      env {
        name  = "ALLOY_MEMORY_LIMIT"
        value = "180MiB"
      }

      env {
        name = "GRAFANA_OTLP_TOKEN"
        value_source {
          secret_key_ref {
            secret  = local.secret_ref["grafana_otlp_token"]
            version = "latest"
          }
        }
      }

      resources {
        cpu_idle = false
        limits = {
          cpu    = "0.2"
          memory = "256Mi"
        }
      }
    }
    volumes {
      name = "alloy-config"

      secret {
        secret = local.secret_ref["alloy_config"]

        items {
          version = "latest"
          path    = "config.alloy"
        }
      }
    }
  }

  depends_on = [
    google_secret_manager_secret_version.this,
    google_secret_manager_secret_iam_member.app,
    google_artifact_registry_repository_iam_member.run_agent,
    google_sql_database.migrador,
    google_memorystore_instance.valkey,
  ]
}

resource "google_cloud_run_v2_worker_pool" "worker" {
  name                = "${local.name}-worker"
  location            = var.region
  deletion_protection = var.deletion_protection

  scaling {
    scaling_mode          = "MANUAL"
    manual_instance_count = var.worker_instances
  }

  template {
    service_account = google_service_account.worker.email

    vpc_access {
      egress = "PRIVATE_RANGES_ONLY"

      network_interfaces {
        network    = google_compute_network.main.id
        subnetwork = google_compute_subnetwork.run.id
        tags       = [local.run_tag]
      }
    }

    containers {
      name  = "worker"
      image = local.app_images.worker

      env {
        name = "DATABASE_URL"
        value_source {
          secret_key_ref {
            secret  = local.secret_ref["worker_database"]
            version = "latest"
          }
        }
      }

      env {
        name  = "VALKEY_URL"
        value = local.valkey_url
      }

      env {
        name  = "OTEL_EXPORTER_OTLP_ENDPOINT"
        value = "http://127.0.0.1:4318"
      }

      env {
        name  = "OTEL_SERVICE_NAME"
        value = "l2m-worker"
      }

      env {
        name  = "L2M_LOGS_OTLP"
        value = "true"
      }

      env {
        name  = "WORKER_CONCURRENCY"
        value = tostring(var.worker_concurrency)
      }

      env {
        name  = "APP_ENV"
        value = var.environment
      }

      resources {
        limits = {
          cpu    = "0.5"
          memory = "1Gi"
        }
      }

      startup_probe {
        http_get {
          path = "/metrics"
          port = 9091
        }
        period_seconds    = 5
        failure_threshold = 12
      }

      liveness_probe {
        http_get {
          path = "/metrics"
          port = 9091
        }
        period_seconds = 30
      }
    }

    containers {
      name  = "alloy"
      image = local.app_images.alloy
      args = [
        "run",
        "--server.http.listen-addr=127.0.0.1:12345",
        "--storage.path=/tmp/alloy",
        "--disable-reporting",
        "/etc/alloy/config.alloy",
      ]

      dynamic "env" {
        for_each = concat(local.alloy_env, [{ name = "L2M_WORKER_METRICS", value = "127.0.0.1:9091" }])

        content {
          name  = env.value.name
          value = env.value.value
        }
      }

      volume_mounts {
        name       = "alloy-config"
        mount_path = "/etc/alloy"
      }

      env {
        name  = "ALLOY_MEMORY_LIMIT"
        value = "180MiB"
      }

      env {
        name = "GRAFANA_OTLP_TOKEN"
        value_source {
          secret_key_ref {
            secret  = local.secret_ref["grafana_otlp_token"]
            version = "latest"
          }
        }
      }

      resources {
        limits = {
          cpu    = "0.2"
          memory = "256Mi"
        }
      }
    }
    volumes {
      name = "alloy-config"

      secret {
        secret = local.secret_ref["alloy_config"]

        items {
          version = "latest"
          path    = "config.alloy"
        }
      }
    }
  }

  depends_on = [
    google_secret_manager_secret_version.this,
    google_secret_manager_secret_iam_member.worker,
    google_artifact_registry_repository_iam_member.run_agent,
    google_memorystore_instance.valkey,
  ]
}
