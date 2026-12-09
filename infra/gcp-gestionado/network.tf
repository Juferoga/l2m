locals {
  name    = var.name_prefix
  run_tag = "${var.name_prefix}-run"
}

resource "google_compute_network" "main" {
  name                    = "${local.name}-vpc"
  auto_create_subnetworks = false
  routing_mode            = "REGIONAL"

  depends_on = [google_project_service.apis]
}

resource "google_compute_subnetwork" "run" {
  name                     = "${local.name}-run"
  region                   = var.region
  network                  = google_compute_network.main.id
  ip_cidr_range            = var.subnet_cidr
  private_ip_google_access = true

  log_config {
    aggregation_interval = "INTERVAL_10_MIN"
    flow_sampling        = 0.5
    metadata             = "INCLUDE_ALL_METADATA"
  }
}

resource "google_compute_global_address" "private_services" {
  name          = "${local.name}-private-services"
  purpose       = "VPC_PEERING"
  address_type  = "INTERNAL"
  prefix_length = 24
  network       = google_compute_network.main.id
}

resource "google_service_networking_connection" "private_services" {
  network                 = google_compute_network.main.id
  service                 = "servicenetworking.googleapis.com"
  reserved_peering_ranges = [google_compute_global_address.private_services.name]
}

resource "google_network_connectivity_service_connection_policy" "memorystore" {
  name          = "${local.name}-memorystore"
  location      = var.region
  service_class = "gcp-memorystore"
  description   = "Endpoints de Private Service Connect de Memorystore for Valkey en la subred de Cloud Run"
  network       = google_compute_network.main.id

  psc_config {
    subnetworks = [google_compute_subnetwork.run.id]
  }

  depends_on = [google_project_service.apis]
}

resource "google_compute_firewall" "deny_egress_default" {
  name      = "${local.name}-deny-egress-default"
  network   = google_compute_network.main.name
  direction = "EGRESS"
  priority  = 65000

  destination_ranges = ["0.0.0.0/0"]

  deny {
    protocol = "all"
  }

  target_tags = [local.run_tag]
}

resource "google_compute_firewall" "allow_egress_data" {
  name      = "${local.name}-allow-egress-data"
  network   = google_compute_network.main.name
  direction = "EGRESS"
  priority  = 1000

  destination_ranges = [
    var.subnet_cidr,
    "${google_compute_global_address.private_services.address}/${google_compute_global_address.private_services.prefix_length}",
  ]

  allow {
    protocol = "tcp"
    ports    = ["3306", "6379"]
  }

  target_tags = [local.run_tag]
}
