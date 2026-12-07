resource "google_service_account" "app" {
  account_id   = "${var.name_prefix}-vm"
  display_name = "VM de la kata Legacy2Modern"
  description  = "Identidad minima de la VM: solo escribe logs y metricas"

  depends_on = [google_project_service.apis]
}

resource "google_project_iam_member" "app" {
  for_each = toset([
    "roles/logging.logWriter",
    "roles/monitoring.metricWriter",
  ])

  project = var.project_id
  role    = each.value
  member  = "serviceAccount:${google_service_account.app.email}"
}
