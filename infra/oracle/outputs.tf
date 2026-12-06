output "public_ip" {
  description = "IP publica reservada. Apuntar aqui el registro A de migrador_host."
  value       = oci_core_public_ip.app.ip_address
}

output "instance_id" {
  description = "OCID de la VM."
  value       = oci_core_instance.app.id
}

output "instance_private_ip" {
  description = "IP privada de la VM, destino de las sesiones del Bastion."
  value       = oci_core_instance.app.private_ip
}

output "bastion_id" {
  description = "OCID del Bastion."
  value       = oci_bastion_bastion.main.id
}

output "bastion_port_forward_command" {
  description = "Comando para abrir una sesion de reenvio de puerto hacia el 22 de la VM."
  value       = "oci bastion session create-port-forwarding --bastion-id ${oci_bastion_bastion.main.id} --target-resource-id ${oci_core_instance.app.id} --target-private-ip ${oci_core_instance.app.private_ip} --target-port 22 --ssh-public-key-file ~/.ssh/id_ed25519.pub --session-ttl 10800 --wait-for-state SUCCEEDED"
}

output "mysql_host" {
  description = "IP privada del endpoint de HeatWave."
  value       = var.use_heatwave ? oci_mysql_mysql_db_system.heatwave[0].ip_address : null
}

output "bucket_name" {
  description = "Bucket de respaldos y zips."
  value       = oci_objectstorage_bucket.backups.name
}

output "bucket_namespace" {
  description = "Namespace de Object Storage del tenancy."
  value       = data.oci_objectstorage_namespace.ns.namespace
}
