data "google_compute_image" "ubuntu" {
  project = "ubuntu-os-cloud"
  family  = "ubuntu-2404-lts-amd64"

  depends_on = [google_project_service.apis]
}

locals {
  ssh_public_key  = trimspace(file(pathexpand(var.ssh_public_key_path)))
  ssh_private_key = trimsuffix(var.ssh_public_key_path, ".pub")
  instance_name   = "${var.name_prefix}-app"

  cloud_init = templatefile("${path.module}/cloud-init.yaml", {
    ssh_user       = var.ssh_user
    ssh_public_key = local.ssh_public_key
    repo_url       = var.repo_url
    repo_ref       = var.repo_ref
    migrador_host  = var.migrador_host
    acme_email     = var.acme_email
    image_version  = var.image_version
    app_env        = var.app_env
    run_bootstrap  = var.run_bootstrap
    enable_cd      = var.enable_cd
  })
}

resource "google_compute_instance" "app" {
  name                      = local.instance_name
  zone                      = var.zone
  machine_type              = var.machine_type
  tags                      = [local.web_tag, local.ssh_tag]
  allow_stopping_for_update = true

  boot_disk {
    auto_delete = true

    initialize_params {
      image = data.google_compute_image.ubuntu.self_link
      size  = var.boot_disk_gb
      type  = "pd-balanced"
    }
  }

  network_interface {
    subnetwork = google_compute_subnetwork.main.id

    access_config {
      nat_ip       = google_compute_address.app.address
      network_tier = "PREMIUM"
    }
  }

  shielded_instance_config {
    enable_secure_boot          = true
    enable_vtpm                 = true
    enable_integrity_monitoring = true
  }

  service_account {
    email = google_service_account.app.email
    scopes = [
      "https://www.googleapis.com/auth/logging.write",
      "https://www.googleapis.com/auth/monitoring.write",
    ]
  }

  metadata = {
    ssh-keys               = "${var.ssh_user}:${local.ssh_public_key}"
    block-project-ssh-keys = "true"
    enable-oslogin         = "FALSE"
    serial-port-enable     = "FALSE"
    user-data              = local.cloud_init
  }

  lifecycle {
    ignore_changes = [
      boot_disk[0].initialize_params[0].image,
      metadata["user-data"],
    ]
  }

  depends_on = [google_project_iam_member.app]
}
