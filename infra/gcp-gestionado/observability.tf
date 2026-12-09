resource "google_monitoring_notification_channel" "email" {
  count = var.alert_email == "" ? 0 : 1

  display_name = "${local.name} correo"
  type         = "email"

  labels = {
    email_address = var.alert_email
  }

  depends_on = [google_project_service.apis]
}

locals {
  channels = [for c in google_monitoring_notification_channel.email : c.id]

  alerts = var.alert_email == "" ? {} : {
    lb_5xx = {
      name      = "Balanceador con 5xx"
      filter    = "metric.type=\"loadbalancing.googleapis.com/https/request_count\" AND resource.type=\"https_lb_rule\" AND metric.labels.response_code_class=500"
      period    = "300s"
      aligner   = "ALIGN_RATE"
      threshold = 0.05
    }
    sql_cpu = {
      name      = "CPU de Cloud SQL sobre 80 %"
      filter    = "metric.type=\"cloudsql.googleapis.com/database/cpu/utilization\" AND resource.type=\"cloudsql_database\""
      period    = "600s"
      aligner   = "ALIGN_MEAN"
      threshold = 0.8
    }
    sql_disk = {
      name      = "Disco de Cloud SQL sobre 85 %"
      filter    = "metric.type=\"cloudsql.googleapis.com/database/disk/utilization\" AND resource.type=\"cloudsql_database\""
      period    = "300s"
      aligner   = "ALIGN_MEAN"
      threshold = 0.85
    }
    valkey_memory = {
      name      = "Memoria de Valkey sobre 80 %"
      filter    = "metric.type=\"memorystore.googleapis.com/instance/memory/usage_ratio\" AND resource.type=\"memorystore_instance\""
      period    = "300s"
      aligner   = "ALIGN_MEAN"
      threshold = 0.8
    }
  }
}

resource "google_monitoring_alert_policy" "this" {
  for_each = local.alerts

  display_name          = "${local.name}: ${each.value.name}"
  combiner              = "OR"
  notification_channels = local.channels

  conditions {
    display_name = each.value.name

    condition_threshold {
      filter          = each.value.filter
      comparison      = "COMPARISON_GT"
      threshold_value = each.value.threshold
      duration        = "0s"

      aggregations {
        alignment_period   = each.value.period
        per_series_aligner = each.value.aligner
      }
    }
  }
}
