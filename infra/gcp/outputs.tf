output "public_ip" {
  description = "IP externa estatica. Apuntar aqui el registro A de migrador_host."
  value       = google_compute_address.app.address
}

output "instance_name" {
  description = "Nombre de la VM."
  value       = google_compute_instance.app.name
}

output "zone" {
  description = "Zona de la VM."
  value       = google_compute_instance.app.zone
}

output "ssh_command" {
  description = "SSH a la VM por el tunel de IAP, sin el puerto 22 abierto a internet."
  value       = "gcloud compute ssh ${var.ssh_user}@${google_compute_instance.app.name} --project ${var.project_id} --zone ${google_compute_instance.app.zone} --tunnel-through-iap --ssh-key-file ${local.ssh_private_key}"
}

output "ssh_config" {
  description = "Bloque para ~/.ssh/config. Con el, ORACLE_SSH=<name_prefix>-gcp sirve a desplegar.sh y retirar.sh."
  value       = <<-EOT
    Host ${var.name_prefix}-gcp
      HostName ${google_compute_instance.app.name}
      User ${var.ssh_user}
      IdentityFile ${local.ssh_private_key}
      IdentitiesOnly yes
      ProxyCommand gcloud compute start-iap-tunnel ${google_compute_instance.app.name} 22 --listen-on-stdin --project ${var.project_id} --zone ${google_compute_instance.app.zone} --verbosity warning
  EOT
}
