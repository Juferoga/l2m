resource "google_service_account" "app" {
  account_id   = "${local.name}-app"
  display_name = "Servicio app de Legacy2Modern"
  description  = "Identidad del servicio app: secretos propios y escritura de logs"

  depends_on = [google_project_service.apis]
}

resource "google_service_account" "worker" {
  account_id   = "${local.name}-worker"
  display_name = "Pool del worker de Legacy2Modern"
  description  = "Identidad del worker: solo su secreto de base de datos y escritura de logs"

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

resource "google_project_iam_member" "worker" {
  for_each = toset([
    "roles/logging.logWriter",
    "roles/monitoring.metricWriter",
  ])

  project = var.project_id
  role    = each.value
  member  = "serviceAccount:${google_service_account.worker.email}"
}

resource "google_secret_manager_secret_iam_member" "app" {
  for_each = local.app_secret_ids

  secret_id = each.value
  role      = "roles/secretmanager.secretAccessor"
  member    = "serviceAccount:${google_service_account.app.email}"
}

resource "google_secret_manager_secret_iam_member" "worker" {
  for_each = local.worker_secret_ids

  secret_id = each.value
  role      = "roles/secretmanager.secretAccessor"
  member    = "serviceAccount:${google_service_account.worker.email}"
}

resource "google_artifact_registry_repository_iam_member" "run_agent" {
  location   = google_artifact_registry_repository.images.location
  repository = google_artifact_registry_repository.images.name
  role       = "roles/artifactregistry.reader"
  member     = "serviceAccount:service-${data.google_project.this.number}@serverless-robot-prod.iam.gserviceaccount.com"
}

data "google_project" "this" {
  project_id = var.project_id

  depends_on = [google_project_service.apis]
}
