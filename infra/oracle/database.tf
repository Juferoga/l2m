resource "oci_mysql_mysql_db_system" "heatwave" {
  count = var.use_heatwave ? 1 : 0

  compartment_id      = var.compartment_ocid
  availability_domain = local.mysql_availability_domain
  subnet_id           = oci_core_subnet.private.id
  display_name        = "${var.name_prefix}-heatwave"
  description         = "MySQL HeatWave Always Free de la kata Legacy2Modern"

  shape_name              = "MySQL.Free"
  is_highly_available     = false
  data_storage_size_in_gb = var.mysql_data_storage_in_gbs

  admin_username = var.mysql_admin_username
  admin_password = var.mysql_admin_password

  maintenance {
    window_start_time = "sun 08:00"
  }

  deletion_policy {
    automatic_backup_retention = "DELETE"
    final_backup               = "SKIP_FINAL_BACKUP"
    is_delete_protected        = false
  }
}
