output "lb_ip" {
  description = "IP global del balanceador. Apuntar aqui el registro A de domain."
  value       = google_compute_global_address.lb.address
}

output "url" {
  description = "URL publica, una vez que el certificado administrado pase a ACTIVE."
  value       = "https://${var.domain}"
}

output "artifact_registry" {
  description = "Ruta de Artifact Registry donde copiar las imagenes."
  value       = local.registry
}

output "cloud_sql_connection" {
  description = "Nombre de conexion de Cloud SQL y su IP privada."
  value = {
    connection_name = google_sql_database_instance.main.connection_name
    private_ip      = google_sql_database_instance.main.private_ip_address
  }
}

output "worker_database_user" {
  description = "Usuario de la base que usa el worker. Hay que restringirle los permisos con SQL tras el primer arranque del API."
  value       = google_sql_user.worker.name
}

output "valkey_address" {
  description = "Direccion del endpoint de Private Service Connect de Memorystore."
  value       = local.valkey_address
}

output "app_service" {
  description = "Servicio de Cloud Run con edge, oauth2-proxy, front, API y Alloy."
  value       = google_cloud_run_v2_service.app.name
}

output "worker_pool" {
  description = "Pool de Cloud Run del worker."
  value       = google_cloud_run_v2_worker_pool.worker.name
}

output "security_policy" {
  description = "Politica de Cloud Armor."
  value       = google_compute_security_policy.edge.name
}
