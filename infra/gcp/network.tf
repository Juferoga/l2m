locals {
  iap_ssh_range = "35.235.240.0/20"
  web_tag       = "${var.name_prefix}-web"
  ssh_tag       = "${var.name_prefix}-iap-ssh"
}

resource "google_compute_network" "main" {
  name                    = "${var.name_prefix}-vpc"
  auto_create_subnetworks = false
  routing_mode            = "REGIONAL"

  depends_on = [google_project_service.apis]
}

resource "google_compute_subnetwork" "main" {
  name                     = "${var.name_prefix}-subnet"
  region                   = var.region
  network                  = google_compute_network.main.id
  ip_cidr_range            = var.subnet_cidr
  private_ip_google_access = true
}

resource "google_compute_firewall" "web" {
  name        = "${var.name_prefix}-allow-web"
  network     = google_compute_network.main.name
  direction   = "INGRESS"
  description = "HTTP para el desafio ACME y la redireccion de Caddy, HTTPS y HTTP/3"

  source_ranges = ["0.0.0.0/0"]
  target_tags   = [local.web_tag]

  allow {
    protocol = "tcp"
    ports    = ["80", "443"]
  }

  allow {
    protocol = "udp"
    ports    = ["443"]
  }
}

resource "google_compute_firewall" "iap_ssh" {
  name        = "${var.name_prefix}-allow-iap-ssh"
  network     = google_compute_network.main.name
  direction   = "INGRESS"
  description = "SSH solo desde el rango de IAP TCP forwarding"

  source_ranges = [local.iap_ssh_range]
  target_tags   = [local.ssh_tag]

  allow {
    protocol = "tcp"
    ports    = ["22"]
  }
}

resource "google_compute_address" "app" {
  name         = "${var.name_prefix}-ip"
  region       = var.region
  address_type = "EXTERNAL"
  network_tier = "PREMIUM"

  depends_on = [google_project_service.apis]
}
